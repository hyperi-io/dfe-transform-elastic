# Envelope fixtures

One file per inbound envelope the service must recognise, one directory per
family. Each is the wrapper a producer writes, taken from that producer's own
tests or built from the keys the producer documents, because a detector
asserted against a guessed envelope proves nothing.

Every file is the same object:

| key | holds |
|---|---|
| `provenance` | the file the envelope was read from, and what fixes it there |
| `shape` | what the event actually is |
| `detect` | what `envelope::detect` must return for it |
| `event` | the event itself, as the producer emits it |

`shape` and `detect` differ only where a producer writes no marker. Splitting
them is the point: a fixture recording only the truth would make an undetectable
envelope look like a bug, and one recording only the detector's answer would hide
which envelopes we are blind to.

`tests/envelope_detection.rs` walks this directory and asserts `detect`, so
adding an envelope is adding a file.

The `beats` envelopes are under `beats/`, written for this repository from the keys a Beats shipper or Elastic Agent writes around a vendor line: `agent`, `data_stream`, `input` and `message`. The line is an invented Cisco IOS message. `the_beats_shapes_load` fails a run that finds fewer than five.

## The families

| family | who writes it | marker |
|---|---|---|
| `beats` | Beats, Elastic Agent, and anything passed through unaltered | `fileset`, or `data_stream` + `elastic_agent` |
| `receiver` | dfe-receiver, on any transport | `_source`, `_signal`, `_vector_type`, `sourcetype` |
| `fetcher` | dfe-fetcher | `_source_fetcher` |
| `hyperi_agent` | hyperi-agent | `collected`, `id`, `source.type` and an `event` object |
| `edge_integration_macos` | edge-integration-macos | text at `time`, `host` and `key`, with `event` and `schema_version` or a `key` it writes |
| `compliance` | hyperi-agent's compliance records as the edge integrations send them | `class_uid` with HyperI as `metadata.product.vendor_name`, as the event, its syslog line or its Windows event |
| `windows_event` | Fluent Bit's `winevtlog` and OpenTelemetry's `windows_event_log` | An event's XML at `System` or `body`, or `EventRecordID` with `ProviderName` and `Channel`, or under `body` alone `record_id` with `channel` and an `event_id` object |

`beats` is the family name the code uses for everything in the Elastic wrapper, agent
output included -- see `Envelope` in `src/envelope.rs`.

## Three findings the envelopes forced

**The Elastic wrapper does not vary by version -- it varies by input
mechanism.** A filebeat 8.13.2 module event still carries
`fileset.name` with no `data_stream`, so a beats-7-versus-8 detector would be
answering a question the data never asks. The real split is module output
(`@metadata.beat` + `fileset`) against Fleet integration output (`data_stream` +
`elastic_agent`), with a bare `{message, tags}` under both.

**The receiver's marker is not one key.** Six transports tag `_source`, OTLP
tags `_signal` in its generic mode only, the Vector gRPC source tags
`_vector_type` on metrics and traces, and Splunk HEC, lumberjack, gRPC logs and
OTLP's two ClickHouse modes tag nothing at all.

**Lumberjack is the Beats wire protocol, so its payload is a Beats document.**
It lands in the `beats` family despite arriving through the receiver, which is
why family is decided by what the payload looks like rather than by who
delivered it.
