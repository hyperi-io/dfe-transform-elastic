// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! What a loaded [`Config`] gets on top of its file: the flat env spellings.
//!
//! The file or the cascade, nested env and the global cascade's setup are
//! `scalo::config::load_typed`'s, which `ServiceApp::load_config` calls with
//! [`ENV_PREFIX`]. It then applies the [`ApplyFlatEnv`] impls below.

use scalo::config::flat_env::{
    ApplyFlatEnv, Normalize, flat_env_bool, flat_env_list, flat_env_parsed, flat_env_string,
};

use super::{Config, DetectConfig, SinkConfig, SourceConfig};

/// Environment prefix for the config cascade.
pub const ENV_PREFIX: &str = "DFE_TRANSFORM_ELASTIC";

/// No setting implies another, so scalo's default `normalize` stands.
impl Normalize for Config {}

/// Flat, single-underscore env overrides -- `DFE_TRANSFORM_ELASTIC_SOURCE_TOPICS`.
///
/// It beats the file and the cascade's double-underscore form
/// (`DFE_TRANSFORM_ELASTIC_SOURCE__TOPICS`), which reaches [`Config`] too.
///
/// `geoip` takes none: it is scalo's type and this is scalo's trait, so the
/// orphan rule puts it out of reach. It stays settable from the file and the
/// cascade.
impl ApplyFlatEnv for Config {
    fn apply_flat_env(&mut self, prefix: &str) {
        self.source.apply_flat_env(&format!("{prefix}_SOURCE"));
        self.sink.apply_flat_env(&format!("{prefix}_SINK"));
        // scalo's own names, then the short topic name every DFE app takes.
        self.dlq.apply_flat_env(&format!("{prefix}_DLQ"));
        #[cfg(feature = "kafka")]
        if let Some(topic) = flat_env_string(prefix, "DLQ_TOPIC") {
            self.dlq.kafka.routing = scalo::dlq::DlqRouting::Common;
            self.dlq.kafka.common_topic = Some(topic);
        }
        #[cfg(feature = "kafka")]
        if let Some(allow) = flat_env_bool(prefix, "KAFKA_ALLOW_INSECURE_TRANSPORT") {
            self.kafka.allow_insecure_transport = allow;
        }
    }
}

/// Parse an enum setting by its config-file name in any case, keeping `current` on
/// anything unrecognised so a typo cannot silently change what the service does.
fn parse_setting<T: serde::de::DeserializeOwned>(raw: &str, what: &str, current: T) -> T {
    let name = raw.trim().to_ascii_lowercase();
    scalo::yaml::from_str(&name, what, scalo::yaml::Profile::Config).unwrap_or_else(|e| {
        tracing::warn!(value = %raw, error = %e, "ignoring an unknown {what}, keeping the configured one");
        current
    })
}

impl ApplyFlatEnv for DetectConfig {
    fn apply_flat_env(&mut self, prefix: &str) {
        if let Some(raw) = flat_env_string(prefix, "UNMATCHED") {
            self.unmatched = parse_setting(&raw, "unmatched action", self.unmatched);
        }
        if let Some(fallback) = flat_env_string(prefix, "FALLBACK") {
            self.fallback = fallback;
        }
        if let Some(candidates) = flat_env_list(prefix, "CANDIDATES") {
            self.candidates = candidates;
        }
    }
}

impl ApplyFlatEnv for SourceConfig {
    fn apply_flat_env(&mut self, prefix: &str) {
        if let Some(name) = flat_env_string(prefix, "NAME") {
            self.name = name;
        }
        if let Some(raw) = flat_env_string(prefix, "MODE") {
            self.mode = parse_setting(&raw, "source mode", self.mode);
        }
        self.detect.apply_flat_env(&format!("{prefix}_DETECT"));
        if let Some(raw) = flat_env_string(prefix, "TRANSPORT") {
            self.transport = parse_setting(&raw, "transport", self.transport);
        }
        if let Some(listen) = flat_env_string(prefix, "LISTEN") {
            self.listen = listen;
        }
        #[cfg(feature = "grpc")]
        if let Some(allow) = flat_env_bool(prefix, "ALLOW_INSECURE_TRANSPORT") {
            self.allow_insecure_transport = allow;
        }
        if let Some(raw) = flat_env_string(prefix, "ENVELOPE") {
            self.envelope = parse_setting(&raw, "envelope", self.envelope);
        }
        if let Some(topics) = flat_env_list(prefix, "TOPICS") {
            self.topics = topics;
        }
        if let Some(size) = flat_env_parsed(prefix, "BATCH_SIZE") {
            self.batch_size = size;
        }
        if let Some(bytes) = flat_env_parsed(prefix, "MAX_BATCH_BYTES") {
            self.max_batch_bytes = bytes;
        }
        if let Some(group) = flat_env_string(prefix, "GROUP_ID") {
            self.group_id = group;
        }
        if let Some(brokers) = flat_env_list(prefix, "BROKERS") {
            self.brokers = brokers;
        }
        if let Some(enabled) = flat_env_bool(prefix, "ACKNOWLEDGEMENTS_ENABLED") {
            self.acknowledgements = scalo::transport::AcknowledgementsConfig::new(enabled);
        }
    }
}

impl ApplyFlatEnv for SinkConfig {
    fn apply_flat_env(&mut self, prefix: &str) {
        if let Some(topic) = flat_env_string(prefix, "TOPIC") {
            self.topic = topic;
        }
        if let Some(raw) = flat_env_string(prefix, "TRANSPORT") {
            self.transport = parse_setting(&raw, "transport", self.transport);
        }
        if let Some(endpoint) = flat_env_string(prefix, "ENDPOINT") {
            self.endpoint = endpoint;
        }
        if let Some(brokers) = flat_env_list(prefix, "BROKERS") {
            self.brokers = Some(brokers);
        }
        if let Some(bytes) = flat_env_parsed(prefix, "MAX_MESSAGE_BYTES") {
            self.max_message_bytes = bytes;
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// A minimal config file body, to which a test appends the section under
    /// examination.
    const FILE_BASE: &str = "source:\n  name: filebeat.okta.default\n  topics: [in]\n  \
                             group_id: g\n  brokers: [b:9092]\nsink:\n  topic: out\n";

    /// Load the file at `path` the way `--config` does.
    fn load_path(path: &str) -> Result<Config, String> {
        scalo::config::load_typed::<Config>(Some(path), ENV_PREFIX).map_err(|e| e.to_string())
    }

    /// Write `body` to a file and load it the way `--config` does.
    fn load_file(body: &str) -> Result<Config, String> {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("config.yaml");
        std::fs::write(&path, body).expect("write config");
        load_path(path.to_str().expect("utf-8 path"))
    }

    /// The keys a file carries that no [`Config`] field takes.
    fn unread_in(body: &str) -> Vec<String> {
        scalo::yaml::from_str_reporting::<Config>(body, "config.yaml", scalo::yaml::Profile::Config)
            .expect("the body parses")
            .unknown_keys
    }

    /// The shared DLQ topic holds unless a key names another.
    #[cfg(feature = "kafka")]
    #[test]
    fn the_dlq_keeps_the_shared_topic_unless_told_otherwise() {
        let topic_of = |body: &str| {
            let dlq = temp_env::with_var_unset("DFE_TRANSFORM_ELASTIC_DLQ_TOPIC", || {
                load_file(&format!("{FILE_BASE}{body}"))
                    .expect("the file loads")
                    .dlq
            });
            (dlq.kafka.common_topic, dlq.kafka.routing)
        };
        let shared = (
            Some("dfe_transform_dlq".to_string()),
            scalo::dlq::DlqRouting::Common,
        );
        for body in ["", "dlq:\n", "dlq:\n  file:\n    path: /tmp/dead\n"] {
            assert_eq!(topic_of(body), shared, "{body:?}");
        }
        assert_eq!(
            topic_of("dlq:\n  kafka:\n    common_topic: mine\n"),
            (Some("mine".to_string()), scalo::dlq::DlqRouting::Common)
        );
        assert_eq!(
            unread_in(&format!("{FILE_BASE}dlq:\n  kafka:\n    comon_topic: x\n")),
            ["dlq.kafka.comon_topic"]
        );
    }

    #[cfg(feature = "kafka")]
    #[test]
    fn the_dlq_env_names_reach_the_config() {
        let config = temp_env::with_vars(
            [
                ("DFE_TRANSFORM_ELASTIC_DLQ_TOPIC", Some("mine")),
                ("DFE_TRANSFORM_ELASTIC_DLQ_MODE", Some("kafka_only")),
            ],
            || load_file(FILE_BASE).expect("the file loads"),
        );
        assert_eq!(config.dlq.kafka.common_topic.as_deref(), Some("mine"));
        assert_eq!(config.dlq.mode, scalo::dlq::DlqMode::KafkaOnly);
    }

    #[test]
    fn the_dead_letter_payload_limit_is_unset_unless_a_block_sets_it() {
        for (body, want) in [
            ("", None),
            ("dlq:\n  enabled: true\n", None),
            ("dlq:\n  max_payload_bytes: null\n", Some(usize::MAX)),
            ("dlq:\n  max_payload_bytes: 100\n", Some(100)),
        ] {
            let config = load_file(&format!("{FILE_BASE}{body}")).expect("the file loads");
            assert_eq!(config.dlq.max_payload_bytes, want, "{body:?}");
        }
    }

    /// The overlay reads a key only where the defaults serialise one.
    #[cfg(feature = "kafka")]
    #[test]
    fn every_dlq_field_has_a_slot_in_the_defaults() {
        let schema =
            serde_json::to_value(schemars::schema_for!(scalo::dlq::DlqConfig)).expect("a schema");
        let defaults = crate::config::dlq_slots().expect("the defaults");
        for (section, held) in [
            (&schema, &defaults),
            (&schema["$defs"]["FileDlqConfig"], &defaults["file"]),
            (&schema["$defs"]["KafkaDlqConfig"], &defaults["kafka"]),
        ] {
            for field in section["properties"]
                .as_object()
                .expect("properties")
                .keys()
            {
                assert!(held.get(field).is_some(), "no slot for {field}");
            }
        }
    }

    /// A nested env var reaches its field beside a `--config` file, over what
    /// the file sets and where the file sets nothing.
    ///
    /// This crate forbids the unsafe `set_var`, so the variables are set on a
    /// child run of this same test.
    #[test]
    fn nested_env_reaches_a_field_under_a_config_file() {
        const PROBE: &str = "TRANSFORM_ELASTIC_NESTED_ENV_PROBE";
        if let Ok(path) = std::env::var(PROBE) {
            let loaded = load_path(&path).expect("the file loads");
            assert_eq!(loaded.source.group_id, "from-env");
            assert_eq!(loaded.sink.endpoint, "http://env:6000");
            assert_eq!(loaded.source.name, "filebeat.okta.default");
            return;
        }

        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("config.yaml");
        std::fs::write(&path, FILE_BASE).expect("write config");
        let test = concat!(
            module_path!(),
            "::nested_env_reaches_a_field_under_a_config_file"
        );
        let name = test.split_once("::").map_or(test, |(_, name)| name);
        let out = std::process::Command::new(std::env::current_exe().expect("test binary path"))
            .args([name, "--exact", "--nocapture"])
            .env(PROBE, &path)
            .env("DFE_TRANSFORM_ELASTIC_SOURCE__GROUP_ID", "from-env")
            .env("DFE_TRANSFORM_ELASTIC_SINK__ENDPOINT", "http://env:6000")
            .output()
            .expect("the test binary runs");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success() && stdout.contains("1 passed"),
            "{stdout}{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    /// Both plaintext opt-ins reach a `--config` deployment from their flat env
    /// names, set on a child run as above.
    #[cfg(all(feature = "grpc", feature = "kafka"))]
    #[test]
    fn the_plaintext_opt_ins_reach_the_config_from_the_env() {
        const PROBE: &str = "TRANSFORM_ELASTIC_OPT_IN_ENV_PROBE";
        if let Ok(path) = std::env::var(PROBE) {
            let loaded = load_path(&path).expect("the file loads");
            assert!(loaded.source.allow_insecure_transport);
            assert!(loaded.kafka.allow_insecure_transport);
            return;
        }

        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("config.yaml");
        std::fs::write(&path, FILE_BASE).expect("write config");
        let unset = load_path(path.to_str().expect("utf-8 path")).expect("the file loads");
        assert!(!unset.source.allow_insecure_transport);
        assert!(!unset.kafka.allow_insecure_transport);

        let test = concat!(
            module_path!(),
            "::the_plaintext_opt_ins_reach_the_config_from_the_env"
        );
        let name = test.split_once("::").map_or(test, |(_, name)| name);
        let out = std::process::Command::new(std::env::current_exe().expect("test binary path"))
            .args([name, "--exact", "--nocapture"])
            .env(PROBE, &path)
            .env(
                "DFE_TRANSFORM_ELASTIC_SOURCE_ALLOW_INSECURE_TRANSPORT",
                "true",
            )
            .env(
                "DFE_TRANSFORM_ELASTIC_KAFKA_ALLOW_INSECURE_TRANSPORT",
                "true",
            )
            .output()
            .expect("the test binary runs");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success() && stdout.contains("1 passed"),
            "{stdout}{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    /// An env value takes the config file's names and aliases in any case, and a
    /// name it does not know changes nothing.
    #[test]
    fn an_enum_setting_reads_any_case_and_keeps_the_current_on_a_typo() {
        use crate::config::Transport::{Bus, Direct};
        for (raw, current, wanted) in [
            ("bus", Direct, Bus),
            ("Kafka", Direct, Bus),
            ("direct", Bus, Direct),
            (" GRPC ", Bus, Direct),
            ("tcp", Direct, Direct),
            ("bus: x", Direct, Direct),
        ] {
            assert_eq!(parse_setting(raw, "transport", current), wanted, "{raw:?}");
        }
    }

    /// A scalo section in a `--config` file loads and leaves what the file
    /// configures alone.
    #[test]
    fn a_config_file_carrying_scaling_still_loads() {
        let loaded = load_file(&format!(
            "{FILE_BASE}scaling:\n  enabled: true\n  memory_gate_threshold: 0.9\n"
        ))
        .expect("a scalo section in the file loads");

        assert_eq!(loaded.source.name, "filebeat.okta.default");
        assert_eq!(loaded.sink.topic, "out");
    }

    /// `geoip` is a [`Config`] field, so a file sets it and the service hands it
    /// to scalo itself. An empty section is all defaults, and a misspelt key in it
    /// is reported.
    #[test]
    fn geoip_still_loads_from_a_config_file() {
        let geoip = |section: &str| {
            load_file(&format!("{FILE_BASE}geoip:{section}\n"))
                .expect("geoip is declared on Config, so a file may set it")
                .geoip
        };
        assert!(!geoip("\n  enabled: false").enabled);
        assert_eq!(geoip(""), crate::config::default_geoip());

        let misspelt = "geoip:\n  auto_download:\n    data_dri: /x\n";
        assert_eq!(
            unread_in(&format!("{FILE_BASE}{misspelt}")),
            ["geoip.auto_download.data_dri"]
        );
    }

    /// dfe-engine renders a side's transport by its mechanism, so a config file
    /// naming `grpc` or `kafka` must load through `--config` as the side it
    /// names, not stop the process.
    #[test]
    fn a_config_file_may_name_the_transport_grpc_or_kafka() {
        let direct = load_file(
            "source:\n  name: filebeat.okta.default\n  transport: grpc\n  \
             listen: 0.0.0.0:6000\nsink:\n  topic: okta_load\n  transport: grpc\n  \
             endpoint: http://dfe-loader:6000\n",
        )
        .expect("an engine-rendered grpc config loads");
        assert_eq!(direct.source.transport, crate::config::Transport::Direct);
        assert_eq!(direct.sink.transport, crate::config::Transport::Direct);
        direct
            .validate()
            .expect("and validates as the direct transport");

        let bus = load_file(&FILE_BASE.replace("topics: [in]", "transport: kafka\n  topics: [in]"))
            .expect("an engine-rendered kafka config loads");
        assert_eq!(bus.source.transport, crate::config::Transport::Bus);

        // The file still refuses a name it does not know.
        assert!(
            load_file(&FILE_BASE.replace("topics: [in]", "transport: tcp\n  topics: [in]"))
                .is_err()
        );

        // An alias is a value, not a key, so it is never reported as unread.
        let aliased = FILE_BASE.replace("topics: [in]", "transport: grpc\n  topics: [in]");
        assert!(unread_in(&aliased).is_empty(), "{:?}", unread_in(&aliased));

        // Written back, a transport always takes its own name.
        assert_eq!(
            serde_json::to_value(direct.source.transport).unwrap(),
            "direct"
        );
        assert_eq!(serde_json::to_value(bus.source.transport).unwrap(), "bus");
    }

    /// Every key the service DOES read stays out of scalo's unread-key log, or
    /// the warning trains an operator to ignore it.
    #[test]
    fn a_config_the_service_reads_has_no_unread_keys() {
        assert_eq!(unread_in(FILE_BASE), [] as [String; 0]);
        assert_eq!(
            unread_in(&crate::deployment::default_config_yaml()),
            [] as [String; 0]
        );
    }

    /// `sink.brokers` is an `Option` that defaults to `None`, and a broker list a
    /// file sets is read, so it is not reported as unread.
    #[test]
    fn an_optional_field_a_file_sets_is_not_called_unread() {
        let unread = unread_in(&format!("{FILE_BASE}  brokers: [b:9092]\n"));
        assert!(unread.is_empty(), "got {unread:?}");
    }

    /// The refusal must not fire on the configuration the service actually
    /// ships, or every deployment fails to start.
    #[test]
    fn the_shipped_example_is_not_refused() {
        let loaded =
            load_file(&crate::deployment::default_config_yaml()).expect("the example loads");
        assert_eq!(loaded.source.batch_size, 20_000);
    }
}
