# What dfe-transform-elastic does

dfe-transform-elastic turns Beats and Elastic Agent events, and syslog from firewalls, switches and other devices, into the ECS output Elastic's ingest pipeline gives for the same integration. Field names, types and enrichment match, apart from the differences named below, so dashboards, rules and queries built for that output keep working. Where Elasticsearch's output is wrong, you get the correct value instead ([compat-policy.md](compat-policy.md#correct-beats-bug-compatible)).

It is deliberately not a reverse-engineered copy of the Elasticsearch pipeline engine. Elastic runs each pipeline on an ingest node as a chain of generic processors, with Painless scripts and grok and regex doing most of the parsing, and every event pays that CPU cost. dfe-transform-elastic compiles each integration's pipeline into native Rust ahead of time. The output is the same or better, and the hot path pays only for the work each event needs.

## Pick what each source pays for

Each level costs more CPU than the one above it, and each source sits at whichever level it needs:

- No transform: the source names none, and its events land as sent. Nothing is parsed, so this costs least.
- One integration: the source names it, such as `filebeat.cisco_asa.default`, and every event runs that one compiled pipeline.
- Agentless: one syslog stream carries many device types. A detector reads a marker off each line, runs the matching integration and stamps the source. By default a line no marker claims passes through unparsed ([configuration.md](configuration.md#agentless-mode-serves-one-syslog-stream-of-many-device-types)).

## How each part of an ingest pipeline runs

### Parsing and logic

- Ingest processors -- Compiled Rust per processor, in the pipeline's order. Every processor a shipped pipeline uses is covered ([parsers.md](parsers.md#processor-taxonomy)).
- Grok -- Each pattern is compiled once and reused. grippo lowers a pattern to native steps where it can, and runs the rest on its regex ([parsers.md](parsers.md)).
- Painless scripts -- A script with a Rust equivalent runs as Rust. One without is skipped, so the fields it would set are missing. `painless_handled_total` and `painless_unhandled_total` count both ([parsers.md](parsers.md#painless-coverage)).
- Pipeline calls -- The called pipeline is built into the caller, so there is no call per event.
- `foreach` -- A loop.
- Conditions -- A native `if`. A condition with no Rust equivalent never runs the processor it guards.
- `on_failure` -- Runs as Elastic runs it, beside `ignore_failure` ([transform.md](transform.md#scaling-and-failure)).

### Enrichment

- GeoIP -- One MMDB lookup with a bounded cache, by default on DB-IP Lite in place of MaxMind GeoLite2, so geo fields can differ from Elastic's.
- User agent -- uap-core's rule table, a newer release than the one Elasticsearch ships.
- Community ID -- The same flow hash.

Elastic keeps the raw line in `event.original` beside the parsed fields. Here it is kept once:

- An event tagged `preserve_original_event`, Elastic's own opt-in, keeps `event.original`.
- An event that parsed into fields drops it, because the fields carry the content.
- An event where nothing parsed gets the line back in `message`, counted on `events_unparsed_original_restored_total`.

## Where ours differs on purpose

In these sources a step in the pipeline misses what it was written to do. The rule is in [compat-policy.md](compat-policy.md#a-scripts-own-bugs). `tests/compare-policy.yaml` has the reason for each one the corpus meets, and tests under `crates/dfe-transforms/tests/integration/` pin the rest.

<details><summary>The sources where ours differs, and what each side writes</summary>

| Source | Elastic | Here |
|---|---|---|
| aws CloudTrail | A console login marked `Failure` can be a success | A failure |
| azure audit logs | A target resource loses fields such as `groupType` | Every field |
| beyondinsight_password_safe, sailpoint_identity_sc | No `event.id` | The id sent |
| box_events alerts | No `threat.indicator.confidence` | The alert's priority |
| box_events, f5_bigip | Some times at midnight | The time sent |
| coredns errors | `dns.response_code` is a number | Its name |
| crowdstrike users | One user's name can have another's SID | One user's |
| jamf_protect telemetry | A parent has the responsible process's user | Its own user |
| okta, with `remove_flattened_debug` | Four debug fields keep camelCase names | snake_case, as the rest |
| okta | `interface` overwrites `authentication_provider` | Both fields |
| panw authentication | Every attempt is a success | The record's own result |
| panw decryption | A record with no error message is a failure | A success |
| pfsense DHCP | The client's name isn't in `related.hosts` | It is |
| rapid7_insightvm | `package.version` is a name or a file path | Left out |
| sentinel_one_cloud_funnel hosts | `related.hosts` lists the OS and machine type | Host names |
| sentinel_one_cloud_funnel signatures | A process's signature is on its parent | On the process |
| sentinel_one_cloud_funnel users | A plain user name is a domain too | No domain |
| sophos WAF actions | An allowed request is denied | Allowed |
| sophos WAF statuses | The HTTP status is in `destination.bytes` | In `http.response.status_code` |
| sublime_security audit | `url.query` holds `&` and `=` unescaped | Escaped |
| sysmon_linux names | `process.name` can be `sysmon` | The executable's name |
| teleport | An SFTP open is a denied connection | The SFTP action |
| traefik clients | A client sent as `ip:port` is lost | `source.ip` and `source.port` |
| traefik times | `@timestamp` is when the line was written | When the request started |
| windows, sysmon_linux | A deleted file's hash is the process's | The file's |
| zeronetworks | One entity of a list | All of them |

</details>

## What runs elsewhere

Some of Elastic's work happens before or after the ingest pipeline, and in DFE it sits with another component:

| Elastic | In DFE |
|---|---|
| Collection by a Beat or Agent | The Beat or Agent still collects. DFE reads what it sends |
| Syslog and CEF transport parsing | dfe-receiver, or the Beat or Agent |
| Agent-side processors such as `add_host_metadata` | Run on the source machine, so the fields arrive set |
| `enrich` processor | dfe-loader's enrichment columns |
| `reroute` and `final_pipeline` | Kafka topic routing |
| `@custom` pipelines and the `inference` processor | Not run |

o365 and panw need Filebeat's own processors upstream. Part of their parsing runs inside Filebeat, before the ingest pipeline ([compat.md](compat.md#known-limits)).
