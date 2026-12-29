# Configuration

Where the values come from, which env spelling reaches a `--config` file, how the transport is selected, and how scalo's sections are set in the same file. The field-by-field reference is generated: `config-schema.yaml` beside this page lists every key with its description, and `config.example.yaml` at the repo root is the deployment contract's configuration, with illustrative source and sink values, pinned against drift by a test. `dfe-transform-elastic emit-config` reprints it.

## The configuration is read once, at startup

`scalo::config::load_typed` reads the configuration once and the service hands it to the batch loop by reference, so every value needs a restart to change. The broker connections, the resolved transform, the GeoIP databases and the metrics labels are fixed at startup.

The two ways in read different files. With no `--config` the scalo cascade applies: `defaults`, `settings` and `settings.<env>` files, `.yaml` or `.yml`, searched in `./`, `./config/` and `/config/`, then the `DFE_TRANSFORM_ELASTIC_*` environment. `~/.config/dfe-transform-elastic/` is searched when `APP_NAME=dfe-transform-elastic` is set. With `--config`, which is what the container passes, the named file is the cascade's only settings layer, so the scalo sections written in it apply and the environment still overrides it. With no `--config`, a file named in `DFE_TRANSFORM_ELASTIC_CONFIG` is read the same way. A `.env` in the working directory is read on the first path only. Kafka credentials come from `KAFKA_*` either way.

Two env forms override the file on both paths. scalo's double-underscore form is a cascade key, the field's path such as `DFE_TRANSFORM_ELASTIC_SOURCE__GROUP_ID`. The flat, single-underscore form is applied after the cascade, so it wins:

    DFE_TRANSFORM_ELASTIC_SOURCE_TOPICS=a,b
    DFE_TRANSFORM_ELASTIC_SOURCE_BATCH_SIZE=5000
    DFE_TRANSFORM_ELASTIC_SINK_TOPIC=out

The flat form covers every `source.*` and `sink.*` field but `source.conf` and the two TLS sections. `geoip` is scalo's type, so it takes no flat form. Those take the double-underscore form or the file.

## `transport` selects the bus or a direct push, per side

Each side has a `transport` of `bus` (the default) or `direct`. The file and the flat env form take `kafka` for `bus` and `grpc` for `direct` as well, and a config always writes `bus` and `direct` back. The file rejects any other name, and an unrecognised env value keeps the configured transport. The chart publishes push port 6000 when `source.transport` is `direct` or `grpc`.

On `direct` the service binds a scalo Push listener on `source.listen` (default `0.0.0.0:6000`) and pushes to `sink.endpoint` (default `http://dfe-loader:6000`). The listener answers a push once its events are delivered, so a rejected push is the sender's to retry.

    DFE_TRANSFORM_ELASTIC_SOURCE_TRANSPORT=direct
    DFE_TRANSFORM_ELASTIC_SOURCE_LISTEN=0.0.0.0:6000
    DFE_TRANSFORM_ELASTIC_SINK_ENDPOINT=http://dfe-loader:6000

Every `source` and `sink` key may be left out. `source.name`, `source.topics`, `source.group_id`, `source.brokers` and `sink.topic` then default to empty. An agent-mode instance with no source name idles, as does a bus instance with no topics. Once the configuration names work, startup rejects a bus source with no brokers or group. On `direct` the brokers and group may stay empty, and empty topics do not idle, because the listener is the work. In a DFE deployment the slim and mesh profiles run both sides on `direct`, and single and scale run on `bus`.

`sink.topic` is required on both transports once the configuration names work. On `direct` it is the routing key every push has, and dfe-loader routes a record with no `_source` on that key, so a push without one lands under the loader's `default_topic`.

`source.listen_tls` serves the listener over TLS. It is scalo's server `tls` section, with `profile`, `cert_file`, `key_file`, `ca_files` and `client_auth`. `sink.endpoint_tls` is scalo's client `tls` section for an `https://` `sink.endpoint`, with `profile`, `trust`, `ca_paths`, `server_name`, `client_cert_path` and `client_key_path`. Both are in scalo-rs `docs/api/tls.md`, and both are set from the file, with no flat env form. A section beside an `http://` endpoint stops startup.

    source:
      transport: direct
      listen_tls:
        profile: cnsa2
        cert_file: /etc/tls/tls.crt
        key_file: /etc/tls/tls.key
    sink:
      transport: direct
      endpoint: https://dfe-loader:6000
      endpoint_tls:
        profile: cnsa2
        trust: bundle
        ca_paths: /etc/tls/ca.crt

Without them the listener speaks plaintext gRPC with no authentication, and an `http://` endpoint is unencrypted. Both then belong behind the mesh route dfe-infra provisions, never on an interface reachable from outside the cluster.

In production (`APP_ENV`, `ENVIRONMENT` or `ENV`, else the file's `app_env`, set to `production` or `prod`) a listener off loopback with no `source.listen_tls` stops startup unless `source.allow_insecure_transport` is `true` (default `false`, flat env `DFE_TRANSFORM_ELASTIC_SOURCE_ALLOW_INSECURE_TRANSPORT`). On the bus, a `plaintext` or `sasl_plaintext` Kafka protocol stops startup unless `kafka.allow_insecure_transport` is `true` (default `false`, flat env `DFE_TRANSFORM_ELASTIC_KAFKA_ALLOW_INSECURE_TRANSPORT`). Set either only for in-cluster traffic a mesh already encrypts. SASL PLAIN needs TLS in every environment.

## `kafka.tls` sets the Kafka clients' TLS from the file

The broker list, the wire protocol and the SASL credentials come from the environment. `kafka.tls` is scalo's client `tls` section (`profile`, `trust`, `ca_paths`, `client_cert_path`, `client_key_path`). When set it replaces the TLS settings the environment gave, whole, so name every setting the client needs. A key under `kafka` other than `tls` and `allow_insecure_transport` stops the load.

    kafka:
      tls:
        trust: bundle
        ca_paths: /etc/tls/ca.crt

## Agentless mode serves one syslog stream of many device types

`source.mode: agentless` reads the source off each event instead of from `source.name`, so one pod can consume a dfe-receiver syslog topic with firewalls, switches and proxies on it together. Each event is matched against a table of markers (literals, key sets and CEF `Device Vendor` and `Device Product` pairs), the winner's transform runs, and the output is stamped `_source` with that source's dfe-schemas catalogue label, which dfe-loader routes on. The markers are each source's `catalogue.detect` block in dfe-schemas, compiled into `src/detect/markers.rs` from the release `scripts/dfe-schemas.toml` pins. `source.name` must stay empty, and `source.envelope` must be `auto` or `receiver`.

- `source.mode`: `agent` (default) or `agentless`.
- `source.detect.unmatched`: what an event no marker claims gets. `passthrough` (default) unwraps it to the Beats layout, runs no transform and leaves `_source` off, so the loader lands it under `sink.topic`'s default table. `fallback` runs `source.detect.fallback`'s transform and stamps its label. `stop` sends that record to the DLQ, and the service carries on.
- `source.detect.fallback`: a registered source, required when `unmatched` is `fallback` and rejected otherwise.
- `source.detect.candidates`: the sources the detector may pick. Empty means all of them, and an unknown name fails startup. Narrowing it hands shared lines to the source left in: ASA-format lines go to ASA, and to the IOS catch-all once ASA is out. Citrix CEF goes to the ADC source unless it is excluded, and then to WAF.

    DFE_TRANSFORM_ELASTIC_SOURCE_MODE=agentless
    DFE_TRANSFORM_ELASTIC_SOURCE_DETECT_UNMATCHED=fallback
    DFE_TRANSFORM_ELASTIC_SOURCE_DETECT_FALLBACK=filebeat.cisco_ios.default
    DFE_TRANSFORM_ELASTIC_SOURCE_DETECT_CANDIDATES=filebeat.cisco_asa.default,filebeat.cisco_ftd.default

Fetcher events hold the provider's payload, so they count as unmatched. A hyperi-agent record goes to one of these, whatever `candidates` holds: the source of its Windows channel, or `filebeat.windows_forwarded.default` where the channel has none, auditd, `filebeat.linux_endpoint.default` for Sysmon, and `filebeat.macos_audit.default` or `filebeat.macos_log.default` for a macOS record. One that no source reads passes through under `passthrough` and `fallback` alike. Three counters report the split: `events_detected_total{source}`, `events_unmatched_total` and `events_fallback_total`.

Run it on the receiver's `_raw` capture where you can. The receiver splits each line into syslog fields, and a marker that straddled the split (`Pleasant Password Server:`, an `amp:` tag) is gone from the parsed fields.

`scripts/replay_syslog.py` feeds an agentless stack from the committed fixtures under `tests/fixtures/unencumbered/`, standard library only. `--sources` takes catalogue labels from the table the detector stamps, and `--list` shows the ones with fixtures. A syslog header is added to a fixture line that lacks one, and the `%` the ASA fixtures dropped is put back. A fixture line's `date=` and `time=` fields are set to the send time in UTC. UDP sends one datagram per line and TCP is newline framed. There is no `http://` form, because dfe-receiver's `/ingest` takes JSON and not syslog.

    scripts/replay_syslog.py --list
    scripts/replay_syslog.py --target udp://dfe-receiver:514 --sources cisco-asa,fortinet,panw --rate 50 --loop --duration 120

## `source.conf` sets the settings an integration's pipeline reads

Elastic Agent sets an integration's settings on every event as `_conf`, and the pipelines read them there. cisco_nexus maps a zone abbreviation through `_conf.tz_map`, and most sources read `_conf.tz_offset`. Nothing sets `_conf` here unless `source.conf` does, so a nexus line stamped `IST`, which names more than one zone, has none to resolve to. With the map below `event.timezone` is `Asia/Kolkata`.

    source:
      name: filebeat.cisco_nexus.default
      conf:
        tz_map:
          - {tz_short: IST, tz_long: Asia/Kolkata}

- fortinet reads the same rows, and takes its own names for the keys too: `tz_match_value` and `tz_replace_value`.
- The map is set as `_conf` on each event after the envelope unwraps and before the transform runs. The service removes `_conf` after the transform.
- It is empty by default, and an empty map costs nothing per event. A non-empty one is cloned onto each event.
- A `_conf` an event already carries keeps the keys `source.conf` doesn't name. Where both name a key, `source.conf` wins.
- Startup rejects a top-level key the selected transform never reads, and names the keys it does read. `src/conf_keys.rs` holds the table, which `scripts/gen_conf_keys.py` reads off the generated transforms, and `tests/scripts_suite.rs` runs it with `--check`. With a transform that reads no `_conf` it rejects every key.
- In agentless mode every detected source gets the map and ignores the keys it doesn't read. Startup rejects a key that none of the candidates and the fallback read.
- A key named `secret`, `password`, `token`, `api_key` or `client_secret` is rejected when it holds a plain value or sits below the top level, in any case. The map is written into the deployment's config in plain text, and there is no machine-readable list of which keys the integrations mark secret.
- A top-level key of those names holds a secret reference instead: `file:PATH` (a mounted Secret) or `env:NAME`. scalo reads it once at start, so a rotated secret takes a restart, and a trailing newline is dropped. A reference that doesn't resolve, or resolves to nothing, stops the start. The value reaches `_conf` and nowhere else: `Debug` leaves it out, and a rejected value is never quoted. `vault:` and `aws:` references are rejected, because this build compiles only scalo's `secrets` feature.
- cisco_meraki's events source reads `secret` and drops an alert whose `sharedSecret` differs. The secret's own field isn't stored, and `event.original` and `message` hold `XXXXXXXX` in its place. A raw copy that may still hold the secret is dropped. An alert that repeats the secret in another field keeps it there. Set the shared secret like this:

      source:
        name: filebeat.cisco_meraki_events.default
        conf:
          secret: file:/run/secrets/meraki/shared
- The map may serialise to 16 KiB at most and nest 16 levels. The file or the double-underscore env form (`DFE_TRANSFORM_ELASTIC_SOURCE__CONF__TZ_OFFSET`) sets it, with no flat env variable.

## `source.acknowledgements` holds the source until delivery

`source.acknowledgements.enabled` (default `true`) holds the source's acknowledgement, the Kafka offset commit on the bus or the answer to a push on direct, until every event built from a record is delivered or dead-lettered. A sink outage is then waited out, and a crash redelivers rather than loses. `false` acknowledges at receipt, before the transform runs, and a crash loses what was in flight. The flat env form is `DFE_TRANSFORM_ELASTIC_SOURCE_ACKNOWLEDGEMENTS_ENABLED`.

On a direct source a push is held at most 18 s, so every send it waits on gives up at 15 s: a direct sink's gRPC deadline, and a bus sink's `message.timeout.ms` (librdkafka's default is 300 s).

## `sink.max_message_bytes` caps one outbound record

The default is the DFE record cap, 8,000,000 bytes: a DFE deployment caps dfe-receiver's request body at it, and every broker DFE deploys takes a record that size (Confluent Basic's 8,388,608 limit leaves room for the framing). The producer this service builds allows 16 MiB, so a deployment with larger brokers can raise the budget up to that. An event that serialises larger is counted on `events_oversize_total`, and its record goes to the DLQ with its size and the budget as the reason. The DLQ cuts a record longer than `dlq.max_payload_bytes`, keeping its head and its length in `original_bytes`.

Against a broker or topic with a lower `message.max.bytes` (a stock Kafka broker takes about 1 MB), set `sink.max_message_bytes` below that limit. Left at the default, the broker rejects the events between the two: each is dead-lettered by the sink transport, counted on `send_filtered_dlq_total`, and the partition moves on. Validation rejects a value under 4096 or over 16,777,216.

    DFE_TRANSFORM_ELASTIC_SINK_MAX_MESSAGE_BYTES=900000

## A record that fails goes to the DLQ as it came

Every failed record goes to the DLQ `dlq` configures: one that isn't JSON, won't unwrap, transform or serialise, or is too large for the sink. The dead letter holds the record it came in, with the error as the reason. Kafka gets its first 512 KiB and a dead-letter file the whole of it, unless `dlq.max_payload_bytes` sets one size for both. A record the sink rejects after the send goes as it was sent.

With a transport on `bus` the DLQ is the `dfe_transform_dlq` topic on the sink's brokers, or the source's where only the source is on the bus. A write the topic rejects, or doesn't acknowledge in time, goes to NDJSON files under `/var/spool/scalo/dlq`, on the `dlq` volume the chart mounts at 1Gi. With both transports `direct` there is no Kafka client and the files are the only place, so startup rejects `mode: kafka_only`.

The source is acknowledged once the DLQ holds its dead letters, so a full or broken DLQ holds the block rather than losing it. `dlq` is scalo's `DlqConfig`, so `mode`, `file.rotation` and `file.max_age_days` are set there. With `dlq.enabled: false` they are dropped and counted on `pipeline_dead_letters_dropped_total`.

`dlq.kafka.common_topic` names another topic, and `dlq.kafka.routing: per_table` writes every dead letter to `sink.topic` plus `dlq.kafka.topic_suffix` instead. A field a `dlq:` block leaves out keeps the default here. The flat env form of a `dlq` field is `DFE_TRANSFORM_ELASTIC_DLQ_` and the rest of its path, dots as underscores, such as `DFE_TRANSFORM_ELASTIC_DLQ_FILE_PATH`. `file.compress_rotated`, `file.file_mode` and `file.dir_mode` have none. `DFE_TRANSFORM_ELASTIC_DLQ_TOPIC` also sets the routing to `common` and outranks `_DLQ_KAFKA_COMMON_TOPIC`.

Input that is not JSON is counted on `parse_errors_total`. An event that won't unwrap, transform or serialise is counted on `events_errored_total`. Each `Backpressured` answer from the sink counts on `send_backpressure_total`.

## scalo's sections are set in the same file

The `--config` file is a layer of scalo's cascade, so `scaling`, `self_regulation`, `logger` and the other sections scalo reads for itself apply when written in it. The double-underscore env form overrides them, for example `DFE_TRANSFORM_ELASTIC_SCALING__MEMORY_GATE_THRESHOLD`. The effective scaling values are logged once at startup, with whether they came from the cascade or the default.

scalo logs every key in the file that no `Config` field takes: a nested key at WARN, because a misspelt one does nothing, and a top-level key at INFO, because a scalo section may read it. `batch_processing` does nothing here: the service sizes scalo's batch engine from `source.batch_size` and `source.max_batch_bytes` instead, though scalo still fails to start on a `batch_processing` section that doesn't parse. `geoip` is a `Config` field, because the service declares that section and hands it to scalo.

KEDA replica scaling is set by the chart's `keda.*` values and the `scaling_pressure` gauge, not this file. The contract's ScaledObject scales on CPU alone (80%, 1 to 10 replicas). In a DFE deployment, dfe-infra's values set the CPU target to 70% in every profile, and the single, scale and mesh profiles add the scaling-pressure trigger (target 70, read through dfe-keda-shim). The engine's docs list [the KEDA triggers for every app](https://github.com/hyperi-io/dfe-engine/blob/main/docs/deployment/keda-scaling.md).

## The metrics listener is scalo's, not a `Config` field

`/livez`, `/readyz`, `/metrics`, `/metrics/manifest` and `/scaling/pressure` are served from scalo's `--metrics-addr` (env `METRICS_ADDR`). Unset, the file's `metrics.address` applies, then `0.0.0.0:9090`. `/scaling/pressure` is the figure KEDA reads. `dfe-transform-elastic metrics-manifest` prints every metric without starting the service. On `direct` the push listener is a second port, 6000 by default. The deployment contract declares it as conditional on a direct source, so the generated Dockerfile exposes 9090 alone and the chart publishes 6000.

## scalo sends telemetry over OTLP and checks for a newer release

Metrics and traces are pushed over OTLP to `OTEL_EXPORTER_OTLP_ENDPOINT`, `http://localhost:4317` when unset. `metrics.otel.enabled: false` and `otel_tracing.enabled: false` stop them.

At start the service asks `https://releases.hyperi.io/api/v1/check` for a newer version, and sends the product name, the version, the OS, the architecture and an instance id. `version_check.send_instance_id: false` leaves the id out, and `version_check.enabled: false` turns the check off.
