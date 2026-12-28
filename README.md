# dfe-transform-elastic

Turns logs and metrics from over 1,000 sources into enriched ECS events, whatever ships them. Elastic's ingest pipelines, compiled to Rust.

[![Build Status](https://github.com/hyperi-io/dfe-transform-elastic/actions/workflows/ci.yml/badge.svg)](https://github.com/hyperi-io/dfe-transform-elastic/actions)
[![License](https://img.shields.io/badge/license-BUSL--1.1-blue)](LICENSE)

Part of [DFE](https://dfe.docs.hyperi.io), HyperI's data pipeline. A firewall's syslog, a CloudTrail record or a Windows event comes in, and an event with [Elastic Common Schema](https://www.elastic.co/docs/reference/ecs) (ECS) fields goes out, named the way Elastic's ingest pipeline for that product names them. No Elasticsearch involved.

## What it does

- Takes syslog, OpenTelemetry, Fluent Bit, Splunk HEC, HTTP and more through [dfe-receiver](https://github.com/hyperi-io/dfe-receiver).
- Takes cloud and SaaS APIs, S3 and databases through [dfe-fetcher](https://github.com/hyperi-io/dfe-fetcher).
- Takes Beats and Elastic Agent, with only their output setting changed.
- Adds GeoIP, user agent and community ID flow hashes where Elastic's pipeline does.
- Reads and writes Kafka, or gRPC with no broker.
- Delivers [at least once](docs/delivery.md) by default. A record that fails goes to a dead-letter queue.

One deployment runs one source, or finds each event's source in a mixed syslog topic ([agentless mode](docs/configuration.md#agentless-mode-serves-one-syslog-stream-of-many-device-types)).

About one source in five is metrics or state. Most of those only have data when Metricbeat or Elastic Agent collects it, and so do a few log sources such as NetFlow. The rest take any shipper that keeps the original line or record ([what each has to send](docs/envelopes.md)).

`dfe-transform-elastic sources` lists every source a build has.

## Quick start

```bash
cargo build --release
./target/release/dfe-transform-elastic sources
./target/release/dfe-transform-elastic --config config.example.yaml
```

The smallest config names the source and the two Kafka ends:

```yaml
source:
  name: filebeat.okta.default    # one of `sources` above, whatever ships it
  brokers: ["kafka:9092"]
  topics: ["raw_events"]
  group_id: dfe-transform-elastic-my-pipeline

sink:
  topic: normalised_events
  max_message_bytes: 8000000     # per-record ceiling, 4096 to 16 MiB
```

Health and metrics answer on the metrics listener, port 9090 by default: `/livez`, `/readyz`, `/metrics`, `/metrics/manifest`, and `/scaling/pressure` for KEDA.

## Configuration

[config.example.yaml](config.example.yaml) is rendered from the deployment contract with illustrative values for the source and sink. Set those for your deployment (`source.name`, `source.topics`, `source.brokers`, `source.group_id` and `sink.topic` on the Kafka transport). A test pins the file against drift. `dfe-transform-elastic emit-config` reprints it. Settings load from an explicit `--config` path, or from scalo's config cascade under the `DFE_TRANSFORM_ELASTIC` prefix. The [env spelling](docs/configuration.md) of a key depends on its section.

Each transformed event goes out as a separate record, because dfe-loader parses one JSON document per message. Keep `sink.max_message_bytes` below the broker's `message.max.bytes`.

`source.envelope` defaults to `auto`, which reads the producer's wrapper (`beats`, `receiver`, `fetcher`, `hyperi_agent` or `edge_integration_macos`) off each event. A producer's field with an ECS home moves to it. `_source` and `_org_id` stay at the top level to give dfe-loader the table and the tenant, and the fetcher's `_source_fetcher` for dfe-engine's routing rule. What becomes of the rest is in [Unwrap envelope](docs/envelopes.md).
Each side takes a `transport`: `bus` (Kafka, the default) or `direct` (a scalo Push listener in, a gRPC push out).

## Documentation

To change a transform without a release, use [dfe-transform-vrl](https://github.com/hyperi-io/dfe-transform-vrl). Grok, regex, dissect and csv run on [grippo](https://github.com/hyperi-io/grippo-rs), which grew out of this repository's parser work ([what moved](docs/architecture.md#built-on-grippo)).

- [docs/architecture.md](docs/architecture.md): the parts, how data flows and why. Its Components table links each part's page.
- [docs/parity.md](docs/parity.md): what the transform does in place of Elastic's ingest pipeline.
- [docs/compat.md](docs/compat.md) and [docs/compat-policy.md](docs/compat-policy.md): what counts as a difference from Elastic's output, and the known limits.
- [docs/configuration.md](docs/configuration.md): the cascade and the env spellings. Every key is in the [config schema](docs/config-schema.yaml).
- [docs/enrichment.md](docs/enrichment.md): GeoIP, user agent and community ID.
- [docs/README.md](docs/README.md): every page, including parsers, performance and testing.

The suite's published docs are at <https://dfe.docs.hyperi.io>, and this repository's pages at <https://dfe.docs.hyperi.io/dfe-transform-elastic/>.

## Help and contributing

How to work in this repo, the generated artefacts, the test tiers and what tends to bite are in [CONTRIBUTING.md](CONTRIBUTING.md). A question that is not a bug goes in an issue.

Open bugs: [this repo](https://github.com/hyperi-io/dfe-transform-elastic/issues?q=is%3Aopen+is%3Aissue+type%3ABug+-label%3Abacklog+-label%3Anext-minor) | [whole DFE suite](https://github.com/search?type=issues&q=is%3Aopen+is%3Aissue+type%3ABug+-label%3Abacklog+-label%3Anext-minor+repo%3Ahyperi-io%2Fdfe-infra+repo%3Ahyperi-io%2Fdfe-docker+repo%3Ahyperi-io%2Fdfe-deploy+repo%3Ahyperi-io%2Fdfe-engine+repo%3Ahyperi-io%2Fdfe-loader+repo%3Ahyperi-io%2Fdfe-receiver+repo%3Ahyperi-io%2Fdfe-fetcher+repo%3Ahyperi-io%2Fdfe-archiver+repo%3Ahyperi-io%2Fdfe-transform-vrl+repo%3Ahyperi-io%2Fdfe-transform-vector+repo%3Ahyperi-io%2Fdfe-transform-elastic+repo%3Ahyperi-io%2Fdfe-ui+repo%3Ahyperi-io%2Fdfe-hyperdx+repo%3Ahyperi-io%2Fscalo-rs+repo%3Ahyperi-io%2Fscalo-py+repo%3Ahyperi-io%2Flogreducer+repo%3Ahyperi-io%2Fdfe-schemas+repo%3Ahyperi-io%2Fvector-vrl+repo%3Ahyperi-io%2Fculvert+repo%3Ahyperi-io%2Fdfe-clickhouse-rs+repo%3Ahyperi-io%2Ffactbook-rs)

## Licence

BUSL-1.1. See [LICENSE](LICENSE), and [COMMERCIAL.md](COMMERCIAL.md) for commercial terms.
