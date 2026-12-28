# Delivery

Delivery is how [dfe-transform-elastic](architecture.md) takes a block from its source, parses it, and gives each event its own record to the sink.

| | |
|---|---|
| Source | `src/pipeline.rs`, `src/service.rs` |
| Image | `ghcr.io/hyperi-io/dfe-transform-elastic` |
| Config | `source`, `sink`, `dlq` |
| Endpoints | 6000 push on direct, 9090 metrics and health |
| Metrics | On `:9090/metrics`, listed below |

The code is in [the repository](https://github.com/hyperi-io/dfe-transform-elastic), and each release assembles the thin chart from `src/deployment.rs`. `source.acknowledgements` and the other keys are in [config.example.yaml](../config.example.yaml) and [configuration.md](configuration.md). This step's metrics are `events_transformed_total`, `events_errored_total`, `events_oversize_total`, `send_filtered_dlq_total` and `pipeline_dead_letters_dropped_total{reason}`.

With `source.acknowledgements` on, the default, the source is acknowledged after the sink takes the batch.

```mermaid
---
config:
  theme: base
  fontFamily: Inter, -apple-system, Segoe UI, Roboto, Helvetica, Arial, sans-serif
  themeVariables:
    fontSize: 15px
    lineColor: "#64748B"
    primaryTextColor: "#0F172A"
    actorBkg: "#FFFFFF"
    actorBorder: "#94A3B8"
    actorTextColor: "#0F172A"
    actorLineColor: "#64748B"
    signalColor: "#64748B"
    signalTextColor: "#0F172A"
    noteBkgColor: "#FFFFFF"
    noteBorderColor: "#94A3B8"
    noteTextColor: "#0F172A"
  themeCSS: >-
    .messageText{paint-order:stroke;stroke:#FFFFFF;stroke-width:3px;stroke-linejoin:round}
---
sequenceDiagram
    accTitle: L4 Detail -- One batch through the service
    accDescr: The source hands a block to the pipeline. For each event the resolver unwraps the envelope and the transform runs. The pipeline sends one record per surviving event, and acknowledges the source once the sink takes them.
    autonumber
    participant source as Source
    participant pipeline as Pipeline
    participant resolver as Envelope resolver
    participant transform as Transform
    participant sink as Sink
    source->>pipeline: Block of records
    loop Each event
        pipeline->>resolver: Resolve and unwrap
        pipeline->>transform: Transform event
        transform-->>pipeline: Continue or Drop
    end
    pipeline->>sink: One record per event
    sink-->>pipeline: SendResult
    pipeline->>source: Acknowledge block
```

*Figure 1. L4 Detail -- One batch through the service. Continue or Drop and SendResult are responses.* Up: [L3 Components -- dfe-transform-elastic](architecture.md).

## How it works

The loop is scalo's `BatchEngine` (`service.rs::run_loop`). It holds each block's source acknowledgement, the Kafka offset commit on the bus or the answer to a push on direct, until the sink has taken every event built from it. `source.acknowledgements.enabled: false` releases it at receipt, and a crash then loses what was in flight.

One record is one event ([envelopes.md](envelopes.md#interfaces)), and JSON is the one payload format. A record whose event would take more than 24 MiB of memory is a dead letter. A MessagePack record, which DFE/XDR 2.0 and 2.1 accepted, is a dead letter like any other binary. Bytes that aren't valid UTF-8 are replaced with U+FFFD and counted on `lossy_payloads_total`, as Beats replaces them before it sends to Elasticsearch, whose own parser rejects the document.

A block is transformed one record at a time and sent a piece at a time, each piece at most one `sink.max_message_bytes` of output. The source is released after the last piece. A retry starts at the piece that failed.

An event goes out with the `_org_id`, `_source` and receive time it arrived with. In agentless mode `_source` is the detected source's label.

An event that fails to unwrap or transform is counted on `events_errored_total`, its record goes to the DLQ, and the batch continues. A transform that returns `Continue` has its `event.original` settled as [parity.md](parity.md) describes.

## Interfaces

Each event goes out as a separate record. `pipeline.rs::serialise_event` gives each one a payload, and `service.rs::send_each` sends them in blocks through `TransportSender::send_batch`, because dfe-loader parses one JSON document per message ([#67](https://github.com/hyperi-io/dfe-transform-elastic/issues/67)). `sink.max_message_bytes`, 8,000,000 bytes by default, bounds each payload under the 16 MiB producer ceiling and each block under gRPC's 16 MiB. An event over the budget sends its record to the DLQ, with its size and the budget as the reason, and is counted on `events_oversize_total`. No broker would take it, and retrying would block the partition.

The sink's `SendResult` decides what happens to the block:

- `Ok` -- The sink took it. Counted delivered.
- `Backpressured`, `RetryAfter` -- A full producer queue, a missing topic, or a broker or listener out of reach. Retried until the sink takes it.
- `Fatal` -- A timeout is retried like `Backpressured`. Anything else, such as authorisation or a closed transport, is not. Stop, block unreleased.
- `Reject` -- The sink rejected a record for good. The block's records are sent one at a time, and each rejected one is written to the DLQ and counted on `send_failures_total` and `records_filtered_total`.
- `FilteredDlq` -- The sink transport sent a block's records and dead-lettered at least one, without naming it. Its records are sent one at a time, each counted delivered or, for the one answered `FilteredDlq`, filtered on `send_filtered_dlq_total` and `records_filtered_total` and written to the DLQ, then the block is released.

## Scaling and failure

When the sink answers `Backpressured`, the block is held and retried until the sink takes it, and nothing after it is committed. A failure no retry can fix stops the loop with the block unreleased, so the restarted consumer reads it again. The direct listener holds pushes from the moment it binds, so a push that lands before the loop starts waits for delivery rather than being answered on arrival.

A push is held at most the hold of this stage's rung on scalo's hold ladder (`push_max_hold`), inside the deadline the stage in front waits, and the bytes held are leased on the memory guard. Every send a held block waits on gives up at that rung's next-hop deadline (`next_hop_send_timeout_ms`): a direct sink's gRPC deadline, and on the bus the producer's `message.timeout.ms` when a direct source holds its pushes. A send that outlasted the hold would land after the push was answered `unavailable`, and its retry would be a duplicate.

Duplicates are the accepted cost: a retried piece re-sends the records that landed, so every consumer downstream must be idempotent.

A record the sink transport would reject, over its `message.max.bytes`, is screened out before the send. Input that is not JSON is a dead letter with the reason `payload is not JSON`. All of them go to the DLQ `dlq` configures, the `dfe_transform_dlq` topic with a transport on the bus and files otherwise ([configuration.md](configuration.md#a-record-that-fails-goes-to-the-dlq-as-it-came)). The block is released once the DLQ holds them. With `dlq.enabled: false` they are dropped and counted on `pipeline_dead_letters_dropped_total{reason}` and `dlq_dropped_total`.

## Key metrics

All are counters from the pod's start.

| Metric | Healthy when |
|---|---|
| `events_transformed_total` | Tracks the events in |
| `events_errored_total` | Flat. Each is an event that failed, sent to the DLQ |
| `events_oversize_total` | Flat. Each is an event too big for one record |
| `pipeline_dead_letters_dropped_total{reason}` | Zero while a DLQ is on |

## Related

- [Transform](transform.md), what runs on each event
- [Unwrap envelope](envelopes.md), what each event is unwrapped from
- [configuration.md](configuration.md), `sink.max_message_bytes` and `source.acknowledgements`
