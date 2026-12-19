// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! CLI surface and the scalo service lifecycle binding.

use clap::{Parser, Subcommand};
use scalo::ScalingComponent;
use scalo::cli::{CliError, CommonArgs, ServiceApp, StandardCommand, VersionInfo};
use scalo::deployment::{generate_compose_fragment, generate_dockerfile};

use crate::config::Config;

/// Kafka-to-Kafka transform service for Beats and Elastic Agent data.
#[derive(Parser, Debug)]
#[command(name = "dfe-transform-elastic", version, about)]
pub struct App {
    #[command(flatten)]
    common: CommonArgs,

    #[command(subcommand)]
    command: Option<AppCommand>,
}

#[derive(Subcommand, Clone, Debug)]
enum AppCommand {
    /// Standard scalo commands: run, version, config-check, generate-artefacts.
    #[command(flatten)]
    Standard(StandardCommand),

    /// List the source names this build can transform.
    #[command(name = "sources")]
    Sources,

    /// Print the deployment contract's Dockerfile to stdout.
    #[command(name = "emit-dockerfile")]
    EmitDockerfile,

    /// Print the deployment contract's docker-compose fragment to stdout.
    #[command(name = "emit-compose")]
    EmitCompose,

    /// Print the shipped default configuration as YAML.
    #[command(name = "emit-config")]
    EmitConfig,
}

impl App {
    /// Handle subcommands that bypass the service lifecycle.
    ///
    /// `None` means the command belongs to the scalo lifecycle; otherwise the
    /// exit code this process should take, so the failure path stays a return
    /// rather than a `process::exit` that skips every destructor.
    pub fn handle_local_command(&self) -> Option<i32> {
        match self.command.as_ref()? {
            AppCommand::Sources => {
                for name in crate::registry::sources() {
                    println!("{name}");
                }
                Some(0)
            }
            AppCommand::EmitDockerfile => Some(
                match generate_dockerfile(&crate::deployment::contract(), None) {
                    Ok(dockerfile) => {
                        println!("{dockerfile}");
                        0
                    }
                    Err(e) => {
                        eprintln!("fatal: the deployment contract is invalid: {e}");
                        1
                    }
                },
            ),
            AppCommand::EmitCompose => Some(
                match generate_compose_fragment(&crate::deployment::contract()) {
                    Ok(compose) => {
                        println!("{compose}");
                        0
                    }
                    Err(e) => {
                        eprintln!("fatal: the deployment contract is invalid: {e}");
                        1
                    }
                },
            ),
            AppCommand::EmitConfig => {
                print!("{}", crate::deployment::default_config_yaml());
                Some(0)
            }
            AppCommand::Standard(_) => None,
        }
    }
}

impl ServiceApp for App {
    type Config = Config;

    #[allow(clippy::unnecessary_literal_bound)]
    fn name(&self) -> &str {
        "dfe-transform-elastic"
    }

    #[allow(clippy::unnecessary_literal_bound)]
    fn env_prefix(&self) -> &str {
        "DFE_TRANSFORM_ELASTIC"
    }

    fn version_info(&self) -> VersionInfo {
        VersionInfo::new("dfe-transform-elastic", env!("CARGO_PKG_VERSION"))
    }

    fn common_args(&self) -> &CommonArgs {
        &self.common
    }

    fn command(&self) -> Option<&StandardCommand> {
        match &self.command {
            Some(AppCommand::Standard(cmd)) => Some(cmd),
            _ => None,
        }
    }

    fn load_config(&self, path: Option<&str>) -> Result<Config, CliError> {
        let config: Config = scalo::config::load_typed(path, self.env_prefix())
            .map_err(|e| CliError::Config(format!("failed to load: {e}")))?;
        config
            .validate()
            .map_err(|e| CliError::Config(format!("validation failed: {e}")))?;
        Ok(config)
    }

    /// Does this configuration give the transform work?
    ///
    /// Evaluated after the runtime is up, so an instance deployed before
    /// anything names a source serves its probes and parks on the config file
    /// instead of crash-looping with no probe surface.
    fn work_state(&self, config: &Config) -> scalo::lifecycle::WorkState {
        config.work_state()
    }

    fn version_check_defaults(&self) -> scalo::version_check::VersionCheckConfig {
        // The runtime overlays the version_check cascade keys on this, so a
        // deployment's explicit enabled: false always wins.
        scalo::version_check::VersionCheckConfig {
            api_url: "https://releases.hyperi.io/api/v1/check".into(),
            tls: scalo::tls::ClientTlsConfig {
                exception: Some(
                    scalo::tls::TlsException::new(
                        "releases",
                        "the releases endpoint serves a public CA chain on ECDSA P-256",
                    )
                    .signatures(["public_pki"]),
                ),
                ..Default::default()
            },
            ..Default::default()
        }
    }

    #[cfg(any(feature = "kafka", feature = "grpc"))]
    async fn run_service(
        &self,
        config: Config,
        runtime: scalo::cli::ServiceRuntime,
    ) -> Result<(), CliError> {
        Box::pin(crate::service::run(config, runtime))
            .await
            .map_err(|e| CliError::Service(e.to_string()))
    }

    #[cfg(not(any(feature = "kafka", feature = "grpc")))]
    #[allow(
        clippy::unused_async_trait_impl,
        reason = "the trait method is async, and a build with no transport has nothing to await"
    )]
    async fn run_service(
        &self,
        _config: Config,
        _runtime: scalo::cli::ServiceRuntime,
    ) -> Result<(), CliError> {
        Err(CliError::Service(
            "built without the `kafka` and `grpc` features; there is no transport to run".into(),
        ))
    }

    fn register_metrics(&self, manager: &scalo::metrics::MetricsManager) {
        // Registration is the side effect; the handles are discarded because
        // this path never runs the service.
        let _ = crate::metrics::TransformMetrics::register(
            manager,
            env!("CARGO_PKG_VERSION"),
            crate::metrics::TransformMetrics::commit(),
        );
    }

    /// The weighted signals `/scaling/pressure` composes for KEDA.
    ///
    /// `set_component` is a no-op for an unregistered name, so every component
    /// the service feeds must be declared here -- and the converse costs just
    /// as much: a declared component nothing feeds holds at zero while still
    /// taking its weight, so declaring `kafka_lag` on a direct deployment would
    /// cap that pod's pressure at 30 however saturated it is. Direct has no
    /// consumer group to lag behind, so there it scales on batch saturation and
    /// the memory gate alone.
    fn scaling_components(&self, config: &Config) -> Vec<ScalingComponent> {
        if config.source.transport.is_direct() {
            return vec![ScalingComponent::new("batch_saturation", 1.0, 1.0)];
        }
        vec![
            ScalingComponent::new("kafka_lag", 0.70, 200_000.0),
            ScalingComponent::new("batch_saturation", 0.30, 1.0),
        ]
    }

    fn deployment_contract(&self) -> Option<scalo::deployment::DeploymentContract> {
        Some(crate::deployment::contract())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> App {
        let mut command_line = vec!["dfe-transform-elastic"];
        command_line.extend_from_slice(args);
        App::parse_from(command_line)
    }

    #[test]
    fn standard_subcommands_reach_the_lifecycle() {
        assert!(parse(&["run"]).command().is_some());
        assert!(parse(&["version"]).command().is_some());
        assert!(parse(&["config-check"]).command().is_some());
    }

    #[test]
    fn sources_bypasses_the_lifecycle() {
        let app = parse(&["sources"]);
        assert!(app.command().is_none());
        assert_eq!(app.handle_local_command(), Some(0));
    }

    #[test]
    fn run_is_not_a_local_command() {
        assert!(parse(&["run"]).handle_local_command().is_none());
    }

    #[test]
    fn env_prefix_matches_the_service_name() {
        let app = parse(&["run"]);
        assert_eq!(app.env_prefix(), "DFE_TRANSFORM_ELASTIC");
        assert_eq!(app.name(), "dfe-transform-elastic");
    }

    #[test]
    fn the_version_check_reaches_the_releases_endpoint_through_its_exception() {
        let defaults = parse(&["run"]).version_check_defaults();
        assert_eq!(defaults.api_url, "https://releases.hyperi.io/api/v1/check");
        let exception = defaults
            .tls
            .exception
            .expect("the releases endpoint's public CA chain needs an exception on cnsa2");
        assert_eq!(
            exception.names(scalo::tls::ExceptionAxis::Signatures),
            ["public_pki"]
        );
    }
}
