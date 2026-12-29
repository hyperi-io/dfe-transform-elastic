// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! The service loop: receive a block, transform it, produce the survivors.
//!
//! The transform is resolved once at startup, not per event.
//!
//! ## Delivery
//!
//! At-least-once, held by scalo's `BatchEngine` pipeline. Each block's source
//! acknowledgement -- a Kafka offset commit on the bus, the answer to a push on
//! direct -- is released only once the sink has taken every event built from
//! it. A sink that refuses for now (a broker outage, a leader election, a full
//! producer queue) is retried by the engine for as long as it refuses, so an
//! outage is waited out rather than crashed on. Only a refusal no retry can fix
//! stops the loop, with the block unreleased so a restart reads it again.
//!
//! A block is transformed and sent in pieces of about `sink.max_message_bytes`
//! of output, so its output is never held whole. Duplicates are the accepted
//! cost: a piece goes out as several Kafka records or RPCs, and a retry re-sends
//! the ones that already landed. The consumer downstream must be idempotent,
//! which is the contract every DFE stage carries.
//!
//! One record is one event. One that can't be delivered is a dead letter
//! holding the record as it came, with why as the reason: input that is not
//! JSON, and an event that won't unwrap, transform or serialise, is over
//! `sink.max_message_bytes`, or that the sink transport would refuse. A record
//! the sink refuses once sent goes as it was sent. Dead letters go to the DLQ
//! `dlq` configures (the `dfe_transform_dlq` topic where there is a broker,
//! else files), and the source is released only once the DLQ holds them. With
//! `dlq.enabled: false` they are dropped and counted in
//! `pipeline_dead_letters_dropped_total`.

use std::borrow::Cow;
use std::sync::Arc;
use std::time::{Duration, Instant};

use bytes::Bytes;
use dfe_runtime::{Budget, Event};
use scalo::cli::ServiceRuntime;
use scalo::grippo::tokio::off_worker;
#[cfg(feature = "grpc")]
use scalo::transport::grpc::{GrpcConfig, GrpcTransport};
#[cfg(feature = "kafka")]
use scalo::transport::kafka::{KafkaConfig, total_consumer_lag};
use scalo::transport::{
    AcknowledgementsConfig, AnyReceiver, AnySender, AnyToken, PayloadFormat, Record, RecordMeta,
    SendResult, TransportConfig, TransportError, TransportSender, TransportType, WorkBatch,
};
use scalo::worker::engine::{BlockPieces, Refusals};
use scalo::worker::{BatchEngine, BatchProcessingConfig, EngineError};
use tokio_util::sync::CancellationToken;

use crate::agentless::Agentless;
use crate::conf::SourceConf;
use crate::config::{Config, Transport};
use crate::metrics::TransformMetrics;
use crate::pipeline::{
    Batch, BatchOutcome, EnvelopeOutcome, Read, Unreadable, Unsendable, read_record,
    serialise_event,
};

/// The longest the loop goes without pushing scaling signals.
///
/// A block pushes them as it is transformed too, so a busy partition signals at
/// the block cadence and this is the floor for an idle one -- KEDA still sees
/// the lag on a topic that has stopped producing.
const SCALING_SIGNAL_INTERVAL: Duration = Duration::from_secs(5);

/// This stage's depth on the hold ladder: the stage in front is depth 0 and
/// pushes to this one.
const HOLD_DEPTH: usize = 1;

/// This stage's rung of the default hold ladder.
fn hold_rung() -> scalo::transport::hold::Rung {
    let Some(rung) = scalo::transport::hold::HoldLadder::DEFAULT.rung(HOLD_DEPTH) else {
        unreachable!("invariant: the default hold ladder has a rung at depth {HOLD_DEPTH}")
    };
    rung
}

/// Longest a push is held for delivery, so it is answered before the stage in
/// front gives up.
pub fn push_max_hold() -> Duration {
    hold_rung().hold
}

/// Send deadline to the next hop -- a push listener, or a Kafka delivery report
/// while a push is held: inside [`push_max_hold`], so a slow hop is retried
/// before the hold runs out.
pub fn next_hop_send_timeout_ms() -> u64 {
    u64::try_from(hold_rung().next_hop_deadline.as_millis()).unwrap_or(u64::MAX)
}

/// The librdkafka producer property [`next_hop_send_timeout_ms`] caps.
#[cfg(feature = "kafka")]
const MESSAGE_TIMEOUT: &str = "message.timeout.ms";

/// librdkafka's other name for [`MESSAGE_TIMEOUT`].
#[cfg(feature = "kafka")]
const DELIVERY_TIMEOUT: &str = "delivery.timeout.ms";

/// The per-pod signals `/scaling/pressure` serves to KEDA.
///
/// `None` when the scaling engine is disabled, in which case nothing is fed
/// and no librdkafka stats read happens.
pub struct ScalingSignals {
    /// The engine the weighted components are pushed into.
    pub pressure: std::sync::Arc<scalo::ScalingPressure>,
    /// The cgroup-aware guard feeding the never-OOM hard gate.
    pub memory: std::sync::Arc<scalo::MemoryGuard>,
    /// The byte budget the engine's receives are capped by. The engine records
    /// each receive's fill on it, and batch saturation is read back from there.
    pub budget: std::sync::Arc<scalo::ByteBudgetController>,
}

/// Build the transports and run until the shutdown token is cancelled.
///
/// # Errors
///
/// Returns [`crate::Error::UnknownSource`] if the configured source has no
/// transform, [`crate::Error::Config`] if the mounted credentials and the wire
/// protocol disagree or a configured transport is not compiled in, or
/// [`crate::Error::Transport`] if either side cannot be created or fails in a
/// way no retry can fix.
pub async fn run(config: Config, runtime: ServiceRuntime) -> crate::Result<()> {
    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        workers = tokio::runtime::Handle::current().metrics().num_workers(),
        "transform service starting"
    );

    // The credentials are Kafka's and are read from the environment, so the
    // check runs for whichever side is on the bus and not at all when both
    // sides are direct.
    #[cfg(feature = "kafka")]
    if !config.source.transport.is_direct() || !config.sink.transport.is_direct() {
        check_credentials(&transport_defaults(&config))?;
        // scalo's own floor: SASL PLAIN over a plaintext transport is refused
        // in every environment, and in production so are a certificate check
        // turned off in `librdkafka_overrides` and an unencrypted protocol without `allow_insecure_transport`. The dev
        // escape hatch is `APP_ENV`, which decides the profile everywhere else.
        // Each client's own config is checked, as only it carries the brokers.
        let production = scalo::env::is_production();
        if !config.source.transport.is_direct() {
            consumer_config(&config)
                .validate(production)
                .map_err(crate::Error::Config)?;
        }
        if !config.sink.transport.is_direct() {
            producer_config(&config)
                .validate(production)
                .map_err(crate::Error::Config)?;
        }
    }

    // Its own token, so the drain outlives the loop's and takes the dead
    // letters of the blocks drained at shutdown.
    #[cfg(feature = "kafka")]
    let (dlq_config, dlq_kafka) = dead_letter_backends(&config);
    #[cfg(not(feature = "kafka"))]
    let (dlq_config, dlq_kafka) = (config.dlq.clone(), None::<()>);
    let dlq = scalo::dlq::Dlq::spawn(
        &dlq_config,
        "dfe-transform-elastic",
        dlq_kafka.as_ref(),
        CancellationToken::new(),
    )
    .map_err(|e| crate::Error::Config(format!("dlq: {e}")))?;
    let (engine, budget) = batch_engine(&config, &runtime, dlq.clone());
    let consumer =
        build_receiver(&config, runtime.governor.as_ref(), &runtime.memory_guard).await?;
    let producer = build_sender(&config).await?;

    // Beside the loop, so a slow download delays enrichment and never consumption.
    // Started once nothing above can fail and leave it running.
    let geoip = config.geoip.clone();
    let provisioning = tokio::spawn(async move { provision_geoip(&geoip).await });

    let metrics = TransformMetrics::register(
        &runtime.metrics,
        env!("CARGO_PKG_VERSION"),
        TransformMetrics::commit(),
    );

    let scaling = runtime.scaling.as_ref().map(|pressure| ScalingSignals {
        pressure: std::sync::Arc::clone(pressure),
        memory: std::sync::Arc::clone(&runtime.memory_guard),
        // The same controller `batch_engine` wires into the engine.
        budget: Arc::clone(&budget),
    });
    log_effective_scaling(runtime.scaling.as_deref());

    let result = run_loop(
        &config,
        &engine,
        &consumer,
        &producer,
        &runtime.shutdown,
        &metrics,
        scaling.as_ref(),
    )
    .await;
    provisioning.abort();
    if let Err(e) = dlq.shutdown().await {
        tracing::error!(error = %e, "the DLQ drain did not stop cleanly");
    }
    result
}

/// The engine the loop runs on, wired to the runtime the way scalo wires its
/// own, and the byte budget its receives are held to.
///
/// Built here rather than taken from the runtime because this one takes its
/// record cap from `source.batch_size`, not from the runtime's
/// `batch_processing` section.
fn batch_engine(
    config: &Config,
    runtime: &ServiceRuntime,
    dlq: scalo::dlq::Dlq,
) -> (BatchEngine, Arc<scalo::ByteBudgetController>) {
    let settings = engine_config(config);
    let engine = match runtime.worker_pool.as_ref() {
        Some(pool) => BatchEngine::with_pool(Arc::clone(pool), settings),
        None => BatchEngine::new(settings),
    };
    let mut engine = engine.with_dlq(Arc::new(dlq));
    engine.auto_wire(&runtime.metrics, Some(&runtime.memory_guard));
    let budget = bound_intake(&mut engine, config, runtime.governor.as_ref());
    (engine, budget)
}

/// Give the engine the byte budget every receive is held to, and return it.
///
/// `source.max_batch_bytes` is the ceiling. Without a budget scalo receives
/// by record count alone, draining librdkafka's queue across as many fetches as
/// it takes, and the governor's own budget grows to its profile's ceiling
/// (64 MiB on balanced). So the budget here is the governor's, on its pressure
/// latch, capped at `max_batch_bytes`, and with the governor off a fixed one at
/// `max_batch_bytes`.
pub fn bound_intake(
    engine: &mut BatchEngine,
    config: &Config,
    governor: Option<&scalo::SelfRegulationGovernor>,
) -> Arc<scalo::ByteBudgetController> {
    let ceiling = u64::try_from(config.source.max_batch_bytes).unwrap_or(u64::MAX);
    let (pressure, start, record_cap) = match governor {
        Some(governor) => {
            let budget = governor.budget();
            (
                governor.pressure(),
                budget.byte_budget().min(ceiling),
                budget.record_cap(),
            )
        }
        // No sources, so it never holds and the budget stays at the ceiling.
        None => (
            Arc::new(scalo::UnifiedPressure::new(
                Vec::new(),
                scalo::SelfRegulationConfig::default().hysteresis(),
            )),
            ceiling,
            config.source.batch_size,
        ),
    };
    let budget = Arc::new(scalo::ByteBudgetController::new(
        scalo::ByteBudgetConfig {
            start_bytes: start,
            max_bytes: ceiling,
            record_cap,
            ..scalo::ByteBudgetConfig::default()
        },
        pressure,
    ));
    engine.set_byte_budget(Arc::clone(&budget));
    budget
}

/// Route the engine's dead letters through scalo's DLQ path, with no backend.
///
/// What `dlq.enabled: false` gives, and what the tests drive: a dead letter is
/// dropped, counted in `pipeline_dead_letters_dropped_total{reason}` and
/// `dlq_dropped_total`, and its block released `Dropped`. Without a DLQ scalo's
/// default policy stops the loop on the first dead letter.
#[must_use]
pub fn with_dead_letters(engine: BatchEngine) -> BatchEngine {
    engine.with_dlq(Arc::new(scalo::dlq::Dlq::disabled()))
}

/// The engine settings this service decides: at most `source.batch_size`
/// records per receive, which a wired byte budget's record cap can tighten.
#[must_use]
pub fn engine_config(config: &Config) -> BatchProcessingConfig {
    BatchProcessingConfig {
        max_chunk_size: config.source.batch_size,
        ..BatchProcessingConfig::default()
    }
}

/// Build the inbound transport with the governor's brake attached and
/// `source.acknowledgements` applied.
///
/// The factory attaches the brake, and the two arms brake DIFFERENTLY. On the
/// bus the consumer's assigned partitions are paused, so the member stays in
/// the group, no rebalance follows, and consumer lag rises. On direct the
/// listener refuses the push with `unavailable` and the sender upstream wears
/// it.
async fn build_receiver(
    config: &Config,
    governor: Option<&scalo::SelfRegulationGovernor>,
    #[cfg_attr(not(feature = "grpc"), allow(unused_variables))] memory_guard: &Arc<
        scalo::MemoryGuard,
    >,
) -> crate::Result<AnyReceiver> {
    let transport = source_transport(config)?;
    let acknowledgements = config.source.acknowledgements;
    let consumer_error = |e: TransportError| crate::Error::Transport(format!("consumer: {e}"));

    #[cfg(feature = "grpc")]
    if let Some(grpc) = transport.grpc.as_ref() {
        return armed_listener(grpc, acknowledgements, governor, memory_guard)
            .await
            .map(AnyReceiver::Grpc)
            .map_err(consumer_error);
    }

    // `None` is self-regulation turned off, which leaves intake unchanged.
    let receiver = match governor {
        Some(governor) => {
            AnyReceiver::from_transport_config_with_governor(&transport, governor).await
        }
        None => AnyReceiver::from_transport_config(&transport).await,
    };
    receiver
        .map(|receiver| with_acknowledgements(receiver, acknowledgements))
        .map_err(consumer_error)
}

/// The direct listener, armed before it binds.
///
/// Unarmed, a push that lands before the loop starts is answered at enqueue,
/// with nothing yet able to deliver it, so the listener is armed at
/// construction rather than by the loop. A push is held at most
/// [`push_max_hold`], and the bytes it holds are leased on the memory guard.
#[cfg(feature = "grpc")]
async fn armed_listener(
    grpc: &GrpcConfig,
    acknowledgements: AcknowledgementsConfig,
    governor: Option<&scalo::SelfRegulationGovernor>,
    memory_guard: &Arc<scalo::MemoryGuard>,
) -> scalo::transport::TransportResult<GrpcTransport> {
    let builder = GrpcTransport::builder(grpc)
        .acknowledgements(acknowledgements)
        .armed(true)
        .max_hold(push_max_hold())
        .memory_guard(Arc::clone(memory_guard));
    match governor {
        Some(governor) => builder.pressure(governor.pressure()),
        None => builder,
    }
    .start()
    .await
}

/// Apply `source.acknowledgements` to a pull source, which the pipeline arms
/// before its first receive.
fn with_acknowledgements(
    receiver: AnyReceiver,
    #[cfg_attr(not(feature = "kafka"), allow(unused_variables))]
    acknowledgements: AcknowledgementsConfig,
) -> AnyReceiver {
    match receiver {
        #[cfg(feature = "kafka")]
        AnyReceiver::Kafka(kafka) => {
            AnyReceiver::Kafka(kafka.with_acknowledgements(acknowledgements))
        }
        // scalo's enum, whose other variants hold no acknowledgement to apply.
        #[allow(unreachable_patterns)]
        other => other,
    }
}

/// Build the outbound transport, which is never governed.
///
/// Braking the outbound drain would deadlock the loop, because a block cannot
/// be released until it is sent. `sink.max_message_bytes` bounds each record
/// on both arms and sits under scalo's 16 MiB gRPC message ceiling.
async fn build_sender(config: &Config) -> crate::Result<AnySender> {
    let transport = sink_transport(config)?;
    AnySender::from_transport_config(&transport)
        .await
        .map_err(|e| crate::Error::Transport(format!("producer: {e}")))
}

/// The inbound half of the transport configuration scalo's factory reads.
///
/// Our own [`consumer_config`] is carried through rather than left to the
/// cascade, so the `fetch.max.bytes` sizing still reaches librdkafka.
fn source_transport(config: &Config) -> crate::Result<TransportConfig> {
    match config.source.transport {
        #[cfg(feature = "grpc")]
        Transport::Direct => Ok(TransportConfig {
            transport_type: TransportType::Grpc,
            grpc: Some(GrpcConfig {
                listen_tls: config.source.listen_tls.clone(),
                allow_insecure_transport: config.source.allow_insecure_transport,
                ..GrpcConfig::server(&config.source.listen)
            }),
            ..TransportConfig::default()
        }),
        #[cfg(feature = "kafka")]
        Transport::Bus => Ok(TransportConfig {
            transport_type: TransportType::Kafka,
            kafka: Some(consumer_config(config)),
            ..TransportConfig::default()
        }),
        // Unreachable in the shipped build, which carries both arms.
        #[allow(unreachable_patterns)]
        other => Err(missing_transport("source", other)),
    }
}

/// The outbound half of the same, with each direct send bounded by
/// [`next_hop_send_timeout_ms`] rather than scalo's 30 s default.
fn sink_transport(config: &Config) -> crate::Result<TransportConfig> {
    match config.sink.transport {
        #[cfg(feature = "grpc")]
        Transport::Direct => {
            let grpc = GrpcConfig {
                send_timeout_ms: next_hop_send_timeout_ms(),
                tls: config.sink.endpoint_tls.clone(),
                ..GrpcConfig::client(&config.sink.endpoint)
            };
            Ok(TransportConfig {
                transport_type: TransportType::Grpc,
                grpc: Some(grpc),
                ..TransportConfig::default()
            })
        }
        #[cfg(feature = "kafka")]
        Transport::Bus => Ok(TransportConfig {
            transport_type: TransportType::Kafka,
            kafka: Some(producer_config(config)),
            ..TransportConfig::default()
        }),
        #[allow(unreachable_patterns)]
        other => Err(missing_transport("sink", other)),
    }
}

/// A configured transport this binary carries no backend for.
///
/// Only a build that dropped a feature reaches it, so the message names the
/// feature rather than the setting.
fn missing_transport(side: &str, transport: Transport) -> crate::Error {
    let (name, feature) = match transport {
        Transport::Bus => ("bus", "kafka"),
        Transport::Direct => ("direct", "grpc"),
    };
    crate::Error::Config(format!(
        "{side}.transport is '{name}', which this binary has no transport for -- rebuild it \
         with `--features {feature}`"
    ))
}

/// State the scaling settings that actually took effect, once, at startup.
///
/// These come from scalo's config cascade, of which the `--config` file is a
/// layer, so without this line an operator has nothing to read them back from
/// -- which is how a threshold edited in the wrong place goes unnoticed.
/// `source` says whether the cascade supplied them, so a value left at scalo's
/// default is visibly a default rather than a choice.
fn log_effective_scaling(pressure: Option<&scalo::scaling::ScalingPressure>) {
    // run_app has already refused a `scaling` section that does not parse.
    let config = scalo::scaling::ScalingPressureConfig::from_cascade().unwrap_or_default();
    let configured = scalo::config::try_get().is_some_and(|cfg| cfg.contains("scaling"));
    let source = if configured { "cascade" } else { "default" };
    tracing::info!(
        enabled = pressure.is_some_and(scalo::scaling::ScalingPressure::is_enabled),
        memory_gate_threshold = config.memory_gate_threshold,
        source,
        "scaling pressure configured; set `scaling` in the config file or DFE_TRANSFORM_ELASTIC_SCALING__* to change it"
    );
}

/// Get the MMDB databases onto disk and into the lookup engine.
///
/// [`run`] spawns this beside the batch loop, so geo fields are empty, or come
/// from a database already on a search path, until the paths land.
///
/// Provisioning is scalo's (`geoip_download`): it resolves the provider's file
/// names, keeps a local copy inside `max_age_days`, downloads a replacement
/// when it is stale, and falls back to the stale copy when the download fails.
/// Only the lookup engine and its cache are ours.
///
/// Deliberately not on [`run_loop`], which the broker round-trip test drives
/// directly -- a test must not reach db-ip.com. It is also why this never
/// returns an error: a provider outage degrades enrichment, and turning that
/// into a failed startup would take the transform offline over geo fields.
///
/// `enabled: false` turns enrichment off as well as provisioning. Left to
/// itself the lookup engine searches its standard directories for whatever
/// was not provisioned, so a mounted or earlier-downloaded database would
/// still enrich.
pub async fn provision_geoip(config: &scalo::geoip_download::GeoIpConfig) {
    if !config.enabled {
        if dfe_runtime::enrichment::geoip_global::disable() {
            tracing::info!("geoip.enabled: false unloaded databases found on a search path");
        }
        tracing::info!("GeoIP enrichment disabled by geoip.enabled: false");
        return;
    }
    let paths = match scalo::geoip_download::ensure_databases(config).await {
        Ok(paths) => paths,
        Err(e) => {
            tracing::warn!(error = %e, "GeoIP provisioning failed; enrichment will be empty");
            return;
        }
    };

    tracing::info!(
        city = ?paths.city,
        asn = ?paths.asn,
        provider = ?config.provider,
        "GeoIP databases provisioned"
    );

    // Opening reads the whole file, so it stays off the async workers.
    let (city, asn) = (paths.city, paths.asn);
    let loaded = tokio::task::spawn_blocking(move || {
        dfe_runtime::enrichment::geoip_global::set_databases(city, asn)
    })
    .await;
    match loaded {
        Ok(true) => tracing::info!("GeoIP databases in effect; lookups enrich from here"),
        Ok(false) => {
            tracing::warn!("no provisioned GeoIP database could be loaded; geo fields stay empty");
        }
        Err(e) => {
            tracing::warn!(error = %e, "loading the GeoIP databases failed; geo fields stay empty");
        }
    }
}

/// The batch loop, over an engine and transports the caller already built.
///
/// Separate from [`run`] so a broker round-trip can drive it without a
/// `ServiceRuntime`, which scalo only constructs inside its own lifecycle.
///
/// # Errors
///
/// Returns [`crate::Error::UnknownSource`] if the configured source has no
/// transform, or [`crate::Error::Transport`] if the source or the sink failed
/// in a way no retry can fix. The block in hand is left unreleased then, so a
/// restart reads it again.
pub async fn run_loop<S: TransportSender>(
    config: &Config,
    engine: &BatchEngine,
    consumer: &AnyReceiver,
    producer: &S,
    shutdown: &CancellationToken,
    metrics: &TransformMetrics,
    scaling: Option<&ScalingSignals>,
) -> crate::Result<()> {
    let conf = SourceConf::resolve(&config.source.conf).await?;
    let (work, transform_name) =
        if let Some(agentless) = Agentless::new(&config.source, &conf, metrics)? {
            (Work::Agentless(Box::new(agentless)), "agentless")
        } else {
            let source = crate::registry::source(&config.source.name)?;
            (
                Work::One {
                    transform: source.transform,
                    resolver: crate::envelope::Resolver::new(
                        config.source.envelope,
                        source.framing,
                        source.dataset,
                    ),
                    conf,
                },
                source.transform.name(),
            )
        };

    let stage = Stage {
        config,
        work,
        topic: Arc::from(config.sink.topic.as_str()),
        metrics,
        scaling,
        consumer,
        state: parking_lot::Mutex::new(LoopState::new()),
    };
    let stage = &stage;

    metrics.dfe.pipeline_ready(true);

    tracing::info!(
        source = %config.source.name,
        transform = transform_name,
        source_transport = ?config.source.transport,
        sink_transport = ?config.sink.transport,
        topics = ?config.source.topics,
        sink_topic = %config.sink.topic,
        batch_size = config.source.batch_size,
        acknowledgements = config.source.acknowledgements.enabled,
        "transform service started"
    );

    push_scaling_signals(scaling, consumer, 0.0);

    // Many source pipelines carry a geoip processor, so a deployment that
    // mounted no database gets empty geo fields rather than an error.
    // Provisioning runs beside the loop, so a fresh pod starts without one.
    if dfe_runtime::enrichment::geoip_global::enabled() {
        tracing::info!("GeoIP enrichment active");
    } else {
        tracing::info!(
            "no GeoIP database loaded yet -- geo fields are empty until provisioning \
             lands. Check `geoip.enabled` and `geoip.auto_download`, or mount the \
             files yourself and name them in `geoip.city_db_path` / `geoip.asn_db_path`"
        );
    }

    let result = engine
        .pipeline(consumer)
        .shutdown(shutdown.clone())
        // The loop holds the block as it came in, so `fill` screens what goes out.
        .sink_confirms(producer.confirms_delivery())
        .ticker(SCALING_SIGNAL_INTERVAL, || {
            stage.signal_if_idle();
            std::future::ready(Ok(()))
        })
        .run_with_pieces(
            |block: WorkBatch<AnyToken>, _scope| {
                stage.begin(&block.records);
                Ok(block)
            },
            |_block: &WorkBatch<AnyToken>, pieces: &BlockPieces<'_>| {
                stage.deliver(producer, pieces.refusals())
            },
        )
        .await;

    metrics.dfe.pipeline_ready(false);
    match result {
        Ok(()) => {
            tracing::info!("transform service stopped");
            Ok(())
        }
        Err(e) => {
            tracing::error!(
                error = %e,
                "stopping: the block in hand is left unreleased, so a restart reads it again"
            );
            Err(crate::Error::Transport(e.to_string()))
        }
    }
}

/// What the loop carries from one block to the next.
struct LoopState {
    /// The shape last reported, so a steady stream logs once rather than per
    /// block and a producer change is still visible the block it happens.
    last_envelope: Option<crate::envelope::Detected>,
    /// When the scaling signals were last pushed.
    last_signal: Instant,
    /// The block in hand, between one attempt at it and the next.
    block: Option<Block>,
}

impl LoopState {
    fn new() -> Self {
        Self {
            last_envelope: None,
            last_signal: Instant::now(),
            block: None,
        }
    }
}

/// What turns a parsed event into output.
enum Work {
    /// `source.name`'s transform, for every event.
    One {
        transform: &'static (dyn dfe_runtime::Transform + Sync),
        resolver: crate::envelope::Resolver,
        /// `source.conf`, set as `_conf` on every event.
        conf: SourceConf,
    },
    /// The source is detected per event.
    Agentless(Box<Agentless>),
}

impl Work {
    /// Transform one event, counted in `batch`.
    fn run(
        &self,
        batch: &mut Batch,
        event: Event,
        text: &mut String,
    ) -> Option<Result<Event, String>> {
        match self {
            Self::One {
                transform,
                resolver,
                conf,
            } => batch.transform(*transform, resolver, conf, event),
            Self::Agentless(agentless) => agentless.transform(batch, event, text),
        }
    }
}

/// One block on its way through [`Stage::deliver`], a send at a time, so its
/// output is never held whole.
struct Block {
    records: Vec<Record>,
    /// The next record to transform.
    next: usize,
    /// The send in hand, which a retry sends again.
    out: Vec<Record>,
    /// The records that failed, each as it came. The pipeline takes these and
    /// `refused` once every send has landed.
    failed: Vec<DeadLetter>,
    /// The records the sink refused for good.
    refused: Vec<DeadLetter>,
}

/// What the DLQ is owed, and why.
type DeadLetter = (Record, Cow<'static, str>);

/// The records a [`Stage::fill`] could not read as events.
#[derive(Default)]
struct Unread {
    records: u64,
    /// Why the first of them wasn't, for the one log line.
    first: Option<Unreadable>,
}

/// Everything the transform half of the loop needs, shared with the ticker.
struct Stage<'a> {
    config: &'a Config,
    work: Work,
    /// The sink topic, carried by every outbound record.
    topic: Arc<str>,
    metrics: &'a TransformMetrics,
    scaling: Option<&'a ScalingSignals>,
    consumer: &'a AnyReceiver,
    /// Locked once per block and once per tick, never across an await.
    state: parking_lot::Mutex<LoopState>,
}

impl Stage<'_> {
    /// Take up a block the source returned.
    // Block and byte counts are bounded far below 2^53, so the f64 casts are exact.
    #[allow(clippy::cast_precision_loss)]
    fn begin(&self, records: &[Record]) {
        let received_bytes: usize = records.iter().map(|r| r.payload.len()).sum();
        self.metrics
            .app
            .bytes_received
            .increment(received_bytes as u64);
        self.metrics.batch_events.record(records.len() as f64);

        // Batch saturation: how full the latest pull came back, which scalo's engine
        // records on the budget. A consistently full batch means the transform is
        // the constraint, not the topic.
        let saturation = self.scaling.map_or(0.0, |s| s.budget.saturation());
        push_scaling_signals(self.scaling, self.consumer, saturation);

        let mut state = self.state.lock();
        state.last_signal = Instant::now();
        state.block = Some(Block {
            records: records.to_vec(),
            next: 0,
            out: Vec::new(),
            failed: Vec::new(),
            refused: Vec::new(),
        });
    }

    /// Transform and send the block in hand, a send at a time, so what is held
    /// is one send's output and not the block's.
    ///
    /// A failed send is retried by the pipeline, which calls this again. The
    /// block is kept for that, so the retry starts at the send that failed.
    async fn deliver<S: TransportSender>(
        &self,
        producer: &S,
        refusals: Refusals,
    ) -> Result<(), EngineError> {
        let Some(mut block) = self.state.lock().block.take() else {
            return Ok(());
        };
        if let Err(e) = self.send_all(producer, &mut block).await {
            self.state.lock().block = Some(block);
            return Err(e);
        }
        for (record, reason) in block.failed.into_iter().chain(block.refused) {
            refusals.dead_letter(&record, reason);
        }
        Ok(())
    }

    async fn send_all<S: TransportSender>(
        &self,
        producer: &S,
        block: &mut Block,
    ) -> Result<(), EngineError> {
        let budget = self.config.sink.max_message_bytes;
        loop {
            if block.out.is_empty() {
                off_worker(|| self.fill(producer, block));
            }
            if block.out.is_empty() {
                return Ok(());
            }
            let refused = &mut block.refused;
            send_each(producer, self.metrics, &block.out, budget, refused).await?;
            block.out.clear();
        }
    }

    /// Transform the block's next records into `out` until they fill a send or
    /// the block ends, and put every one that fails in `failed` as it came.
    fn fill<S: TransportSender>(&self, producer: &S, block: &mut Block) {
        let started = Instant::now();
        let metrics = self.metrics;
        let budget = self.config.sink.max_message_bytes;
        let mut batch = Batch::default();
        let mut unread = Unread::default();
        let (mut scratch, mut text) = (Vec::with_capacity(1024), String::new());
        let mut filled = 0;
        while filled < budget
            && let Some(record) = block.records.get(block.next)
        {
            block.next += 1;
            // The event and all that is decoded out of it, held one at a time.
            let _memory = Budget::start();
            let Some(Read { event, lossy }) = read_record(&record.payload) else {
                continue;
            };
            metrics.lossy_payloads.increment(u64::from(lossy));
            let sendable = match event {
                Ok(event) => {
                    let Some(result) = self.work.run(&mut batch, event, &mut text) else {
                        continue;
                    };
                    result
                        .and_then(|event| self.serialise(&event, budget, &mut scratch))
                        .and_then(|sent| match producer.dead_letter_reason(&sent) {
                            None => Ok(sent),
                            Some(reason) => Err(reason.to_string()),
                        })
                }
                Err(e) => {
                    let reason = e.to_string();
                    unread.records += 1;
                    unread.first.get_or_insert(e);
                    Err(reason)
                }
            };
            match sendable {
                Ok(sent) => {
                    filled += sent.payload.len();
                    block.out.push(sent);
                }
                Err(reason) => {
                    let came = outbound_record(record.payload.clone(), &self.topic);
                    block.failed.push((came, reason.into()));
                }
            }
        }
        self.report(&batch, &unread, started);
    }

    /// Count and log what a [`Stage::fill`] came to.
    fn report(&self, batch: &Batch, unread: &Unread, started: Instant) {
        let metrics = self.metrics;
        if let Unread {
            records,
            first: Some(sample),
        } = unread
        {
            metrics.parse_errors.increment(*records);
            metrics.app.records_error.increment(*records);
            tracing::warn!(records, ?sample, "input can't be read; dead-lettered");
        }
        if batch.outcome.total() == 0 {
            return;
        }
        // One series, counted once. The source transport counts its own wire
        // records in `transport_received_*`.
        metrics.dfe.records_received(batch.outcome.total() as u64);
        batch.log_failures();
        report_envelope(
            &batch.envelopes,
            &mut self.state.lock().last_envelope,
            metrics,
        );
        record_batch(metrics, batch.outcome);
        metrics
            .batch_duration
            .record(started.elapsed().as_secs_f64());
    }

    /// The outbound record of a transformed event, or why it can't go out.
    fn serialise(
        &self,
        event: &Event,
        budget: usize,
        scratch: &mut Vec<u8>,
    ) -> Result<Record, String> {
        match serialise_event(event, budget, scratch) {
            Ok(payload) => Ok(outbound_record(payload, &self.topic)),
            Err(e) => {
                match e {
                    Unsendable::Oversize { .. } => self.metrics.events_oversize.increment(1),
                    Unsendable::Unserialisable(_) => self.metrics.events_errored.increment(1),
                }
                self.metrics.app.records_error.increment(1);
                Err(e.to_string())
            }
        }
    }

    /// Push a zero saturation when no block has pushed the signals for
    /// [`SCALING_SIGNAL_INTERVAL`], so an idle pod still reports its lag.
    fn signal_if_idle(&self) {
        let due = {
            let mut state = self.state.lock();
            let due = state.last_signal.elapsed() >= SCALING_SIGNAL_INTERVAL;
            if due {
                state.last_signal = Instant::now();
            }
            due
        };
        if due {
            push_scaling_signals(self.scaling, self.consumer, 0.0);
        }
    }
}

/// One event's payload, addressed at the sink topic.
///
/// `key` is the DESTINATION rather than a partition key: Kafka's `send_batch`
/// produces each record to the topic its `key` names.
fn outbound_record(payload: impl Into<Bytes>, topic: &Arc<str>) -> Record {
    Record {
        // Refcounted, so each retry re-sends the same buffer.
        payload: payload.into(),
        key: Some(Arc::clone(topic)),
        headers: Vec::new(),
        metadata: RecordMeta {
            timestamp_ms: None,
            format: PayloadFormat::Json,
        },
    }
}

/// Split `records` into blocks of at most `max_bytes` of payload each.
///
/// `max_bytes` is the per-MESSAGE budget on both arms, which is why one number
/// bounds both halves: a Kafka record is one message, and scalo sends a gRPC
/// `send_batch` block as RPC messages it keeps under its own 16 MiB ceiling. A
/// block always takes at least one record, so a payload at the budget goes out
/// alone rather than not at all.
fn blocks(records: &[Record], max_bytes: usize) -> Vec<&[Record]> {
    let mut blocks = Vec::new();
    let mut start = 0;
    let mut block_bytes = 0_usize;

    for (index, record) in records.iter().enumerate() {
        let bytes = record.payload.len();
        if index > start && block_bytes.saturating_add(bytes) > max_bytes {
            blocks.push(&records[start..index]);
            start = index;
            block_bytes = 0;
        }
        block_bytes = block_bytes.saturating_add(bytes);
    }

    if start < records.len() {
        blocks.push(&records[start..]);
    }
    blocks
}

/// Produce `records`, in sends of at most `budget` bytes, counted once every
/// one of them is answered.
///
/// A refusal the sink may lift -- backpressure, a broker outage, a timeout -- is
/// returned as a transient error, which the pipeline retries for as long as it
/// lasts. The retry sends all of `records` again, so a failed attempt counts
/// none of them. A refusal no retry can fix is returned as a permanent error,
/// which stops the loop with the block unreleased.
///
/// [`TransportSender::send_batch`] is NOT atomic on Kafka: a failed send may
/// already have left any subset of its records on the broker. That is the
/// duplicate half of at-least-once; the other half is never counting a record
/// delivered until the send it went in returned `Ok`.
///
/// A send answered `FilteredDlq` sent every record it could and dead-lettered
/// at least one, without saying which. Its records are sent again one at a
/// time, and the one answered `FilteredDlq` goes on `dead`, for the DLQ. The
/// records already sent go out a second time: a duplicate, never a loss.
async fn send_each<S: TransportSender>(
    producer: &S,
    metrics: &TransformMetrics,
    records: &[Record],
    budget: usize,
    dead: &mut Vec<DeadLetter>,
) -> Result<(), EngineError> {
    let mut sent: Vec<&[Record]> = Vec::new();
    let mut refused: Vec<(&Record, SendResult)> = Vec::new();
    for block in blocks(records, budget) {
        match producer.send_batch(block).await {
            SendResult::Ok => sent.push(block),
            // A block of one names its record: it is the dead letter.
            answer @ (SendResult::FilteredDlq | SendResult::Reject(_)) if block.len() == 1 => {
                refused.push((&block[0], answer));
            }
            SendResult::FilteredDlq | SendResult::Reject(_) => {
                for record in block {
                    match producer.send_batch(std::slice::from_ref(record)).await {
                        SendResult::Ok => sent.push(std::slice::from_ref(record)),
                        answer @ (SendResult::FilteredDlq | SendResult::Reject(_)) => {
                            refused.push((record, answer));
                        }
                        answer => return Err(refusal(metrics, answer)),
                    }
                }
            }
            answer => return Err(refusal(metrics, answer)),
        }
    }
    for block in sent {
        delivered(metrics, block);
    }
    for (record, answer) in refused {
        dead.push((record.clone(), dead_letter(metrics, &answer)));
    }
    Ok(())
}

/// Count a block the sink took.
fn delivered(metrics: &TransformMetrics, block: &[Record]) {
    // The sink transport counts its own `transport_*` series.
    let bytes: u64 = block.iter().map(|r| r.payload.len() as u64).sum();
    metrics.app.bytes_written.increment(bytes);
    metrics.dfe.records_delivered(block.len() as u64);
}

/// Count one record the sink transport dead-lettered, or the sink refused for
/// good with `Reject`, as filtered rather than delivered, and say why.
fn dead_letter(metrics: &TransformMetrics, answer: &SendResult) -> Cow<'static, str> {
    metrics.dfe.records_filtered(1);
    if let SendResult::Reject(e) = answer {
        metrics.send_failures.increment(1);
        tracing::warn!(error = %e, "the sink refused a record for good; it goes to the DLQ");
        return format!("the sink refused the record for good: {e}").into();
    }
    metrics.send_filtered_dlq.increment(1);
    tracing::warn!(
        "the sink transport dead-lettered a record the screen let through; it goes to the DLQ"
    );
    "the sink transport dead-lettered the record".into()
}

/// The error for a send that was neither taken nor dead-lettered.
fn refusal(metrics: &TransformMetrics, result: SendResult) -> EngineError {
    match result {
        // The NORMAL response from a slow sink, and what a Kafka or gRPC
        // sink answers while its broker or listener is unreachable.
        SendResult::Backpressured | SendResult::RetryAfter(_) => {
            metrics.send_backpressure.increment(1);
            EngineError::Transport(TransportError::Backpressure)
        }
        SendResult::Fatal(e) if e.is_recoverable() => EngineError::Transport(e),
        SendResult::Fatal(e) => {
            metrics.send_failures.increment(1);
            EngineError::Transport(e)
        }
        // Taken or dead-lettered sends never reach here.
        SendResult::Ok | SendResult::FilteredDlq | SendResult::Reject(_) => {
            unreachable!("invariant: only a refused send is turned into an error")
        }
    }
}

/// How far behind this pod's assigned partitions are, where that has meaning.
///
/// `stats()` is inherent on `KafkaTransport` rather than part of any transport
/// trait, so the lag can only be read off that variant. A Push listener has no
/// consumer group to be behind, which is why the answer is `None` and not zero.
// The `Option` is not redundant across feature sets: the grpc arm below and the
// kafka-less twin both answer `None`, and clippy sees only one build at a time.
#[allow(clippy::unnecessary_wraps)]
#[cfg(feature = "kafka")]
fn consumer_lag(consumer: &AnyReceiver) -> Option<i64> {
    match consumer {
        AnyReceiver::Kafka(consumer) => Some(total_consumer_lag(&consumer.stats()).max(0)),
        // scalo gates the variant itself, so naming it unconditionally would
        // not compile without the feature.
        #[cfg(feature = "grpc")]
        AnyReceiver::Grpc(_) => None,
        // The in-memory source the unit tests drive, which only a dev build of
        // scalo carries.
        #[allow(unreachable_patterns, clippy::match_wildcard_for_single_variants)]
        _ => None,
    }
}

/// The same, in a build with no Kafka transport to read stats from.
#[cfg(not(feature = "kafka"))]
const fn consumer_lag(_consumer: &AnyReceiver) -> Option<i64> {
    None
}

/// Push the per-pod signals `/scaling/pressure` serves to KEDA.
///
/// The component names must match those declared in
/// `crate::cli::App::scaling_components`; `set_component` silently ignores an
/// unregistered name.
///
/// `kafka_lag` is skipped entirely on the direct transport rather than pushed
/// as zero, and `crate::cli::App::scaling_components` declines to declare it
/// there for the same reason: a declared component holds at zero while still
/// taking its weight out of the composite.
#[allow(clippy::cast_precision_loss)]
fn push_scaling_signals(scaling: Option<&ScalingSignals>, consumer: &AnyReceiver, saturation: f64) {
    let Some(scaling) = scaling else {
        return;
    };
    if let Some(lag) = consumer_lag(consumer) {
        scaling.pressure.set_component("kafka_lag", lag as f64);
    }
    scaling
        .pressure
        .set_component("batch_saturation", saturation);
    scaling
        .pressure
        .set_memory(scaling.memory.current_bytes(), scaling.memory.limit_bytes());
}

/// The transport settings that do not come from this service's own config.
///
/// Credentials and the wire protocol are read from the environment, because
/// that is where the deployment puts them: the contract projects
/// `KAFKA_SASL_USERNAME` and `KAFKA_SASL_PASSWORD` from a secret, and a secret
/// must not be readable in a `ConfigMap`. `from_env` takes the service prefix
/// first and falls back to the bare `KAFKA_*` names the chart mounts.
///
/// The TLS section is the environment's unless the file's `kafka.tls` sets it,
/// in which case the file's section replaces it whole. The plaintext opt-in is
/// always the file's `kafka.allow_insecure_transport`.
#[cfg(feature = "kafka")]
fn transport_defaults(config: &Config) -> KafkaConfig {
    let mut kafka = KafkaConfig::from_env(crate::config::ENV_PREFIX);
    if let Some(tls) = &config.kafka.tls {
        kafka.tls = tls.clone();
    }
    kafka.allow_insecure_transport = config.kafka.allow_insecure_transport;
    kafka
}

/// Refuse a credential the transport would not actually send.
///
/// librdkafka only presents SASL credentials when `security_protocol` names a
/// SASL mechanism. Mounting the secret and leaving the protocol at `plaintext`
/// therefore connects ANONYMOUSLY, in the clear, while the operator believes
/// the secret is in use -- so the pairing is rejected instead of guessed at.
#[cfg(feature = "kafka")]
fn check_credentials(kafka: &KafkaConfig) -> crate::Result<()> {
    let has_credentials = kafka.sasl_username.is_some() || kafka.sasl_password.is_some();
    let is_sasl = kafka
        .security_protocol
        .to_ascii_lowercase()
        .starts_with("sasl");

    if has_credentials && !is_sasl {
        return Err(crate::Error::Config(format!(
            "KAFKA_SASL_USERNAME/PASSWORD are set but security_protocol is '{}', so the \
             credentials would never be sent -- set KAFKA_SECURITY_PROTOCOL=sasl_ssl and \
             KAFKA_SASL_MECHANISM",
            kafka.security_protocol
        )));
    }
    if is_sasl && !has_credentials {
        return Err(crate::Error::Config(format!(
            "security_protocol is '{}' but no SASL credentials are set -- mount the kafka \
             secret, or set KAFKA_SECURITY_PROTOCOL to a protocol that needs none",
            kafka.security_protocol
        )));
    }
    if is_sasl && kafka.sasl_mechanism.is_none() {
        return Err(crate::Error::Config(
            "security_protocol names SASL but KAFKA_SASL_MECHANISM is unset".into(),
        ));
    }
    Ok(())
}

/// The consumer, bounded by BYTES as well as by event count.
///
/// A receive capped by count alone lets 20,000 records of whatever size the
/// producer chose take an unbounded amount of memory: the outbound side has
/// always been bounded by bytes (`sink.max_message_bytes`) and the inbound side
/// had no equivalent. `fetch.max.bytes` is where librdkafka enforces it, so the
/// ceiling applies before the bytes are in the process rather than after.
#[cfg(feature = "kafka")]
fn consumer_config(config: &Config) -> KafkaConfig {
    let fetch_bytes = i32::try_from(config.source.max_batch_bytes).unwrap_or(i32::MAX);
    // One partition must not be able to fill the whole fetch on its own.
    let partition_bytes = fetch_bytes / 4;

    let defaults = transport_defaults(config);
    // Sizing sets `fetch.max.bytes` unconditionally, so its 50 MiB default
    // must be replaced here.
    let mut sizing = defaults.sizing.clone();
    sizing.consumer.fetch_max_bytes = Some(fetch_bytes);
    sizing.consumer.max_partition_fetch_bytes = Some(partition_bytes);

    KafkaConfig {
        brokers: config.source.brokers.clone(),
        group: config.source.group_id.clone(),
        client_id: "dfe-transform-elastic-consumer".to_string(),
        topics: config.source.topics.clone(),
        sizing,
        ..defaults
    }
}

/// The bus sink's producer config.
#[cfg(feature = "kafka")]
fn producer_config(config: &Config) -> KafkaConfig {
    let producer = KafkaConfig {
        brokers: config.sink_brokers().to_vec(),
        client_id: "dfe-transform-elastic-producer".to_string(),
        ..transport_defaults(config)
    };
    let holds = config.source.transport.is_direct() && config.source.acknowledgements.enabled;
    cap_delivery_timeout(pin_record_ceiling(producer), holds)
}

/// The DLQ config, and the producer its Kafka backend is built on: the bus
/// sink's, else one on the bus source's brokers.
///
/// With both sides direct there is no broker, so there is no Kafka backend and
/// no Kafka client, and dead letters go to the files.
#[cfg(feature = "kafka")]
fn dead_letter_backends(config: &Config) -> (scalo::dlq::DlqConfig, Option<KafkaConfig>) {
    let mut dlq = config.dlq.clone();
    let kafka = if !config.sink.transport.is_direct() {
        Some(producer_config(config))
    } else if config.source.transport.is_direct() {
        None
    } else {
        Some(KafkaConfig {
            brokers: config.source.brokers.clone(),
            ..producer_config(config)
        })
    };
    dlq.kafka.enabled &= kafka.is_some();
    (dlq, kafka)
}

/// Set the producer's `message.max.bytes` to the stack's record ceiling, which
/// `sink.max_message_bytes` defaults below, unless the producer config names one.
#[cfg(feature = "kafka")]
fn pin_record_ceiling(mut producer: KafkaConfig) -> KafkaConfig {
    if producer.sizing.producer.message_max_bytes.is_none() {
        producer.sizing.producer.message_max_bytes =
            Some(scalo::transport::kafka::MESSAGE_MAX_BYTES);
    }
    producer
}

/// Cap `message.timeout.ms` at [`next_hop_send_timeout_ms`] while a direct
/// source holds its pushes, unless the producer config already sets it by
/// either of its names.
///
/// A delivery report that comes after the hold is spent is a duplicate in
/// waiting: the sender was already told to retry. librdkafka's own default is
/// 300 s.
#[cfg(feature = "kafka")]
fn cap_delivery_timeout(mut producer: KafkaConfig, holds: bool) -> KafkaConfig {
    let set = [MESSAGE_TIMEOUT, DELIVERY_TIMEOUT]
        .iter()
        .any(|name| producer.librdkafka_overrides.contains_key(*name));
    if holds && !set {
        producer.librdkafka_overrides.insert(
            MESSAGE_TIMEOUT.to_string(),
            next_hop_send_timeout_ms().to_string(),
        );
    }
    producer
}

/// Record what a transformed batch produced.
///
/// `painless_stats` and the `GeoIP` cache count cumulatively for the process,
/// so their counters take the total.
// The cache's size is bounded far below 2^53, so the f64 cast is exact.
#[allow(clippy::cast_precision_loss)]
fn record_batch(metrics: &TransformMetrics, outcome: BatchOutcome) {
    metrics.events_transformed.increment(outcome.emitted as u64);
    metrics.events_dropped.increment(outcome.dropped as u64);
    metrics.events_errored.increment(outcome.errored as u64);
    metrics
        .events_unparsed_original_restored
        .increment(outcome.restored as u64);
    metrics.dfe.records_filtered(outcome.dropped as u64);
    metrics
        .app
        .records_processed
        .increment(outcome.emitted as u64);
    metrics.app.records_error.increment(outcome.errored as u64);

    metrics
        .painless_handled
        .absolute(dfe_runtime::painless_stats::handled());
    metrics
        .painless_unhandled
        .absolute(dfe_runtime::painless_stats::unhandled());

    let geoip = dfe_runtime::enrichment::geoip_global::cache_stats();
    metrics.geoip_cache_hits.absolute(geoip.hits);
    metrics.geoip_cache_misses.absolute(geoip.misses);
    metrics.geoip_cache_size.set(geoip.size as f64);
}

/// Log the batch's envelope when it changes, and count what was wrong with it.
///
/// The counters fire once per batch that saw the condition at all, which is
/// what they have always meant; the log line only on a change, because the
/// steady state is thousands of identical batches. The reported shape is the
/// batch's FIRST event -- detection now runs per event, so a batch spanning two
/// producers raises the counter even where the first event looked ordinary.
fn report_envelope(
    envelopes: &EnvelopeOutcome,
    last: &mut Option<crate::envelope::Detected>,
    metrics: &TransformMetrics,
) {
    if envelopes.contradicted {
        metrics.envelope_contradicted.increment(1);
    }
    for (reason, count) in envelopes.unread.seen() {
        metrics::counter!("endpoint_unread_total", "reason" => reason.label())
            .increment(count as u64);
    }
    for (&source, &count) in &envelopes.unnamed {
        metrics::counter!("endpoint_host_missing_total", "source" => source).increment(count);
    }

    let Some(resolution) = envelopes.first.as_ref() else {
        return;
    };
    let Some(detected) = resolution.detected.as_ref() else {
        return;
    };
    if last.as_ref() == Some(detected) {
        return;
    }
    *last = Some(detected.clone());

    if envelopes.contradicted {
        tracing::warn!(
            configured = ?resolution.delivery.envelope,
            detected = ?detected.family,
            variant = %detected.variant,
            "events do not look like the configured envelope; unwrapping as configured"
        );
    } else {
        tracing::info!(
            envelope = ?resolution.delivery.envelope,
            variant = %detected.variant,
            dataset = resolution.delivery.dataset,
            "envelope in use"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use std::future::Future;

    use super::*;
    use crate::config::{SinkConfig, SourceConfig};

    fn config() -> Config {
        Config {
            source: SourceConfig {
                name: "filebeat.okta.default".into(),
                mode: crate::config::Mode::Agent,
                detect: crate::config::DetectConfig::default(),
                transport: crate::config::Transport::Bus,
                listen: String::new(),
                #[cfg(feature = "grpc")]
                listen_tls: None,
                #[cfg(feature = "grpc")]
                allow_insecure_transport: false,
                envelope: crate::envelope::EnvelopeSetting::Auto,
                topics: vec!["in".into()],
                batch_size: 100,
                max_batch_bytes: crate::config::default_max_batch_bytes(),
                group_id: "g".into(),
                brokers: vec!["localhost:9092".into()],
                acknowledgements: AcknowledgementsConfig::default(),
                conf: serde_json::Map::new(),
            },
            sink: SinkConfig {
                topic: "out".into(),
                transport: crate::config::Transport::Bus,
                endpoint: String::new(),
                #[cfg(feature = "grpc")]
                endpoint_tls: None,
                brokers: Some(vec!["other:9092".into()]),
                max_message_bytes: crate::config::default_max_message_bytes(),
            },
            geoip: scalo::geoip_download::GeoIpConfig::default(),
            dlq: scalo::dlq::DlqConfig::default(),
            #[cfg(feature = "kafka")]
            kafka: crate::config::KafkaSection::default(),
        }
    }

    /// The DLQ writes over the bus the service uses, and a deployment with no
    /// broker builds no Kafka client.
    #[cfg(feature = "kafka")]
    #[test]
    fn dead_letters_take_the_bus_only_where_there_is_one() {
        use crate::config::Transport::{Bus, Direct};

        for (source, sink, broker) in [
            (Bus, Bus, Some("other:9092")),
            (Direct, Bus, Some("other:9092")),
            (Bus, Direct, Some("localhost:9092")),
            (Direct, Direct, None),
        ] {
            let mut config = config();
            config.source.transport = source;
            config.sink.transport = sink;
            let (dlq, kafka) = dead_letter_backends(&config);
            assert_eq!(
                kafka.map(|k| k.brokers.join(",")).as_deref(),
                broker,
                "{source:?} to {sink:?}"
            );
            assert_eq!(
                dlq.kafka.enabled,
                broker.is_some(),
                "{source:?} to {sink:?}"
            );
        }
    }

    /// The bus arm's own surface: the two Kafka config builders and the
    /// credential pairing they are checked against. A grpc-only build has no
    /// `KafkaConfig` to build, so none of this exists there.
    #[cfg(feature = "kafka")]
    mod bus {
        use super::*;

        #[test]
        fn consumer_subscribes_to_the_configured_topics() {
            let kc = consumer_config(&config());
            assert_eq!(kc.topics, vec!["in".to_string()]);
            assert_eq!(kc.group, "g");
            assert_eq!(kc.brokers, ["localhost:9092".to_string()]);
        }

        #[test]
        fn producer_uses_the_sink_brokers_when_set() {
            assert_eq!(
                producer_config(&config()).brokers,
                ["other:9092".to_string()]
            );
        }

        #[test]
        fn producer_falls_back_to_source_brokers() {
            let mut c = config();
            c.sink.brokers = None;
            assert_eq!(producer_config(&c).brokers, ["localhost:9092".to_string()]);
        }

        #[test]
        fn consumer_and_producer_have_distinct_client_ids() {
            let c = config();
            assert_ne!(consumer_config(&c).client_id, producer_config(&c).client_id);
        }

        /// The producer puts on the wire what the default budget passes: its
        /// `message.max.bytes` is the stack's record ceiling, above the budget.
        #[test]
        fn the_producer_carries_what_the_default_budget_passes() {
            let resolved = producer_config(&config()).sizing.resolved_producer_map();
            let ceiling: usize = resolved
                .get("message.max.bytes")
                .expect("the producer names a record ceiling")
                .parse()
                .unwrap();
            assert_eq!(ceiling, crate::config::PIPELINE_MESSAGE_MAX_BYTES);
            assert!(crate::config::default_max_message_bytes() < ceiling);
        }

        /// A ceiling the producer config already names is the operator's, for a
        /// broker whose own limit is lower.
        #[test]
        fn an_explicit_producer_ceiling_is_kept() {
            let mut explicit = KafkaConfig::default();
            explicit.sizing.producer.message_max_bytes = Some(1_000_000);
            assert_eq!(
                pin_record_ceiling(explicit)
                    .sizing
                    .producer
                    .message_max_bytes,
                Some(1_000_000)
            );
        }

        /// The `message.timeout.ms` the bus sink's producer is built with.
        fn delivery_timeout(producer: &KafkaConfig) -> Option<&str> {
            producer
                .librdkafka_overrides
                .get(MESSAGE_TIMEOUT)
                .map(String::as_str)
        }

        /// A delivery report after the hold is spent comes back to a sender
        /// that was already told to retry, so a held push caps the producer's
        /// timeout inside the hold.
        #[test]
        fn a_held_push_caps_the_producer_delivery_timeout_inside_the_hold() {
            let mut c = config();
            assert_eq!(
                delivery_timeout(&producer_config(&c)),
                None,
                "the bus source holds no push, so librdkafka's default stands"
            );

            c.source.transport = crate::config::Transport::Direct;
            let held = producer_config(&c);
            let capped: u64 = delivery_timeout(&held)
                .expect("a held push caps the delivery timeout")
                .parse()
                .unwrap();
            assert_eq!(capped, next_hop_send_timeout_ms());
            assert!(u128::from(capped) < push_max_hold().as_millis());

            c.source.acknowledgements = AcknowledgementsConfig::new(false);
            assert_eq!(
                delivery_timeout(&producer_config(&c)),
                None,
                "a source answered at receipt holds nothing"
            );

            let explicit = KafkaConfig::default().with_override(MESSAGE_TIMEOUT, "60000");
            assert_eq!(
                delivery_timeout(&cap_delivery_timeout(explicit, true)),
                Some("60000"),
                "an explicit librdkafka setting is the operator's"
            );

            let aliased = KafkaConfig::default().with_override(DELIVERY_TIMEOUT, "60000");
            assert_eq!(
                delivery_timeout(&cap_delivery_timeout(aliased, true)),
                None,
                "the same setting by its other name is too"
            );
        }

        /// The whole point of reading the environment: a mounted secret has to
        /// reach the transport, on both the consumer and the producer.
        #[test]
        fn mounted_credentials_reach_both_transports() {
            let kafka = KafkaConfig {
                security_protocol: "sasl_ssl".into(),
                sasl_mechanism: Some("SCRAM-SHA-512".into()),
                sasl_username: Some("svc".into()),
                sasl_password: Some("hunter2".into()),
                ..KafkaConfig::default()
            };

            // What `..transport_defaults()` carries through -- the struct-update
            // syntax the two builders use keeps every field they do not name.
            let consumer = KafkaConfig {
                brokers: vec!["b:9092".into()],
                ..kafka.clone()
            };
            assert_eq!(consumer.sasl_username.as_deref(), Some("svc"));
            assert_eq!(consumer.security_protocol, "sasl_ssl");
            assert!(check_credentials(&kafka).is_ok());
        }

        /// The defect: credentials mounted, protocol left at the default, so
        /// librdkafka connects anonymously in cleartext and nothing says so.
        #[test]
        fn credentials_without_a_sasl_protocol_are_rejected() {
            let kafka = KafkaConfig {
                sasl_username: Some("svc".into()),
                sasl_password: Some("hunter2".into()),
                ..KafkaConfig::default()
            };
            assert_eq!(kafka.security_protocol, "plaintext");

            let err =
                check_credentials(&kafka).expect_err("plaintext + credentials must be rejected");
            assert!(err.to_string().contains("never be sent"), "{err}");
        }

        #[test]
        fn a_sasl_protocol_without_credentials_is_rejected() {
            let kafka = KafkaConfig {
                security_protocol: "sasl_ssl".into(),
                sasl_mechanism: Some("SCRAM-SHA-512".into()),
                ..KafkaConfig::default()
            };
            assert!(check_credentials(&kafka).is_err());
        }

        #[test]
        fn a_sasl_protocol_without_a_mechanism_is_rejected() {
            let kafka = KafkaConfig {
                security_protocol: "sasl_ssl".into(),
                sasl_username: Some("svc".into()),
                sasl_password: Some("hunter2".into()),
                ..KafkaConfig::default()
            };
            assert!(check_credentials(&kafka).is_err());
        }

        /// An unauthenticated broker is the local and dev-cluster case, and must
        /// not be turned into a startup failure.
        #[test]
        fn plaintext_without_credentials_is_accepted() {
            assert!(check_credentials(&KafkaConfig::default()).is_ok());
        }

        /// scalo's own floor, wired in beside the credential check: SASL PLAIN over
        /// a plaintext transport is refused whatever the environment.
        #[test]
        fn plain_over_a_plaintext_transport_is_refused_in_every_environment() {
            for allow_insecure_transport in [false, true] {
                let kafka = KafkaConfig {
                    security_protocol: "sasl_plaintext".into(),
                    sasl_mechanism: Some("PLAIN".into()),
                    sasl_username: Some("svc".into()),
                    sasl_password: Some("hunter2".into()),
                    allow_insecure_transport,
                    ..KafkaConfig::default()
                };
                // The pairing passes our own check, which is why scalo's is also called.
                assert!(check_credentials(&kafka).is_ok());
                assert!(kafka.validate(false).is_err());
                assert!(kafka.validate(true).is_err());
            }
        }

        /// Verification-skipping TLS and an unencrypted protocol are dev-only.
        #[test]
        fn production_refuses_an_insecure_transport() {
            let skip_verify = KafkaConfig {
                security_protocol: "ssl".into(),
                librdkafka_overrides: [(
                    "enable.ssl.certificate.verification".to_string(),
                    "false".to_string(),
                )]
                .into(),
                ..KafkaConfig::default()
            };
            assert!(skip_verify.validate(false).is_ok());
            assert!(skip_verify.validate(true).is_err());

            let plaintext = KafkaConfig::default();
            assert!(plaintext.validate(false).is_ok());
            let error = plaintext
                .validate(true)
                .expect_err("production refuses plaintext");
            assert!(error.contains("allow_insecure_transport"), "{error}");
        }

        /// `kafka.allow_insecure_transport` reaches both clients, which the
        /// startup check validates, so production then starts over plaintext.
        #[test]
        fn the_kafka_opt_in_lets_production_start_over_plaintext() {
            let file: Config = scalo::yaml::from_str(
                "kafka:\n  allow_insecure_transport: true\nsource:\n  brokers: [localhost:9092]\n",
                "config.yaml",
                scalo::yaml::Profile::Config,
            )
            .expect("the opt-in parses");
            assert!(transport_defaults(&file).allow_insecure_transport);
            for kc in [consumer_config(&file), producer_config(&file)] {
                assert!(kc.allow_insecure_transport);
                assert_eq!(kc.validate(true), Ok(()));
            }
            assert!(!transport_defaults(&config()).allow_insecure_transport);
        }

        /// The inbound byte ceiling has to reach librdkafka, or `batch_size` is
        /// still the only bound on how much memory one fetch can take.
        #[test]
        fn the_consumer_is_bounded_by_bytes_as_well_as_by_count() {
            let mut c = config();
            c.source.max_batch_bytes = 32 * 1024 * 1024;
            let kc = consumer_config(&c);

            assert_eq!(kc.sizing.consumer.fetch_max_bytes, Some(32 * 1024 * 1024));
            // No single partition may fill the whole fetch.
            assert_eq!(
                kc.sizing.consumer.max_partition_fetch_bytes,
                Some(8 * 1024 * 1024)
            );
            assert_eq!(
                kc.sizing.resolved_consumer_map().get("fetch.max.bytes"),
                Some(&(32 * 1024 * 1024).to_string()),
                "the sizing map is what reaches librdkafka"
            );
        }

        /// `kafka.tls` in the file reaches the client config of both sides,
        /// with its trust and its CA files intact.
        #[test]
        fn the_file_tls_section_reaches_both_kafka_clients() {
            let file: Config = scalo::yaml::from_str(
                "kafka:\n  tls:\n    trust: bundle\n    ca_paths: /etc/tls/ca.pem\n    \
                 client_cert_path: /etc/tls/client.crt\n    client_key_path: /etc/tls/client.key\n",
                "config.yaml",
                scalo::yaml::Profile::Config,
            )
            .expect("a kafka.tls section parses");

            let expected_ca: Vec<std::path::PathBuf> = vec!["/etc/tls/ca.pem".into()];
            for kc in [consumer_config(&file), producer_config(&file)] {
                assert_eq!(
                    kc.tls.trust,
                    scalo::tls_config::TrustChoice::Bundle,
                    "trust must reach the client"
                );
                assert_eq!(kc.tls.ca_paths, expected_ca);
                assert_eq!(kc.tls.client_cert_path, Some("/etc/tls/client.crt".into()));
                assert_eq!(kc.tls.client_key_path, Some("/etc/tls/client.key".into()));
            }
        }

        /// The section refuses a key it does not declare, so a flat `ssl_*` key
        /// or a misplaced one fails the load rather than being ignored.
        #[test]
        fn a_removed_or_unknown_kafka_key_fails_the_load() {
            let removed = scalo::yaml::from_str::<Config>(
                "kafka:\n  tls:\n    ssl_ca_location: /etc/tls/ca.pem\n",
                "config.yaml",
                scalo::yaml::Profile::Config,
            );
            assert!(removed.is_err(), "ssl_ca_location under tls must fail");

            let unknown = scalo::yaml::from_str::<Config>(
                "kafka:\n  brokers: [kafka:9093]\n",
                "config.yaml",
                scalo::yaml::Profile::Config,
            );
            assert!(unknown.is_err(), "brokers is not a kafka section key here");
        }
    }

    /// A controller as `bound_intake` builds it, with no receive seen yet.
    fn fresh_budget() -> Arc<scalo::ByteBudgetController> {
        let mut engine = BatchEngine::new(engine_config(&config()));
        bound_intake(&mut engine, &config(), None)
    }

    /// The reading is the larger of the record fill and the byte fill, each
    /// against the limits the receive was called with. A receive keeps the record
    /// that crosses the byte budget, so the byte fill stops at 1.
    #[test]
    fn saturation_reads_empty_half_and_full() {
        const MAX_RECORDS: usize = 1_000;
        const MAX_BYTES: u64 = 1_000_000;
        // (records, bytes, expected reading)
        let rows: [(usize, u64, f64); 8] = [
            (0, 0, 0.0),
            (100, 0, 0.1),
            (500, 0, 0.5),
            (MAX_RECORDS, 0, 1.0),
            (0, MAX_BYTES / 2, 0.5),
            (0, MAX_BYTES, 1.0),
            (100, MAX_BYTES * 2, 1.0),
            (1, MAX_BYTES / 2, 0.5),
        ];
        for (records, bytes, expected) in rows {
            let budget = fresh_budget();
            assert!(
                budget.saturation().abs() < f64::EPSILON,
                "no receive yet reads empty"
            );
            budget.note_receive(records, bytes, MAX_RECORDS, MAX_BYTES);
            let read = budget.saturation();
            assert!(
                (read - expected).abs() < f64::EPSILON,
                "{records} records and {bytes} bytes read as {read}, not {expected}"
            );
        }
    }

    // -- What the sink answers --------------------------------------------

    /// What the sink answers, scripted, so the branches that need a broker to
    /// reach in production are reachable here.
    #[derive(Clone, Copy)]
    enum Answer {
        Backpressured,
        Fatal,
        Timeout,
        FilteredDlq,
        RetryAfter,
        Reject,
        /// A block holding the record `{"i":1}` is answered `FilteredDlq`
        /// whole, and a single record answers for itself: every record but
        /// that one is sent.
        PartlySent,
        /// The first send is taken, the second is backpressured, and every
        /// later one is taken.
        TakenThenBackpressured,
        /// The first send is dead-lettered on every attempt, and the second is
        /// backpressured once.
        DeadThenBackpressured,
    }

    struct Scripted {
        answer: Answer,
        attempts: std::sync::atomic::AtomicUsize,
    }

    impl Scripted {
        fn new(answer: Answer) -> Self {
            Self {
                answer,
                attempts: std::sync::atomic::AtomicUsize::new(0),
            }
        }

        fn attempts(&self) -> usize {
            self.attempts.load(std::sync::atomic::Ordering::Relaxed)
        }

        fn reply(&self) -> SendResult {
            let earlier = self
                .attempts
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            match self.answer {
                Answer::TakenThenBackpressured | Answer::DeadThenBackpressured if earlier == 1 => {
                    SendResult::Backpressured
                }
                // The retry starts at the third send.
                Answer::DeadThenBackpressured if earlier == 0 || earlier == 2 => {
                    SendResult::FilteredDlq
                }
                // `PartlySent` answers through `send_batch` alone.
                Answer::PartlySent
                | Answer::TakenThenBackpressured
                | Answer::DeadThenBackpressured => SendResult::Ok,
                Answer::Backpressured => SendResult::Backpressured,
                Answer::Fatal => {
                    SendResult::Fatal(TransportError::Connection("broker gone".into()))
                }
                Answer::Timeout => SendResult::Fatal(TransportError::Timeout),
                Answer::FilteredDlq => SendResult::FilteredDlq,
                Answer::RetryAfter => SendResult::RetryAfter(Duration::from_millis(50)),
                Answer::Reject => SendResult::Reject(TransportError::Send("refused".into())),
            }
        }
    }

    impl scalo::transport::TransportBase for Scripted {
        fn close(&self) -> impl Future<Output = scalo::transport::TransportResult<()>> + Send {
            std::future::ready(Ok(()))
        }
        fn is_healthy(&self) -> bool {
            true
        }
        fn name(&self) -> &'static str {
            "scripted"
        }
        fn delivery_guarantee(&self) -> scalo::transport::DeliveryGuarantee {
            scalo::transport::DeliveryGuarantee::Acknowledged
        }
    }

    impl TransportSender for Scripted {
        fn send(
            &self,
            _destination: &str,
            _payload: bytes::Bytes,
        ) -> impl Future<Output = SendResult> + Send {
            std::future::ready(self.reply())
        }

        /// Answer the BLOCK directly.
        fn send_batch(&self, records: &[Record]) -> impl Future<Output = SendResult> + Send {
            if matches!(self.answer, Answer::PartlySent) {
                self.attempts
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let dead = records.iter().any(|r| r.payload.as_ref() == br#"{"i":1}"#);
                return std::future::ready(if dead {
                    SendResult::FilteredDlq
                } else {
                    SendResult::Ok
                });
            }
            std::future::ready(self.reply())
        }
    }

    /// `count` records addressed at the sink topic, which is what the
    /// transform half hands the sink.
    fn records(count: usize) -> Vec<Record> {
        let topic: Arc<str> = Arc::from("out");
        (0..count)
            .map(|i| outbound_record(format!("{{\"i\":{i}}}").into_bytes(), &topic))
            .collect()
    }

    fn test_manager() -> &'static scalo::metrics::MetricsManager {
        static MANAGER: std::sync::OnceLock<scalo::metrics::MetricsManager> =
            std::sync::OnceLock::new();
        MANAGER.get_or_init(|| scalo::metrics::MetricsManager::new("transform_elastic_test"))
    }

    fn test_metrics() -> TransformMetrics {
        TransformMetrics::register(test_manager(), "0.0.0-test", "test")
    }

    /// The counter whose name ends in `suffix`, summed over its series.
    fn counted(suffix: &str) -> f64 {
        let text = test_manager().render();
        assert!(!text.is_empty(), "no metrics recorder is installed");
        text.lines()
            .filter(|line| !line.starts_with('#'))
            .filter_map(|line| line.rsplit_once(' '))
            .filter(|(series, _)| {
                series
                    .split('{')
                    .next()
                    .is_some_and(|name| name.ends_with(suffix))
            })
            .filter_map(|(_, value)| value.parse::<f64>().ok())
            .sum()
    }

    /// Whether the pipeline waits this failure out rather than stopping.
    fn is_transient(error: &EngineError) -> bool {
        matches!(error, EngineError::Transport(e) if e.is_recoverable())
    }

    /// `send_each`, and how many records it left for the DLQ.
    async fn send_counting(
        sink: &Scripted,
        records: Vec<Record>,
        budget: usize,
    ) -> (Result<(), EngineError>, usize) {
        let mut dead = Vec::new();
        let result = send_each(sink, &test_metrics(), &records, budget, &mut dead).await;
        (result, dead.len())
    }

    async fn send(sink: &Scripted, records: Vec<Record>, budget: usize) -> Result<(), EngineError> {
        send_counting(sink, records, budget).await.0
    }

    /// Backpressure is the NORMAL answer from a slow or unreachable sink, so it
    /// must reach the pipeline as something it retries, and never as delivery.
    #[tokio::test]
    async fn backpressure_is_handed_back_for_the_pipeline_to_retry() {
        for answer in [Answer::Backpressured, Answer::RetryAfter] {
            let sink = Scripted::new(answer);
            let error = send(&sink, records(3), 1_000_000)
                .await
                .expect_err("backpressure is not delivery");

            assert!(is_transient(&error), "the pipeline would stop on {error}");
            assert_eq!(sink.attempts(), 1, "the pipeline retries, not the sink");
        }
    }

    /// A timeout reads the same way: the sink may take it next time.
    #[tokio::test]
    async fn a_timed_out_send_is_retried() {
        let sink = Scripted::new(Answer::Timeout);
        let error = send(&sink, records(1), 1_000_000)
            .await
            .expect_err("a timeout is not delivery");
        assert!(is_transient(&error), "the pipeline would stop on {error}");
    }

    /// A refusal no retry can fix stops the loop, which leaves the block
    /// unreleased so a restart reads it again.
    #[tokio::test]
    async fn a_permanent_refusal_stops_the_loop() {
        let sink = Scripted::new(Answer::Fatal);
        let error = send(&sink, records(1), 1_000_000)
            .await
            .expect_err("a fatal send is not delivery");
        assert!(!is_transient(&error), "a permanent refusal was retried");
    }

    /// A send the sink dead-letters is handed back as a dead letter, and the
    /// rest of the block still goes: a deterministic refusal retried is a
    /// stalled partition.
    #[tokio::test]
    async fn a_dead_lettered_send_does_not_stall_the_block() {
        for answer in [Answer::FilteredDlq, Answer::Reject] {
            let sink = Scripted::new(answer);
            let payload = records(1)[0].payload.len();

            let (result, dead_letters) = send_counting(&sink, records(3), payload).await;
            result.expect("a dead-lettered send is handled");
            assert_eq!(sink.attempts(), 3, "every block must still be offered");
            assert_eq!(dead_letters, 3, "each block of one names its record");
        }
    }

    /// A block answered `FilteredDlq` names no record, so its records are sent
    /// one at a time: the records the sink took are delivered, and only the one
    /// it dead-letters goes to the DLQ.
    #[tokio::test]
    async fn a_partly_sent_block_hands_back_only_its_dead_letter() {
        let sink = Scripted::new(Answer::PartlySent);

        let (result, dead_letters) = send_counting(&sink, records(3), 1_000_000).await;
        result.expect("a partly sent block is handled");
        assert_eq!(sink.attempts(), 4, "the block, then each of its records");
        assert_eq!(dead_letters, 1);
    }

    /// The first failed send stops the block, so no later send is counted
    /// delivered while an earlier one is still unconfirmed.
    #[tokio::test]
    async fn the_first_failed_send_ends_the_attempt() {
        let sink = Scripted::new(Answer::Backpressured);
        let payload = records(1)[0].payload.len();

        let _ = send(&sink, records(3), payload).await;
        assert_eq!(sink.attempts(), 1);
    }

    /// The pipeline retries a failed block whole, so a send the first attempt
    /// landed is counted once, by the attempt that lands them all.
    #[tokio::test]
    async fn a_retried_block_counts_each_record_delivered_once() {
        let sink = Scripted::new(Answer::TakenThenBackpressured);
        let payload = records(1)[0].payload.len();
        // Registers the counters, so the first read has a recorder to render.
        let _registered = test_metrics();
        let before = counted("records_delivered_total");

        send(&sink, records(3), payload)
            .await
            .expect_err("the second send is refused");
        send(&sink, records(3), payload)
            .await
            .expect("the retry lands");

        assert_eq!(sink.attempts(), 5, "two sends, then all three again");
        let delivered = counted("records_delivered_total") - before;
        assert!((delivered - 3.0).abs() < f64::EPSILON, "{delivered}");
    }

    /// A dead letter is handed back by the attempt that lands the block, so a
    /// retried block writes it to the DLQ once.
    #[tokio::test]
    async fn a_retried_block_hands_back_its_dead_letter_once() {
        let sink = Scripted::new(Answer::DeadThenBackpressured);
        let payload = records(1)[0].payload.len();

        let (first, early) = send_counting(&sink, records(3), payload).await;
        first.expect_err("the second send is refused");
        let (retry, dead_letters) = send_counting(&sink, records(3), payload).await;
        retry.expect("the retry lands");

        assert_eq!((early, dead_letters), (0, 1));
        assert_eq!(sink.attempts(), 5, "two sends, then all three again");
    }

    /// The ladder has a rung at this stage's depth, and its next hop is given
    /// up on inside the hold.
    #[test]
    fn the_hold_ladder_has_a_rung_for_this_stage() {
        assert!(Duration::from_millis(next_hop_send_timeout_ms()) < push_max_hold());
    }

    /// A direct send gives up inside the hold, so a slow next hop is retried
    /// before the push in front of it is answered.
    #[cfg(feature = "grpc")]
    #[test]
    fn a_direct_send_gives_up_inside_the_hold() {
        let mut c = config();
        c.sink.transport = crate::config::Transport::Direct;
        c.sink.endpoint = "http://loader:50051".into();

        let grpc = sink_transport(&c).unwrap().grpc.unwrap();
        assert_eq!(grpc.send_timeout_ms, next_hop_send_timeout_ms());
        assert!(
            u128::from(grpc.send_timeout_ms) < push_max_hold().as_millis(),
            "a send outlasting the hold lands after its push was answered"
        );
    }

    /// `source.listen_tls` and `sink.endpoint_tls` from the config file reach
    /// scalo's listener and client configs, and neither is set by default.
    #[cfg(feature = "grpc")]
    #[test]
    fn grpc_tls_sections_reach_the_transport_configs() {
        use scalo::tls::{ClientTlsConfig, CryptoProfile, ServerTlsConfig, TrustChoice};

        let yaml = "source:\n  name: filebeat.okta.default\n  transport: direct\n  \
                    listen: 0.0.0.0:6000\n  listen_tls:\n    profile: cnsa2\n    \
                    cert_file: /etc/tls/tls.crt\n    key_file: /etc/tls/tls.key\n\
                    sink:\n  topic: okta_load\n  transport: direct\n  \
                    endpoint: https://dfe-loader:6000\n  endpoint_tls:\n    profile: cnsa2\n    \
                    trust: bundle\n    ca_paths: /etc/tls/ca.crt\n";
        let c: Config =
            scalo::yaml::from_str(yaml, "config.yaml", scalo::yaml::Profile::Config).unwrap();

        let listener = source_transport(&c).unwrap().grpc.unwrap();
        assert_eq!(listener.listen.as_deref(), Some("0.0.0.0:6000"));
        assert_eq!(
            listener.listen_tls,
            Some(ServerTlsConfig {
                profile: CryptoProfile::Cnsa2,
                ..ServerTlsConfig::from_files("/etc/tls/tls.crt", "/etc/tls/tls.key")
            })
        );

        let sink = sink_transport(&c).unwrap().grpc.unwrap();
        assert_eq!(sink.endpoint.as_deref(), Some("https://dfe-loader:6000"));
        assert_eq!(sink.send_timeout_ms, next_hop_send_timeout_ms());
        assert_eq!(
            sink.tls,
            Some(ClientTlsConfig {
                profile: CryptoProfile::Cnsa2,
                trust: TrustChoice::Bundle,
                ca_paths: vec!["/etc/tls/ca.crt".into()],
                ..ClientTlsConfig::default()
            })
        );

        let mut plaintext = config();
        plaintext.source.transport = crate::config::Transport::Direct;
        plaintext.sink.transport = crate::config::Transport::Direct;
        assert_eq!(
            source_transport(&plaintext)
                .unwrap()
                .grpc
                .unwrap()
                .listen_tls,
            None
        );
        assert_eq!(sink_transport(&plaintext).unwrap().grpc.unwrap().tls, None);
    }

    /// In production a plaintext listener off loopback binds only with
    /// `source.allow_insecure_transport`. This crate forbids the unsafe
    /// `set_var`, so `APP_ENV` is set on a child run of this same test.
    #[cfg(feature = "grpc")]
    #[tokio::test]
    async fn a_production_plaintext_listener_binds_only_with_the_opt_in() {
        const PROBE: &str = "TRANSFORM_ELASTIC_PRODUCTION_LISTENER_PROBE";
        if std::env::var_os(PROBE).is_some() {
            let guard = Arc::new(scalo::MemoryGuard::new(scalo::MemoryGuardConfig::default()));
            let mut c = config();
            c.source.transport = crate::config::Transport::Direct;
            c.source.listen = "0.0.0.0:0".into();
            let error = build_receiver(&c, None, &guard)
                .await
                .err()
                .expect("production refuses a plaintext listener off loopback")
                .to_string();
            assert!(error.contains("allow_insecure_transport"), "{error}");

            c.source.allow_insecure_transport = true;
            let _listener = build_receiver(&c, None, &guard)
                .await
                .expect("the opt-in binds");
            return;
        }

        let test = concat!(
            module_path!(),
            "::a_production_plaintext_listener_binds_only_with_the_opt_in"
        );
        let name = test.split_once("::").map_or(test, |(_, name)| name);
        let out = std::process::Command::new(std::env::current_exe().expect("test binary path"))
            .args([name, "--exact", "--nocapture"])
            .env(PROBE, "1")
            .env("APP_ENV", "production")
            .env_remove("ENVIRONMENT")
            .env_remove("ENV")
            .output()
            .expect("the test binary runs");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success() && stdout.contains("1 passed"),
            "{stdout}{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    /// A gRPC `send_batch` block is ONE RPC message against scalo's 16 MiB
    /// ceiling, so the block is bounded by the same budget a Kafka record is.
    #[test]
    fn a_block_is_bounded_by_the_per_message_budget() {
        let topic: Arc<str> = Arc::from("out");
        let records: Vec<Record> = (0..10)
            .map(|_| outbound_record(vec![b'x'; 400], &topic))
            .collect();

        let blocks = blocks(&records, 1000);
        assert_eq!(
            blocks.len(),
            5,
            "two 400-byte records fit a 1000-byte block"
        );
        for block in &blocks {
            let bytes: usize = block.iter().map(|r| r.payload.len()).sum();
            assert!(bytes <= 1000, "block of {bytes} bytes");
            for record in *block {
                assert_eq!(record.key.as_deref(), Some("out"));
            }
        }
    }

    /// A payload at or above the budget still has to go out, so a block always
    /// takes at least one record.
    #[test]
    fn a_payload_at_the_budget_goes_out_in_a_block_of_its_own() {
        let topic: Arc<str> = Arc::from("out");
        let records = vec![
            outbound_record(vec![b'x'; 10], &topic),
            outbound_record(vec![b'y'; 4000], &topic),
            outbound_record(vec![b'z'; 10], &topic),
        ];

        let blocks = blocks(&records, 100);
        assert_eq!(blocks.len(), 3);
        assert_eq!(blocks[1].len(), 1);
        assert_eq!(blocks[1][0].payload.len(), 4000);
    }

    #[test]
    fn no_records_is_no_blocks() {
        assert_eq!(blocks(&[], 100), [] as [&[scalo::Record]; 0]);
    }

    // -- The loop over an in-process source ---------------------------------

    /// A sink that refuses its first `refusals` sends, then keeps what it is
    /// given, and names every record over `ceiling` bytes one it would refuse.
    struct Flaky {
        refusals: usize,
        ceiling: usize,
        attempts: std::sync::atomic::AtomicUsize,
        delivered: std::sync::Mutex<Vec<bytes::Bytes>>,
    }

    impl Flaky {
        fn new(refusals: usize, ceiling: usize) -> Self {
            Self {
                refusals,
                ceiling,
                attempts: std::sync::atomic::AtomicUsize::new(0),
                delivered: std::sync::Mutex::new(Vec::new()),
            }
        }

        fn attempts(&self) -> usize {
            self.attempts.load(std::sync::atomic::Ordering::Relaxed)
        }

        fn delivered(&self) -> Vec<bytes::Bytes> {
            self.delivered.lock().unwrap().clone()
        }

        /// Poll until `count` records have been delivered.
        async fn wait_for(&self, count: usize) {
            while self.delivered().len() < count {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        }
    }

    impl scalo::transport::TransportBase for Flaky {
        fn close(&self) -> impl Future<Output = scalo::transport::TransportResult<()>> + Send {
            std::future::ready(Ok(()))
        }
        fn is_healthy(&self) -> bool {
            true
        }
        fn name(&self) -> &'static str {
            "flaky"
        }
        fn delivery_guarantee(&self) -> scalo::transport::DeliveryGuarantee {
            scalo::transport::DeliveryGuarantee::Acknowledged
        }
    }

    impl TransportSender for Flaky {
        fn send(
            &self,
            _destination: &str,
            _payload: bytes::Bytes,
        ) -> impl Future<Output = SendResult> + Send {
            std::future::ready(SendResult::Fatal(TransportError::Internal(
                "the loop sends blocks".into(),
            )))
        }

        fn send_batch(&self, records: &[Record]) -> impl Future<Output = SendResult> + Send {
            let attempt = self
                .attempts
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let result = if attempt < self.refusals {
                SendResult::Backpressured
            } else {
                self.delivered
                    .lock()
                    .unwrap()
                    .extend(records.iter().map(|r| r.payload.clone()));
                SendResult::Ok
            };
            std::future::ready(result)
        }

        fn dead_letter_reason(
            &self,
            record: &Record,
        ) -> Option<scalo::transport::DeadLetterReason> {
            (record.payload.len() > self.ceiling).then_some(
                scalo::transport::DeadLetterReason::TooLarge {
                    bytes: record.payload.len(),
                    limit: self.ceiling,
                },
            )
        }
    }

    /// One Beats-wrapped okta event with its `uuid` set to `uuid` and `pad`
    /// bytes added to `displayMessage`, which the transform carries through.
    fn okta_event(uuid: &str, pad: usize) -> Vec<u8> {
        let raw = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/unencumbered/okta/panther-okta-systemlog.ndjson"
        ))
        .unwrap();
        let line = raw.lines().find(|l| !l.trim().is_empty()).unwrap();
        let mut vendor: serde_json::Value = serde_json::from_str(line).unwrap();
        vendor["uuid"] = serde_json::Value::String(uuid.into());
        if pad > 0 {
            vendor["displayMessage"] = serde_json::Value::String("x".repeat(pad));
        }
        serde_json::to_vec(&serde_json::json!({ "message": vendor.to_string() })).unwrap()
    }

    /// An in-process source holding `events`, one record each.
    async fn memory_source(events: Vec<Vec<u8>>) -> AnyReceiver {
        let defaults = scalo::transport::MemoryConfig::default();
        // `inject` waits on a full channel, so the buffer holds every event.
        let buffer_size = events.len().max(defaults.buffer_size);
        let source =
            scalo::transport::memory::MemoryTransport::new(&scalo::transport::MemoryConfig {
                recv_timeout_ms: 50,
                buffer_size,
                ..defaults
            })
            .unwrap();
        for event in events {
            source.inject(Some("in"), event).await.unwrap();
        }
        AnyReceiver::Memory(source)
    }

    /// A sink that refuses for longer than any fixed retry budget is waited out:
    /// the loop retries the same block until the sink takes it, and does not
    /// stop on its own.
    #[tokio::test(start_paused = true)]
    async fn a_sink_refusing_past_a_retry_budget_is_waited_out() {
        // Well past the eight attempts a fixed budget used to allow.
        const REFUSALS: usize = 40;

        let config = config();
        let engine = with_dead_letters(BatchEngine::new(engine_config(&config)));
        let consumer = memory_source(vec![okta_event("held", 0)]).await;
        let sink = Flaky::new(REFUSALS, usize::MAX);
        let shutdown = CancellationToken::new();
        let metrics = test_metrics();

        let run = run_loop(
            &config, &engine, &consumer, &sink, &shutdown, &metrics, None,
        );
        tokio::pin!(run);
        tokio::select! {
            result = &mut run => panic!("the loop stopped while the sink refused: {result:?}"),
            () = sink.wait_for(1) => {}
        }
        assert_eq!(sink.attempts(), REFUSALS + 1, "every refusal was retried");

        shutdown.cancel();
        run.await.expect("the loop stops cleanly on shutdown");
        assert_eq!(
            sink.delivered().len(),
            1,
            "the held event went once it could"
        );
    }

    /// A record the sink would refuse never reaches it and does not hold up
    /// the block: the event beside it is delivered, and so is the next block.
    #[tokio::test(start_paused = true)]
    async fn a_record_the_sink_would_refuse_is_screened_out() {
        const CEILING: usize = 16 * 1024;

        let config = config();
        let engine = with_dead_letters(BatchEngine::new(engine_config(&config)));
        let consumer =
            memory_source(vec![okta_event("kept", 0), okta_event("big", 64 * 1024)]).await;
        let sink = Flaky::new(0, CEILING);
        let shutdown = CancellationToken::new();
        let metrics = test_metrics();

        let run = run_loop(
            &config, &engine, &consumer, &sink, &shutdown, &metrics, None,
        );
        tokio::pin!(run);
        tokio::select! {
            result = &mut run => panic!("the loop stopped: {result:?}"),
            () = sink.wait_for(1) => {}
        }
        if let AnyReceiver::Memory(source) = &consumer {
            source
                .inject(Some("in"), okta_event("next", 0))
                .await
                .unwrap();
        }
        tokio::select! {
            result = &mut run => panic!("the loop stopped: {result:?}"),
            () = sink.wait_for(2) => {}
        }

        shutdown.cancel();
        run.await.expect("the loop stops cleanly on shutdown");

        let delivered = sink.delivered();
        assert_eq!(delivered.len(), 2, "only the events the sink can take");
        for payload in &delivered {
            assert!(
                payload.len() <= CEILING,
                "a refused record reached the sink"
            );
        }
    }

    /// A sink that takes every send and notes the batch saturation the loop
    /// had pushed for the block the send came from.
    struct Sampling {
        pressure: Arc<scalo::ScalingPressure>,
        saturations: std::sync::Mutex<Vec<f64>>,
    }

    impl Sampling {
        fn new(pressure: Arc<scalo::ScalingPressure>) -> Self {
            Self {
                pressure,
                saturations: std::sync::Mutex::new(Vec::new()),
            }
        }

        fn saturations(&self) -> Vec<f64> {
            self.saturations.lock().unwrap().clone()
        }

        /// Poll until `count` sends have arrived.
        async fn wait_for(&self, count: usize) {
            while self.saturations().len() < count {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        }
    }

    impl scalo::transport::TransportBase for Sampling {
        fn close(&self) -> impl Future<Output = scalo::transport::TransportResult<()>> + Send {
            std::future::ready(Ok(()))
        }
        fn is_healthy(&self) -> bool {
            true
        }
        fn name(&self) -> &'static str {
            "sampling"
        }
        fn delivery_guarantee(&self) -> scalo::transport::DeliveryGuarantee {
            scalo::transport::DeliveryGuarantee::Acknowledged
        }
    }

    impl TransportSender for Sampling {
        fn send(
            &self,
            _destination: &str,
            _payload: bytes::Bytes,
        ) -> impl Future<Output = SendResult> + Send {
            std::future::ready(SendResult::Fatal(TransportError::Internal(
                "the loop sends blocks".into(),
            )))
        }

        fn send_batch(&self, _records: &[Record]) -> impl Future<Output = SendResult> + Send {
            let saturation = self
                .pressure
                .snapshot()
                .components
                .iter()
                .find(|c| c.name == "batch_saturation")
                .map_or(f64::NAN, |c| c.raw_value);
            self.saturations.lock().unwrap().push(saturation);
            std::future::ready(SendResult::Ok)
        }
    }

    /// The batch saturation the loop pushed for the first block, with the
    /// governor on and `queued` records waiting. `batch_size` is 20,000, so only
    /// the governor's record cap, 2,000 on the default profile, bounds a receive.
    async fn first_saturation(queued: usize) -> f64 {
        let mut config = config();
        config.source.batch_size = 20_000;
        let guard = Arc::new(scalo::MemoryGuard::new(scalo::MemoryGuardConfig::default()));
        let governor = scalo::SelfRegulationConfig::default()
            .build(Arc::clone(&guard))
            .expect("self-regulation is on by default");
        let mut engine = with_dead_letters(BatchEngine::new(engine_config(&config)));
        let budget = bound_intake(&mut engine, &config, Some(&governor));

        let pressure = Arc::new(scalo::ScalingPressure::new(
            scalo::ScalingPressureConfig::default(),
            vec![scalo::ScalingComponent::new("batch_saturation", 1.0, 1.0)],
        ));
        let scaling = ScalingSignals {
            pressure: Arc::clone(&pressure),
            memory: guard,
            budget,
        };
        let consumer = memory_source(vec![okta_event("governed", 0); queued]).await;
        let sink = Sampling::new(Arc::clone(&pressure));
        let shutdown = CancellationToken::new();
        let metrics = test_metrics();

        let run = run_loop(
            &config,
            &engine,
            &consumer,
            &sink,
            &shutdown,
            &metrics,
            Some(&scaling),
        );
        tokio::pin!(run);
        tokio::select! {
            result = &mut run => panic!("the loop stopped: {result:?}"),
            () = sink.wait_for(1) => {}
        }
        shutdown.cancel();
        run.await.expect("the loop stops cleanly on shutdown");
        sink.saturations()[0]
    }

    /// A receive that reached the governor's record cap is a full one and reads
    /// as 1.0, not as 2,000 of the 20,000 configured, and half the cap reads 0.5.
    #[tokio::test(start_paused = true)]
    async fn a_governed_receive_reads_as_its_fill() {
        for (queued, expected) in [(5_000, 1.0), (1_000, 0.5)] {
            let read = first_saturation(queued).await;
            assert!(
                (read - expected).abs() < f64::EPSILON,
                "{queued} queued read as {read}, not {expected}"
            );
        }
    }

    /// A sink that notes how many records each send carried.
    #[derive(Default)]
    struct Calls {
        sizes: std::sync::Mutex<Vec<usize>>,
    }

    impl Calls {
        fn sizes(&self) -> Vec<usize> {
            self.sizes.lock().unwrap().clone()
        }

        async fn wait_for_records(&self, count: usize) {
            while self.sizes().iter().sum::<usize>() < count {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        }
    }

    impl scalo::transport::TransportBase for Calls {
        fn close(&self) -> impl Future<Output = scalo::transport::TransportResult<()>> + Send {
            std::future::ready(Ok(()))
        }
        fn is_healthy(&self) -> bool {
            true
        }
        fn name(&self) -> &'static str {
            "calls"
        }
        fn delivery_guarantee(&self) -> scalo::transport::DeliveryGuarantee {
            scalo::transport::DeliveryGuarantee::Acknowledged
        }
    }

    impl TransportSender for Calls {
        fn send(
            &self,
            _destination: &str,
            _payload: bytes::Bytes,
        ) -> impl Future<Output = SendResult> + Send {
            std::future::ready(SendResult::Fatal(TransportError::Internal(
                "the loop sends blocks".into(),
            )))
        }

        fn send_batch(&self, records: &[Record]) -> impl Future<Output = SendResult> + Send {
            self.sizes.lock().unwrap().push(records.len());
            std::future::ready(SendResult::Ok)
        }
    }

    /// `source.max_batch_bytes` bounds what one receive holds, with the
    /// governor off and with it on: neither scalo's count-only receive nor the
    /// governor's own budget, which grows to its profile's ceiling, keeps a
    /// receive under it on its own.
    #[tokio::test(start_paused = true)]
    async fn max_batch_bytes_bounds_every_receive() {
        const RECORDS: usize = 60;
        const PAD: usize = 10 * 1024;
        let guard = Arc::new(scalo::MemoryGuard::new(scalo::MemoryGuardConfig::default()));
        let governor = scalo::SelfRegulationConfig::default()
            .build(Arc::clone(&guard))
            .expect("self-regulation is on by default");

        for governed in [None, Some(&governor)] {
            let mut config = config();
            config.source.max_batch_bytes = 64 * 1024;
            let mut engine = with_dead_letters(BatchEngine::new(engine_config(&config)));
            let _budget = bound_intake(&mut engine, &config, governed);

            let consumer = memory_source(vec![okta_event("bounded", PAD); RECORDS]).await;
            let sink = Calls::default();
            let shutdown = CancellationToken::new();
            let metrics = test_metrics();
            let run = run_loop(
                &config, &engine, &consumer, &sink, &shutdown, &metrics, None,
            );
            tokio::pin!(run);
            tokio::select! {
                result = &mut run => panic!("the loop stopped: {result:?}"),
                () = sink.wait_for_records(RECORDS) => {}
            }
            shutdown.cancel();
            run.await.expect("the loop stops cleanly on shutdown");

            // A receive stops once it passes the budget, so it holds at most
            // one record more than fits.
            let most = config.source.max_batch_bytes / PAD + 1;
            let sizes = sink.sizes();
            assert!(
                sizes.iter().all(|&n| n <= most),
                "governed: {}, records per send {sizes:?}, at most {most} fit",
                governed.is_some()
            );
        }
    }

    /// A stage for `config`'s source, with nothing behind it.
    fn stage<'a>(
        config: &'a Config,
        consumer: &'a AnyReceiver,
        metrics: &'a TransformMetrics,
    ) -> Stage<'a> {
        let source = crate::registry::source(&config.source.name).unwrap();
        let resolver =
            crate::envelope::Resolver::new(config.source.envelope, source.framing, source.dataset);
        Stage {
            config,
            work: Work::One {
                transform: source.transform,
                resolver,
                conf: SourceConf::default(),
            },
            topic: Arc::from("out"),
            metrics,
            scaling: None,
            consumer,
            state: parking_lot::Mutex::new(LoopState::new()),
        }
    }

    /// A block's output goes out as it fills a send, with none of its records
    /// left behind, and a retry starts at the send that failed: a record that
    /// landed is not sent again.
    #[tokio::test]
    async fn a_block_goes_out_in_pieces_and_a_retry_carries_on() {
        const RECORDS: usize = 30;
        let mut config = config();
        config.sink.max_message_bytes = okta_event("0", 0).len() * 3;
        let (consumer, metrics) = (memory_source(Vec::new()).await, test_metrics());
        let stage = stage(&config, &consumer, &metrics);
        let records: Vec<Record> = (0..RECORDS)
            .map(|n| outbound_record(okta_event(&n.to_string(), 0), &stage.topic))
            .collect();

        stage.begin(&records);
        let sink = Flaky::new(1, usize::MAX);
        assert!(stage.deliver(&sink, Refusals::default()).await.is_err());
        let held = stage.state.lock().block.as_ref().unwrap().out.len();
        assert!((1..RECORDS / 2).contains(&held), "{held} records in a send");

        stage.deliver(&sink, Refusals::default()).await.unwrap();
        let sent: Vec<String> = sink
            .delivered()
            .iter()
            .map(|payload| {
                let event: serde_json::Value = serde_json::from_slice(payload).unwrap();
                event["event"]["id"].as_str().unwrap().to_owned()
            })
            .collect();
        let want: Vec<String> = (0..RECORDS).map(|n| n.to_string()).collect();
        assert_eq!(sent, want);
        assert!(stage.state.lock().block.is_none());
    }

    /// Every record that fails is a dead letter as it came, with why, whichever
    /// step it failed at. The events beside it still go.
    #[tokio::test]
    async fn a_failed_record_is_dead_lettered_as_it_came() {
        const CEILING: usize = 16 * 1024;
        const BUDGET: usize = 32 * 1024;
        let good = okta_event("good", 0);
        let okta = "filebeat.okta.default";
        let list = format!("{{\"uuid\":\"u\",\"a\":[{}0]}}", "0,".repeat(1 << 19));
        for (name, source, record, reason) in [
            (
                "a message over the record's budget",
                okta,
                serde_json::to_vec(&serde_json::json!({ "message": list })).unwrap(),
                "bytes of memory",
            ),
            (
                "not JSON",
                okta,
                b"{not json}".to_vec(),
                "payload is not JSON",
            ),
            (
                "two documents",
                okta,
                [good.as_slice(), &good].join(&b'\n'),
                "payload holds more than one JSON object",
            ),
            (
                "an envelope that won't unwrap",
                // Okta's never fails: a source that takes syslog has to.
                "filebeat.cisco_ios.default",
                br#"{"_source":"syslog","message":"m","hostname":"h","data_stream":"x"}"#.to_vec(),
                "did not unwrap",
            ),
            (
                "a Mac's record cut short, with its tag",
                "filebeat.macos_audit.default",
                br#"{"_source":"syslog","message":"{\"time\":\"t\",\"host\":\"h\",\"key\":\"syslog\",\"event\":\"su","hostname":"h","_tags":{"hyperi":{"dataset":"macos.audit"}}}"#.to_vec(),
                "did not unwrap",
            ),
            (
                "a transform that fails",
                okta,
                br#"{"message":"not json","event":"x"}"#.to_vec(),
                "did not transform",
            ),
            (
                "over sink.max_message_bytes",
                okta,
                okta_event("over", BUDGET),
                "sink.max_message_bytes",
            ),
            (
                "over the transport's ceiling",
                okta,
                okta_event("big", CEILING),
                "ceiling",
            ),
        ] {
            let mut config = config();
            config.source.name = source.into();
            config.sink.max_message_bytes = BUDGET;
            let (consumer, metrics) = (memory_source(Vec::new()).await, test_metrics());
            let stage = stage(&config, &consumer, &metrics);
            let block = [&good, &record, &good]
                .map(|payload| outbound_record(payload.clone(), &stage.topic));
            stage.begin(&block);

            let mut block = stage.state.lock().block.take().unwrap();
            stage.fill(&Flaky::new(0, CEILING), &mut block);
            assert_eq!(block.out.len(), 2, "{name}: the events beside it");
            let [(letter, why)] = block.failed.as_slice() else {
                panic!("{name}: {} dead letters", block.failed.len());
            };
            assert_eq!(letter.payload, record, "{name}");
            assert!(why.contains(reason), "{name}: {why}");
        }
    }

    /// A dfe-receiver syslog record, as it arrives on the source topic.
    fn syslog_record(body: &str) -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({
            "_source": "syslog",
            "message": body,
            "hostname": "fw01",
            "structured_data": [],
        }))
        .unwrap()
    }

    fn agentless_config(unmatched: crate::config::Unmatched) -> Config {
        let mut config = config();
        config.source.mode = crate::config::Mode::Agentless;
        config.source.name.clear();
        config.source.detect.unmatched = unmatched;
        config
    }

    /// Agentless through the real loop: each record leaves carrying its own
    /// source's catalogue label.
    #[tokio::test(start_paused = true)]
    async fn agentless_stamps_each_record_with_its_sources_label() {
        let config = agentless_config(crate::config::Unmatched::Passthrough);
        let engine = with_dead_letters(BatchEngine::new(engine_config(&config)));
        let consumer = memory_source(vec![
            syslog_record("%ASA-6-302013: Built inbound TCP connection 1 for outside:10.0.0.1/80 (10.0.0.1/80) to inside:10.0.0.2/1234 (10.0.0.2/1234)"),
            syslog_record("%SYS-5-CONFIG_I: Configured from console by admin on vty0"),
        ])
        .await;
        let sink = Flaky::new(0, usize::MAX);
        let shutdown = CancellationToken::new();
        let metrics = test_metrics();

        let run = run_loop(
            &config, &engine, &consumer, &sink, &shutdown, &metrics, None,
        );
        tokio::pin!(run);
        tokio::select! {
            result = &mut run => panic!("the loop stopped: {result:?}"),
            () = sink.wait_for(2) => {}
        }
        shutdown.cancel();
        run.await.expect("the loop stops cleanly on shutdown");

        let mut labels: Vec<String> = sink
            .delivered()
            .iter()
            .map(|p| {
                let doc: serde_json::Value = serde_json::from_slice(p).unwrap();
                doc["_source"].as_str().unwrap().to_owned()
            })
            .collect();
        labels.sort();
        let expect = |s| crate::detect::label(s).unwrap().to_owned();
        let mut want = vec![
            expect("filebeat.cisco_asa.default"),
            expect("filebeat.cisco_ios.default"),
        ];
        want.sort();
        assert_eq!(labels, want);
    }

    /// `stop` holds back the unmatched record alone: the loop runs on and the
    /// record after it is delivered.
    #[tokio::test(start_paused = true)]
    async fn agentless_stop_holds_back_the_unmatched_record_alone() {
        let config = agentless_config(crate::config::Unmatched::Stop);
        let engine = with_dead_letters(BatchEngine::new(engine_config(&config)));
        let consumer = memory_source(vec![
            syslog_record("nothing here names a device"),
            syslog_record("%SYS-5-CONFIG_I: Configured from console by admin on vty0"),
        ])
        .await;
        let sink = Flaky::new(0, usize::MAX);
        let shutdown = CancellationToken::new();
        let metrics = test_metrics();

        let run = run_loop(
            &config, &engine, &consumer, &sink, &shutdown, &metrics, None,
        );
        tokio::pin!(run);
        tokio::select! {
            result = &mut run => panic!("the loop stopped: {result:?}"),
            () = sink.wait_for(1) => {}
        }
        shutdown.cancel();
        run.await.expect("the loop stops cleanly on shutdown");
        assert_eq!(sink.delivered().len(), 1);
    }
}
