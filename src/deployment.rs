// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! The deployment contract: one description of the container, from which
//! scalo generates the Dockerfile and compose fragment, and the release
//! assembles the thin chart and its KEDA scaler.
//!
//! The image is just this Rust binary. There is no sidecar and no interpreter
//! -- the transforms are compiled in, which is the whole design.

use crate::config::{Config, GEOIP_DATA_DIR, SinkConfig, SourceConfig, Transport, default_geoip};
use scalo::deployment::{
    Capability, DeploymentContract, FieldSpec, HealthContract, ImageProfile, KafkaLagTrigger,
    KedaConfig, KedaContract, NativeDepsContract, PortContract, ResourceList, ResourcesContract,
    SecretEnvContract, SecretGroupContract, WritablePath, base_image_from_cascade,
};

/// The `source.transport` values that bind the Push listener: the name
/// `Transport::Direct` serialises to, and the alias dfe-engine renders.
const PUSH_TRANSPORTS: [&str; 2] = ["direct", "grpc"];

/// Build the deployment contract for dfe-transform-elastic.
#[must_use]
pub fn contract() -> DeploymentContract {
    // One cascade-resolved base image drives both the runtime FROM and the
    // native-deps codename.
    let base_image = base_image_from_cascade();
    DeploymentContract {
        app_name: "dfe-transform-elastic".into(),
        binary_name: "dfe-transform-elastic".into(),
        description: "Beats and Elastic Agent JSON in, DFE-normalised events out".into(),
        metrics_port: 9090,
        health: HealthContract {
            startup_budget_seconds: 120,
            ..HealthContract::default()
        },
        env_prefix: "DFE_TRANSFORM_ELASTIC".into(),
        metric_prefix: "transform_elastic".into(),
        config_mount_path: "/etc/dfe-transform-elastic/config.yaml".into(),
        image_registry: "ghcr.io/hyperi-io".into(),
        base_image: base_image.clone(),
        // Published only on the direct transport, under either of its names: the one arm that binds a Push listener.
        extra_ports: vec![
            PortContract::tcp("push", 6000)
                .when_one_of("config.source.transport", PUSH_TRANSPORTS)
                .bound_from("source.listen")
                .app_protocol("kubernetes.io/h2c"),
        ],
        hot_paths: vec![],
        entrypoint_args: vec![
            "--config".into(),
            "/etc/dfe-transform-elastic/config.yaml".into(),
        ],
        secrets: secrets(),
        // Rendered from a [`Config`] value, so a field added to the type cannot
        // go missing from what ships -- see `shipped_config`. A `None` renders
        // as no key at all, which `strip_nulls` explains.
        //
        // There is no `health`, `metrics` or `scaling` section because `Config`
        // declares none: a key this service never reads is a knob that silently
        // does nothing. scalo's `--metrics-addr` (env `METRICS_ADDR`) owns the
        // listener, and it resolves `scaling` from its config cascade, of which
        // the file this contract ships is a layer. Scaling runs on
        // `ScalingPressureConfig::default()` with the components registered by
        // `ServiceApp::scaling_components`. Move a gate threshold with a
        // `scaling` block in the file or `DFE_TRANSFORM_ELASTIC_SCALING__*`.
        default_config: serde_json::to_value(shipped_config()).ok().map(strip_nulls),
        depends_on: vec!["kafka".into()],
        native_deps: {
            let mut deps =
                NativeDepsContract::for_scalo_features(&["transport-kafka"], &base_image);
            // The wait-for-engine init container probes /readyz with curl from this image.
            deps.apt_packages.push("curl".into());
            deps
        },
        image_profile: ImageProfile::Production,
        // No raw-lag trigger: DFE scales on the pressure composite in dfe-infra's charts.
        keda: Some(
            KedaContract::from_config(&KedaConfig {
                min_replicas: 1,
                max_replicas: 10,
                polling_interval: 15,
                cooldown_period: 300,
                cpu_enabled: true,
                cpu_threshold: 80,
                ..Default::default()
            })
            .with_kafka_trigger(KafkaLagTrigger::disabled()),
        ),
        // scalo writes no vendor, licence or copyright of its own, so the labels and the generated Dockerfile header carry exactly these.
        oci_labels: scalo::deployment::OciLabels {
            title: "dfe-transform-elastic".into(),
            description: "Beats and Elastic Agent JSON in, DFE-normalised events out".into(),
            vendor: "HYPERI PTY LIMITED".into(),
            label_namespace: "io.hyperi".into(),
            licenses: "BUSL-1.1".into(),
            copyright: "(c) 2026 HYPERI PTY LIMITED".into(),
        },
        config_schema: Some(scalo::deployment::config_schema_json::<crate::config::Config>()),
        capabilities: capabilities(),
        // The GeoIP downloader and the file DLQ write here, so the root
        // filesystem stays read-only. A full DLQ volume holds its block at the
        // source rather than dropping it.
        writable_paths: vec![
            WritablePath::new("geoip", GEOIP_DATA_DIR).size_limit("512Mi"),
            WritablePath::new(
                "dlq",
                scalo::dlq::FileDlqConfig::default().path.to_string_lossy(),
            )
            .size_limit("2Gi"),
        ],
        termination_grace_seconds: 45,
        resources: ResourcesContract {
            requests: ResourceList {
                cpu: "100m".into(),
                memory: "128Mi".into(),
            },
            limits: ResourceList {
                cpu: "500m".into(),
                memory: "512Mi".into(),
            },
        },
        ..DeploymentContract::default()
    }
}

/// The Secrets the chart mounts as env vars.
///
/// `KafkaConfig::from_env` reads these bare `KAFKA_*` names when the
/// `DFE_TRANSFORM_ELASTIC_`-prefixed ones are unset.
fn secrets() -> Vec<SecretGroupContract> {
    let env = |env_var: &str, key_name: &str, secret_key: &str| SecretEnvContract {
        env_var: env_var.into(),
        key_name: key_name.into(),
        secret_key: secret_key.into(),
    };
    vec![SecretGroupContract::new(
        "kafka",
        vec![
            env("KAFKA_SASL_USERNAME", "username", "username"),
            env("KAFKA_SASL_PASSWORD", "password", "password"),
        ],
    )]
}

/// The configuration this image ships, as a [`Config`] value.
///
/// Four artefacts render from it -- the contract's `default_config`, the
/// committed `config.example.yaml`, the config schema and the `config:` block
/// the released chart renders -- so it is built as a VALUE rather than a JSON literal: a field added
/// to [`Config`] stops this file compiling until someone gives it a shipped
/// value. A literal carried only the keys somebody had typed, and the transport
/// fields shipped missing from the example while every test stayed green.
///
/// That is why there is no `..Default::default()` on this service's own types.
/// `geoip` is the exception and takes one, because it is scalo's type and scalo
/// owns its shape; a field added there arrives through serialisation instead.
///
/// The values are illustrative, not defaults. Every field of [`Config`] carries
/// a serde default, and taking all of them gives the IDLE configuration -- no
/// source name, no topics, no brokers -- so deriving the values as well as the
/// structure would ship an example that parses, validates, and gives the
/// transform nothing to do.
fn shipped_config() -> Config {
    Config {
        source: SourceConfig {
            name: "filebeat.okta.default".into(),
            // `agent` runs the one transform `name` selects. `agentless`
            // detects each event's source and leaves `name` empty.
            mode: crate::config::Mode::Agent,
            detect: crate::config::DetectConfig::default(),
            // `bus` consumes `topics`; `direct` accepts pushes on `listen`
            // (issue #19).
            transport: Transport::Bus,
            listen: "0.0.0.0:6000".into(),
            // The deployment sets the listener's TLS section and its profile.
            #[cfg(feature = "grpc")]
            listen_tls: None,
            // Production rejects a plaintext listener off loopback unless set.
            #[cfg(feature = "grpc")]
            allow_insecure_transport: false,
            // `auto` reads the family off each event, which is what the code
            // defaults to. Naming one instead pins it: `receiver` reads
            // dfe-receiver's output and `fetcher` dfe-fetcher's.
            envelope: crate::envelope::EnvelopeSetting::Auto,
            topics: vec!["raw_events".into()],
            // Batch-first default: amortises commit, allocation and SIMD setup.
            batch_size: 20_000,
            // The inbound mirror of `sink.max_message_bytes`: 20,000 records of
            // unbounded size is unbounded memory, so the fetch is capped in
            // bytes as well as in records.
            max_batch_bytes: crate::config::default_max_batch_bytes(),
            group_id: "dfe-transform-elastic".into(),
            brokers: vec!["kafka:9092".into()],
            // Held until every event built from a record is delivered: a Kafka
            // offset commits, or a push is answered, only then.
            acknowledgements: scalo::transport::AcknowledgementsConfig::new(true),
            // None by default. The key is left out of the rendered config
            // while empty.
            conf: serde_json::Map::new(),
        },
        sink: SinkConfig {
            topic: "normalised_events".into(),
            // `bus` produces to `topic`; `direct` pushes to `endpoint`.
            transport: Transport::Bus,
            endpoint: "http://dfe-loader:6000".into(),
            #[cfg(feature = "grpc")]
            endpoint_tls: None,
            brokers: Some(vec!["kafka:9092".into()]),
            // The DFE record cap. An event over it is a dead letter.
            max_message_bytes: crate::config::default_max_message_bytes(),
        },
        // scalo provisions the MMDB databases, re-downloading a file older than
        // `max_age_days` and keeping the stale copy when a provider is down.
        // `/var/lib/dfe/geoip` is dfe-loader's directory too, so one volume
        // serves both stages; scalo's own default is `/var/lib/geoip`.
        geoip: default_geoip(),
        // The shared DLQ topic, with files on the writable volume as the fallback.
        dlq: crate::config::default_dlq(),
        #[cfg(feature = "kafka")]
        kafka: crate::config::KafkaSection::default(),
    }
}

/// Drop every null-valued key from a rendered configuration.
///
/// A null configures nothing, and this value is written verbatim into the
/// `ConfigMap` the released chart writes -- where `geoip.auto_download.maxmind_license_key: null`
/// invites a credential into a `ConfigMap`. scalo's `GeoIpConfig` serialises all
/// five of its unset `Option`s, so dropping them is what keeps them out.
///
/// Completeness does not rest on this: [`shipped_config`] is a struct literal,
/// so a new field is a compile error whatever value it renders to. A null
/// ELEMENT of a list is positional and stays.
fn strip_nulls(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => serde_json::Value::Object(
            map.into_iter()
                .filter(|(_, v)| !v.is_null())
                .map(|(k, v)| (k, strip_nulls(v)))
                .collect(),
        ),
        serde_json::Value::Array(items) => {
            serde_json::Value::Array(items.into_iter().map(strip_nulls).collect())
        }
        other => other,
    }
}

/// The shipped default configuration as YAML, with a header saying where it
/// came from.
///
/// Rendered from the contract rather than hand-written, so the committed
/// `config.example.yaml` cannot drift from the contract's `default_config`.
#[must_use]
pub fn default_config_yaml() -> String {
    let header = "\
# dfe-transform-elastic example configuration.
#
# AUTOGENERATED -- do not edit by hand.
# Rendered from the deployment contract's `default_config`. The chart assembled
# at release mounts the `config` its deployment sets, not this file.
# Regenerate with: `dfe-transform-elastic emit-config > config.example.yaml`
#
# Every value here is the default. Override what you need; `source.name`,
# `source.topics`, `source.brokers` and `sink.topic` are the ones that
# always change.
#
# `source.envelope` selects which transport delivered the payload. `auto`, the
# default, reads it off each event, so a topic fed by two producers still
# unwraps both. Naming one pins it: `beats`, `receiver` (also spelled `syslog`)
# for dfe-receiver's output, or `fetcher` for dfe-fetcher's. The transform is
# the same for all of them, and every source takes all three.
#
# `source.max_batch_bytes` caps one inbound fetch, the way
# `sink.max_message_bytes` caps one outbound record. Raise the pod's memory
# limit with it: the parsed documents are several times the raw bytes.
#
# `source.conf` sets the settings an integration's pipeline reads from `_conf`,
# such as cisco_nexus's `tz_map`, which turns a zone abbreviation like `IST`
# into `Asia/Kolkata`. It is left out of this file while it is empty.
#
# `source.acknowledgements.enabled` holds the Kafka offset commit, or the answer
# to a push, until every event built from a record is delivered. A sink outage
# is waited out, not crashed on. `false` acknowledges at receipt instead, and a
# crash then loses what was in flight.
#
# `geoip` provisions the MMDB databases alongside ingest and refreshes them when the
# local copy passes `max_age_days`. Mount `data_dir` on a volume that survives
# a restart, or each new pod downloads again. To supply the files yourself, set
# `geoip.city_db_path` and `geoip.asn_db_path`; to run without enrichment, set
# `geoip.enabled: false`.
";

    let body = contract()
        .default_config
        .as_ref()
        .and_then(|value| scalo::yaml::to_string(value).ok())
        .unwrap_or_default();

    format!("{header}\n{body}")
}

/// Capability catalogue: the transform sources this build can run.
///
/// The child list is generated from [`crate::registry`], so it cannot drift
/// from what the binary actually accepts -- adding a transform to the registry
/// adds it here.
fn capabilities() -> Vec<Capability> {
    let sources = crate::registry::sources().map(|name| {
        Capability::service(name)
            .description("Compiled transform.")
            .maturity("beta")
    });

    vec![
        Capability::new("transform", "elastic")
            .description(
                "Elastic ingest-pipeline logic compiled to native Rust: field extraction, \
                 mutation and enrichment applied per event, selected by source name.",
            )
            .maturity("beta")
            .field(FieldSpec::string("source.name").description(
                "Which compiled transform to apply, e.g. filebeat.okta.default. Agent \
                         mode needs one, and agentless mode takes none.",
            ))
            .field(
                // The schema lists no `syslog`: it parses as an alias of `receiver`.
                FieldSpec::enumeration("source.envelope", ["auto", "beats", "receiver", "fetcher"])
                    .schema_path("source.envelope")
                    .default_value("auto")
                    .description(
                        "How the payload is wrapped on the way in. `auto` reads it off each \
                     event; `receiver` (spelled `syslog` before it grew the other \
                     transports) reads dfe-receiver's output and `fetcher` reads \
                     dfe-fetcher's. Every source takes all of them but the macOS ones, which read \
                     edge-integration-macos and hyperi-agent records under `auto`.",
                    ),
            )
            .children(sources),
        Capability::source("kafka")
            .description("Kafka consumer and producer via the scalo transport.")
            .maturity("stable")
            .field(
                FieldSpec::list("source.topics")
                    .required()
                    .description("Topics to consume."),
            )
            .field(FieldSpec::string("sink.topic").required().description(
                "Topic the normalised events are produced to, and on the direct \
                         transport the routing key every push carries.",
            ))
            .field(
                FieldSpec::int("source.max_batch_bytes")
                    .default_value(16_777_216)
                    .description(
                        "Ceiling on the bytes one fetch brings back, applied as \
                         librdkafka's fetch.max.bytes. The pod's memory limit has to \
                         cover this plus the parsed documents, which are several times \
                         larger.",
                    ),
            ),
        Capability::new("enrichment", "geoip")
            .description(
                "City and ASN lookups for the geoip processors the source pipelines \
                 carry. scalo downloads and refreshes the MMDB files; the lookup runs \
                 in-process behind a bounded cache. A database that cannot be obtained \
                 leaves the geo fields empty and never stops the service.",
            )
            .maturity("beta")
            .field(
                FieldSpec::bool("geoip.enabled")
                    .default_value(true)
                    .description("Provision databases at all."),
            )
            .field(
                FieldSpec::enumeration(
                    "geoip.provider",
                    [
                        "db_ip_lite",
                        "max_mind_geo_lite2",
                        "ip_locate",
                        "ip_info_lite",
                        "sapics",
                        "custom",
                    ],
                )
                .schema_path("geoip.provider")
                .default_value("db_ip_lite")
                .description(
                    "Where the databases come from. Only db_ip_lite and max_mind_geo_lite2 \
                     publish both city and ASN.",
                ),
            )
            .field(FieldSpec::string("geoip.city_db_path").description(
                "Mounted city MMDB. Setting either path bypasses the provider and \
                     downloads nothing.",
            ))
            .field(
                FieldSpec::string("geoip.asn_db_path")
                    .description("Mounted ASN MMDB. See geoip.city_db_path."),
            )
            .field(
                FieldSpec::string("geoip.auto_download.data_dir")
                    .default_value(GEOIP_DATA_DIR)
                    .description("Directory the downloaded databases are written to."),
            )
            .field(
                FieldSpec::int("geoip.auto_download.max_age_days")
                    .default_value(30)
                    .description("Age past which a local database is re-downloaded."),
            )
            .field(
                FieldSpec::secret("geoip.auto_download.maxmind_license_key").description(
                    "Required by the max_mind_geo_lite2 provider, with the account id.",
                ),
            ),
    ]
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn contract_identity() {
        let c = contract();
        assert_eq!(c.app_name, "dfe-transform-elastic");
        assert_eq!(c.binary_name, "dfe-transform-elastic");
        assert_eq!(c.env_prefix, "DFE_TRANSFORM_ELASTIC");
        assert_eq!(c.metric_prefix, "transform_elastic");
    }

    /// The env prefix in the contract is what the chart stamps into the pod,
    /// and `config::ENV_PREFIX` is what the binary reads. A drift between them
    /// leaves every env-var override silently ignored.
    #[test]
    fn contract_env_prefix_matches_the_config_cascade() {
        assert_eq!(contract().env_prefix, crate::config::ENV_PREFIX);
    }

    /// `--config` must point at the same path the chart mounts, or the pod
    /// starts and dies on "config file not found".
    #[test]
    fn entrypoint_config_arg_matches_the_mount_path() {
        let c = contract();
        assert_eq!(
            c.config_mount_path,
            "/etc/dfe-transform-elastic/config.yaml"
        );
        let idx = c
            .entrypoint_args
            .iter()
            .position(|a| a == "--config")
            .expect("entrypoint_args must carry --config");
        assert_eq!(
            c.entrypoint_args.get(idx + 1).map(String::as_str),
            Some(c.config_mount_path.as_str())
        );
    }

    /// The shipped default config must survive this service's own validation.
    /// A default that cannot start is worse than no default.
    #[test]
    fn default_config_is_a_config_this_service_accepts() {
        let value = contract().default_config.expect("default_config present");
        let config: crate::config::Config =
            serde_json::from_value(value).expect("default_config must deser as Config");
        config.validate().expect("default_config must validate");
        assert_eq!(config.source.batch_size, 20_000);
    }

    /// The trade a derived default has to solve. An empty document deserialises
    /// and validates, because an unconfigured instance is valid and idles -- so
    /// an example derived from the serde defaults alone would ship a config that
    /// starts, stays ready and transforms nothing, and every other guard here
    /// would still be green.
    #[test]
    fn the_shipped_config_gives_the_transform_work() {
        let config = shipped_config();
        assert!(
            !config.work_state().is_idle(),
            "the shipped example must name work: {:?}",
            config.work_state().reason()
        );
        config.validate().expect("the shipped config validates");
    }

    /// The released chart renders `default_config` verbatim into its `ConfigMap`, and
    /// scalo's `GeoIpConfig` serialises five unset `Option`s -- three of them
    /// credentials. The raw serialisation carries them; what ships must not.
    #[test]
    fn the_unset_geoip_credentials_do_not_reach_the_configmap() {
        let raw = serde_json::to_value(shipped_config()).expect("the config serialises");
        assert!(
            raw.pointer("/geoip/auto_download/maxmind_license_key")
                .is_some_and(serde_json::Value::is_null),
            "scalo no longer serialises the unset credential, so nothing here is being tested"
        );

        let shipped = contract().default_config.expect("default_config present");
        for absent in [
            "/geoip/auto_download/maxmind_license_key",
            "/geoip/auto_download/maxmind_account_id",
            "/geoip/auto_download/ipinfo_token",
            "/geoip/city_db_path",
            "/geoip/asn_db_path",
        ] {
            assert!(
                shipped.pointer(absent).is_none(),
                "{absent} reaches the ConfigMap as a null"
            );
        }
    }

    /// Nothing this repo ships can set the scaling gate, so scalo's defaults
    /// ARE the deployed values and a change to them moves our gate silently.
    /// Pin them here, where a scalo upgrade has to acknowledge the move.
    #[test]
    fn scaling_runs_on_scalo_defaults() {
        let pressure = scalo::scaling::ScalingPressureConfig::default();
        assert!(pressure.enabled);
        assert!((pressure.memory_gate_threshold - 0.8).abs() < f64::EPSILON);
    }

    /// Everything is served from the one metrics listener, so the contract
    /// must not declare a second port with nothing behind it.
    #[test]
    fn health_is_served_from_the_metrics_port_alone() {
        let c = contract();
        assert_eq!(c.health.liveness_path, "/livez");
        assert_eq!(c.health.readiness_path, "/readyz");
        assert_eq!(c.health.metrics_path, "/metrics");
        assert_eq!(c.metrics_port, 9090);
        // The property this defends is that no probe moved off 9090, not that
        // the contract declares nothing else: `push` is the direct transport's
        // listener and serves no health path.
        assert_eq!(c.extra_ports.len(), 1);
        assert_eq!(c.extra_ports[0].name, "push");
        assert_eq!(c.extra_ports[0].port, 6000);
    }

    /// The shipped config must not carry keys this service never reads: a
    /// knob that silently does nothing is worse than no knob.
    #[test]
    fn default_config_has_no_keys_the_service_ignores() {
        let cfg = contract().default_config.expect("default_config present");
        let object = cfg.as_object().expect("default_config is an object");

        for dead in ["health", "retry", "enrichment", "transforms"] {
            assert!(
                !object.contains_key(dead),
                "`{dead}` is in the shipped config but nothing reads it"
            );
        }
    }

    /// The shipped config must also be one `load_typed` accepts through the
    /// `--config` path, which is stricter than deserialising it.
    #[test]
    fn the_shipped_config_survives_the_config_file_path() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("config.yaml");
        std::fs::write(&path, default_config_yaml()).expect("write config");
        scalo::config::load_typed::<crate::config::Config>(
            Some(path.to_str().expect("utf-8 path")),
            crate::config::ENV_PREFIX,
        )
        .expect("the shipped config must load through --config");
    }

    /// The catalogue's enumeration is what an operator reads before writing a
    /// value, so a variant missing from it reads as unsupported. `syslog` is in
    /// the list as well because it is a serde alias the old configs still use.
    #[test]
    fn the_envelope_enumeration_names_every_setting() {
        use crate::envelope::EnvelopeSetting;

        let listed = contract()
            .capabilities
            .iter()
            .find(|cap| cap.name == "elastic")
            .and_then(|cap| {
                cap.fields
                    .iter()
                    .find(|field| field.name == "source.envelope")
                    .map(|field| field.enum_values.clone())
            })
            .expect("source.envelope is enumerated");

        for setting in [
            EnvelopeSetting::Auto,
            EnvelopeSetting::Beats,
            EnvelopeSetting::Receiver,
            EnvelopeSetting::Fetcher,
        ] {
            let name = serde_json::to_value(setting).expect("a setting serialises");
            let name = name.as_str().expect("a setting is a string");
            assert!(listed.iter().any(|v| v == name), "{name} is not offered");
        }
    }

    /// Every enumerated value has to be one the config actually accepts, or the
    /// catalogue offers a value that fails at startup.
    #[test]
    fn every_enumerated_envelope_parses() {
        for name in ["auto", "beats", "receiver", "fetcher"] {
            let parsed: crate::envelope::EnvelopeSetting =
                serde_json::from_value(serde_json::json!(name)).expect("an offered value parses");
            let _ = parsed.pinned();
        }
        // The old spelling is no longer offered and still parses.
        let old: crate::envelope::EnvelopeSetting =
            serde_json::from_value(serde_json::json!("syslog")).expect("syslog parses");
        assert_eq!(old, crate::envelope::EnvelopeSetting::Receiver);
    }

    /// KEDA stays on with CPU as its only trigger: raw consumer lag rises when a
    /// downstream stage breaks, and scaling out then does nothing.
    #[test]
    fn keda_has_no_kafka_lag_trigger() {
        let c = contract();
        let keda = c.keda.as_ref().expect("keda present");
        assert!(keda.enabled);
        assert!(keda.cpu_enabled);
        assert!(!keda.kafka_trigger.enabled, "a raw-lag trigger is declared");
        assert!(keda.min_replicas >= 1, "CPU alone cannot scale from zero");
        assert_eq!(keda.max_replicas, 10);
        let unresolved = c.unresolved_values_paths();
        assert!(unresolved.is_empty(), "{unresolved:?}");
    }

    /// `generate-artefacts` refuses a contract that fails these checks, and
    /// writes nothing.
    #[test]
    fn the_contract_passes_the_generator_checks() {
        contract()
            .validate()
            .expect("contract must pass DeploymentContract::validate");
    }

    #[test]
    fn every_listener_has_a_port() {
        scalo::deployment::assert_listeners_declared(&contract());
    }

    /// The push port follows `source.transport`: off on the shipped bus default,
    /// on for every name the config reads as direct and for no other, and the
    /// address it serves agrees with its number.
    #[test]
    fn the_push_port_exists_on_the_direct_transport_only() {
        let mut c = contract();
        let push = c
            .extra_ports
            .iter()
            .find(|p| p.name == "push")
            .expect("push port")
            .clone();
        assert_eq!(push.port, 6000);
        let gate = push.when.as_ref().expect("push port must be gated");

        let mut config = c.default_config.clone().expect("default config");
        assert_eq!(gate.holds_in(&config), Some(false));

        for name in ["direct", "grpc", "bus", "kafka"] {
            let transport: Transport =
                serde_json::from_value(serde_json::Value::from(name)).expect("a transport name");
            config["source"]["transport"] = serde_json::Value::from(name);
            assert_eq!(
                gate.holds_in(&config),
                Some(transport.is_direct()),
                "transport {name}"
            );
        }
        config["source"]["transport"] = serde_json::Value::from("tcp");
        assert_eq!(gate.holds_in(&config), Some(false));

        config["source"]["transport"] =
            serde_json::to_value(Transport::Direct).expect("a transport serialises");
        c.default_config = Some(config);
        let undeclared = c.undeclared_listeners();
        assert!(undeclared.is_empty(), "{undeclared:?}");
    }

    /// The capability catalogue is generated from the registry, so it must
    /// list every source the binary accepts -- no more, no less.
    #[test]
    fn capabilities_list_every_registered_source() {
        let c = contract();
        let transform = c
            .capabilities
            .iter()
            .find(|cap| cap.name == "elastic")
            .expect("elastic transform capability");

        let listed: Vec<&str> = transform
            .children
            .iter()
            .map(|child| child.name.as_str())
            .collect();
        let registered: Vec<&str> = crate::registry::sources().collect();

        assert_eq!(listed, registered);
    }

    #[test]
    fn contract_carries_the_reflectable_config() {
        let c = contract();
        assert!(c.config_schema.is_some());
        assert_eq!(c.schema_version, scalo::deployment::CONTRACT_SCHEMA_VERSION);
        assert_ne!(c.capabilities, [] as [scalo::Capability; 0]);
    }

    /// The committed `config-schema.*` and `capability-catalog.*` under
    /// `docs/` must match a fresh regen. Refresh with
    /// `dfe-transform-elastic config-schema --dir docs`.
    #[test]
    fn committed_config_artefacts_do_not_drift() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs");
        scalo::deployment::assert_no_config_artifact_drift(&contract(), dir);
    }

    /// The committed `config.example.yaml` must match a fresh emit. Refresh
    /// with `dfe-transform-elastic emit-config > config.example.yaml`.
    #[test]
    fn committed_config_example_does_not_drift() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("config.example.yaml");
        let committed = std::fs::read_to_string(&path).expect("config.example.yaml is committed");
        assert_eq!(committed.trim_end(), default_config_yaml().trim_end());
    }

    /// The example must be a config this service accepts, not just valid YAML.
    #[test]
    fn the_config_example_validates() {
        let yaml = default_config_yaml();
        let config: crate::config::Config =
            scalo::yaml::from_str(&yaml, "config.yaml", scalo::yaml::Profile::Config)
                .expect("example parses as Config");
        config.validate().expect("example validates");
    }

    /// The committed `deployment-contract.json` must match a fresh generation.
    /// Refresh with `dfe-transform-elastic generate-artefacts --output-dir docs`.
    ///
    /// scalo's `check_config_artifact_drift` does NOT cover this file -- it
    /// renders `config-schema.*` and `capability-catalog.*` only -- so without
    /// this test a narrow regeneration leaves the contract stale in silence.
    /// It is the full contract a deployment tool can read without running the
    /// binary, and it had drifted across two merges before this test existed.
    #[test]
    fn committed_deployment_contract_does_not_drift() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/deployment-contract.json");
        let committed =
            std::fs::read_to_string(&path).expect("deployment-contract.json is committed");
        // The same serde call `generate-artefacts` makes, on scalo's own
        // public type, so its JSON shape is followed rather than restated.
        let fresh = serde_json::to_string_pretty(&contract()).expect("contract serialises");
        assert_eq!(committed.trim_end(), fresh.trim_end());
    }

    /// The committed `Dockerfile` must match a fresh emit. Refresh with
    /// `dfe-transform-elastic emit-dockerfile > Dockerfile`.
    #[test]
    fn committed_dockerfile_does_not_drift() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Dockerfile");
        let committed = std::fs::read_to_string(&path).expect("Dockerfile is committed");
        let fresh = scalo::deployment::generate_dockerfile(&contract(), None)
            .expect("the contract is valid");
        assert_eq!(committed.trim_end(), fresh.trim_end());
    }

    /// The geoip downloader and the file DLQ write under a read-only root
    /// filesystem, so each directory needs an ungated writable path. Without
    /// one, an address is looked up in no database, and the DLQ starts
    /// with no backend and holds every block that has a dead letter.
    #[test]
    fn every_directory_the_config_writes_has_a_writable_path() {
        let c = contract();
        assert!(c.security.read_only_root_filesystem);
        for pointer in ["/geoip/auto_download/data_dir", "/dlq/file/path"] {
            let dir = c
                .default_config
                .as_ref()
                .and_then(|config| config.pointer(pointer))
                .and_then(serde_json::Value::as_str)
                .unwrap_or_else(|| panic!("the contract names no {pointer}"));
            assert!(
                c.writable_paths
                    .iter()
                    .any(|writable| writable.when.is_none()
                        && std::path::Path::new(dir).starts_with(&writable.path)),
                "no writable path covers {pointer} = {dir}: {:?}",
                c.writable_paths
            );
        }
    }

    /// A rotation holds more than the dead-letter files' total for a moment, so
    /// the volume's limit is above that total.
    #[test]
    fn the_dlq_volume_is_larger_than_its_files() {
        use scalo::deployment::test_support::memory_quantity_bytes;

        let c = contract();
        let total = crate::config::Config::default()
            .dlq
            .file
            .to_writer_config()
            .write
            .max_total_bytes
            .expect("the files have a total limit");
        let volume = c
            .writable_paths
            .iter()
            .find(|w| w.name == "dlq")
            .expect("a dlq volume");
        let limit = memory_quantity_bytes(&volume.size_limit).expect("the volume has a limit");
        assert!(limit > total, "{limit} against {total}");
    }

    /// The chart mounts a Secret under every declared name, so a name the
    /// transport never reads leaves the credential silently unused.
    ///
    /// `std::env::set_var` is unsafe in edition 2024 and this crate forbids
    /// unsafe, so each name is set on a child run of this same test, which
    /// passes only when `KafkaConfig::from_env` read the sentinel for the
    /// service prefix.
    #[cfg(feature = "kafka")]
    #[test]
    fn every_declared_secret_env_var_reaches_the_config() {
        const PROBE: &str = "TRANSFORM_ELASTIC_SECRET_PROBE";
        if let Ok(sentinel) = std::env::var(PROBE) {
            let kafka = scalo::transport::kafka::KafkaConfig::from_env(crate::config::ENV_PREFIX);
            let read = kafka.sasl_username.as_deref() == Some(sentinel.as_str())
                || kafka
                    .sasl_password
                    .as_ref()
                    .is_some_and(|password| password.expose() == sentinel);
            assert!(read, "the Kafka transport did not read the sentinel");
            return;
        }

        let contract = contract();
        assert!(
            !contract.secrets.is_empty(),
            "the contract declares no secrets"
        );
        let path = concat!(
            module_path!(),
            "::every_declared_secret_env_var_reaches_the_config"
        );
        let name = path.split_once("::").map_or(path, |(_, name)| name);
        let exe = std::env::current_exe().expect("test binary path");
        for group in &contract.secrets {
            for env in &group.env_vars {
                let sentinel = format!("sentinel-{}", env.key_name);
                let out = std::process::Command::new(&exe)
                    .args([name, "--exact", "--nocapture"])
                    .env(PROBE, &sentinel)
                    .env(&env.env_var, &sentinel)
                    .output()
                    .expect("the test binary runs");
                let ran = String::from_utf8_lossy(&out.stdout).contains("1 passed");
                // The message carries the env var and group names only, never a value.
                assert!(
                    out.status.success() && ran,
                    "{} ({}) was set and the Kafka transport did not read it",
                    env.env_var,
                    group.group_name
                );
            }
        }
    }

    #[test]
    fn kafka_credentials_come_from_a_secret_not_the_config() {
        let c = contract();
        assert_eq!(c.secrets.len(), 1);
        assert_eq!(c.secrets[0].group_name, "kafka");
        assert_eq!(c.secrets[0].env_vars.len(), 2);
    }
}
