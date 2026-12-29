# Unwrap envelope

Unwrap envelope is the step in [dfe-transform-elastic](architecture.md) that reads which producer wrapped each event and hands the transform the bare event it was written for.

| | |
|---|---|
| Source | `src/envelope.rs`, `src/registry.rs` |
| Image | `ghcr.io/hyperi-io/dfe-transform-elastic` |
| Config | `source.envelope` |
| Endpoints | None of its own |
| Metrics | On `:9090/metrics`, listed below |

The code is in [the repository](https://github.com/hyperi-io/dfe-transform-elastic), and each release assembles the thin chart from `src/deployment.rs`. `source.envelope` is `auto` (the default), `beats`, `receiver` or `fetcher`, as in [config.example.yaml](../config.example.yaml). hyperi-agent's, edge-integration-macos's and [compliance records](#compliance-records) are detected under `auto` and have no pin. The metrics are under [Key metrics](#key-metrics).

```mermaid
---
config:
  theme: base
  look: neo
  fontFamily: Inter, -apple-system, Segoe UI, Roboto, Helvetica, Arial, sans-serif
  flowchart:
    curve: linear
    nodeSpacing: 40
    rankSpacing: 64
    padding: 18
    wrappingWidth: 280
    htmlLabels: true
  elk:
    preset: modelOrder
    nodePlacementStrategy: BRANDES_KOEPF
    nodePlacementAlignment: BALANCED
  themeVariables:
    fontSize: 15px
    lineColor: "#64748B"
    primaryTextColor: "#0F172A"
    nodeBorder: "#334155"
    clusterBorder: "#0072B2"
    edgeLabelBackground: "#FFFFFF"
  themeCSS: >-
    p{margin:0}
    .node[data-look] rect,.node[data-look] path,.node[data-look] polygon,.node[data-look] .outer-path{filter:drop-shadow(0 1px 2px rgba(15,23,42,.10)) drop-shadow(0 6px 14px rgba(15,23,42,.10))}
    .node rect{rx:10px;ry:10px}
    .cluster rect{rx:16px;ry:16px}
    .node .label div{min-width:150px}
    .node.decision .label div{min-width:0}
    .cluster[data-look] rect{filter:none}
    .nodeLabel{line-height:1.35}
    .nodeLabel b{font-weight:600;font-size:15px;letter-spacing:-0.01em}
    .nodeLabel span{font-size:12.5px;font-weight:400;color:#334155}
    .cluster-label span.nodeLabel{display:inline-block;background:#FFFFFF;color:#0B2A3F;border:1.5px solid #0072B2;border-radius:999px;padding:2px 12px;font-size:11.5px;font-weight:700;letter-spacing:.09em;text-transform:uppercase}
    .flowchart-link{stroke-width:1.75px}
    .labelBkg{background:transparent!important}
    span.edgeLabel{display:inline-block;background:#FFFFFF!important;color:#1E293B;border:1px solid #94A3B8;border-radius:999px;padding:2px 10px;font-size:12px;font-weight:500}
    span.edgeLabel p{background:transparent!important}
    span.edgeLabel:empty{display:none}
    .label-icon{width:20px;height:20px;vertical-align:-4px;margin-right:6px}
    .icon-shape path[stroke-width="0"][fill="none"]{fill:#FFFFFF;stroke:#FFFFFF;stroke-width:12px;stroke-linejoin:round}
    .icon-shape p{background:transparent!important;color:#0F172A}
    .ingest .label-icon{color:#0E8A7D}
    .xform .label-icon{color:#7B4FB0}
    .load .label-icon{color:#0072B2}
    .bus .label-icon{color:#A8517F}
    .store .label-icon{color:#00785A}
    .ui .label-icon{color:#D9480F}
    .ext .label-icon{color:#64748B}
---
flowchart TB
    accTitle: L4 Detail -- Unwrap envelope
    accDescr: Events arrive in one of five producer envelopes, from Beats, dfe-receiver, dfe-fetcher, hyperi-agent or edge-integration-macos. Unwrap envelope resolves the family, per event under auto or pinned by config, and unwraps it into the bare event. The bare event goes to the transform.

    subgraph FAM["Producer envelopes"]
        direction LR
        beats("<b>Beats</b><br/><span>payload in message</span>")
        receiver("<b>dfe-receiver</b><br/><span>any transport</span>")
        fetcher("<b>dfe-fetcher</b><br/><span>top-level payload</span>")
        agents("<b>Endpoint agents</b><br/><span>hyperi-agent, macOS</span>")
        beats ~~~ receiver ~~~ fetcher ~~~ agents
    end

    subgraph UW["Unwrap envelope"]
        direction LR
        resolve("<b>Resolve family</b><br/><span>per event, or pinned</span>")
        unwrap("<b>Unwrap</b><br/><span>to the bare event</span>")
        resolve --> unwrap
    end

    subgraph NEXT["Next step"]
        direction LR
        transform("<b>Transform</b><br/><span>the source's pipeline</span>")
    end

    FAM --> UW
    UW --> NEXT
  class beats ext
  class receiver,fetcher,agents ingest
  class resolve,unwrap,transform part
  classDef ext fill:#F4F6F8,stroke:#94A3B8,stroke-width:1.5px,stroke-dasharray:5 4,color:#0F172A
  classDef ingest fill:#FFFFFF,stroke:#0E8A7D,stroke-width:3px,color:#0F172A
  classDef xform fill:#FFFFFF,stroke:#7B4FB0,stroke-width:3px,color:#0F172A
  classDef load fill:#FFFFFF,stroke:#0072B2,stroke-width:3px,color:#0F172A
  classDef bus fill:#FFFFFF,stroke:#A8517F,stroke-width:3px,color:#0F172A
  classDef store fill:#FFFFFF,stroke:#00785A,stroke-width:3px,color:#0F172A
  classDef ui fill:#FFFFFF,stroke:#D9480F,stroke-width:3px,color:#0F172A
  classDef decision fill:#FFFFFF,stroke:#9A6700,stroke-width:3px,color:#0F172A
  classDef error fill:#FFFFFF,stroke:#C2410C,stroke-width:3px,color:#0F172A
  classDef control fill:#FFFFFF,stroke:#334155,stroke-width:3px,color:#0F172A
  classDef part fill:#FFFFFF,stroke:#94A3B8,stroke-width:1.5px,color:#0F172A
  style FAM fill:none,stroke:#0072B2,stroke-width:1.5px,stroke-dasharray:6 4
  style UW fill:none,stroke:#0072B2,stroke-width:1.5px,stroke-dasharray:6 4
  style NEXT fill:none,stroke:#0072B2,stroke-width:1.5px,stroke-dasharray:6 4
```

*Figure 1. L4 Detail -- Unwrap envelope. Beats is outside DFE.* Up: [L3 Components -- dfe-transform-elastic](architecture.md).

## How it works

`auto` resolves the family per event. A scalo `WorkBatch` spans partitions, so one batch can hold two producers' wrappers. The cost is a few top-level key checks, against an unwrap that cost 2,740 ns an event when benchmarked.

A bare payload with no producer marker is the one quiet failure. Detection falls back to `beats`, there is no `message` to unpack, and the transform runs and emits with almost nothing renamed. Output that looks like the input with an `ecs.version` added is this.

Every source takes all three wrappers, whichever one Elastic's own integration ships it in.

## Interfaces

A Kafka record holds one JSON object, whichever family wrapped it, and so does a pushed one. Line breaks inside the object are fine. A record of several objects, such as NDJSON, is a dead letter whole with the reason `payload holds more than one JSON object`.

- `beats` -- the raw payload as a string in `message`. The transforms are written for this, and Elastic Agent and anything passing a Beats document through unaltered produce it.
- `receiver` -- [dfe-receiver](https://github.com/hyperi-io/dfe-receiver)'s JSON on any of its transports. The syslog arm rebuilds a line into `message`, and the rest pass their payload through with the receiver's field names moved onto the ECS paths they would shadow. A field with no ECS home stays as sent, and so do a Cisco line's `sequence` and `timezone` where the header isn't rebuilt. A JSON record with no line goes where the pipeline reads it.
- `fetcher` -- [dfe-fetcher](https://github.com/hyperi-io/dfe-fetcher)'s JSON, the provider's payload at the top level. The record goes where the pipeline reads it.

### OTLP logs

dfe-receiver's default `otlp.mode`, `hyperdx`, writes `Body`, `LogAttributes` and `ResourceAttributes`. `src/envelope/otlp.rs` renames them to the `generic` mode's `body`, `attributes` and `resource` first. A record with a `Body` and neither of the others stays as sent. A body that is JSON goes to `message` as compact text, not the sender's own bytes, except in a record from [hyperi-agent](#hyperi-agent-records).

## Where a record goes

`src/envelope/fetcher.rs` puts a fetched or pushed record where Elastic's agent input would, because that is the one place its pipeline reads:

| Row | Lands in |
|---|---|
| A provider's record | `message`, as JSON text |
| A record for `o365`, `auth0`, `zoom` and a few more | The key that input uses, such as `o365audit` or `json` |
| A document an agent built | Where its fields are |
| A CloudWatch Logs event | The line in `message`, its log group in `aws.cloudwatch` |
| A CloudWatch metric datapoint | `aws.<service>.metrics.<name>.<statistic>` |
| A line from an S3 object | The line in `message`, the object's path in `log.file.path` |
| A Pub/Sub message | As its record or line, with its id, time and attributes |

- `_source`, `_source_fetcher` and `_org_id` stay at the top level. dfe-loader takes the table and the tenant from the first and last.
- dfe-fetcher parses a CloudWatch Logs line that is JSON unless the unit's `rows.content` says otherwise. The envelope writes the object back as compact JSON for `aws_cloudtrail`, `aws_waf`, `aws_lambda_logs` and every other pipeline that parses the line. `event.original`, where it is kept, has that text and not the bytes AWS sent.
- dfe-fetcher also parses a field inside a record that holds JSON as text. The envelope can't tell which fields those were, so a pipeline that reads one as text loses it. Set `rows.content: json_verbatim` on a unit that feeds an Elastic pipeline.

## Syslog framing

`registry.rs` records what each source has to find in `message`. `Body` is what a source gets unless its own line opens with a syslog header its pipeline reads:

| Framing | `message` holds | Such as |
|---|---|---|
| `Body` | The body with no header | panw |
| `Priority` | The body, behind `<PRI>` where the line had no other header | cisco_meraki, sonicwall_firewall |
| `Line` | The line under an RFC 3164 header | fortinet, cisco_ios, cisco_nexus |
| `Rfc5424` | The line under an RFC 5424 header | checkpoint, citrix_adc |
| `Mixed` | The line under the header it came with | juniper_srx, system_auth |
| `Bsd5424` | RFC 5424, or RFC 3164 with a `Mmm dd` stamp | pfsense |

- `Body` and `Priority` take the body from the parsed fields. A tagless PAN-OS line arrives with its first CSV field in `appname`, and when that is not a valid tag the body is rebuilt from `appname`, `procid` and `message`.
- A product that writes no header takes `Body`, or `Priority` where its pipeline reads a `<PRI>`, so a header a forwarder adds never reaches its pipeline. Snort's syslog alert, which starts with `[`, is read behind its header.
- `pps_log` takes `Line`, which keeps the header its product writes. A sample with none arrives with the forwarder's. `zscaler_zia_alerts` takes `Priority`, so a header the receiver split off doesn't reach its pipeline, which needs it.
- The other four take the receiver's opt-in `_raw` where present. Otherwise the line is rebuilt from the parsed fields, a Cisco line's sequence number and zone included.

## What a delivery stamps

- A record that names no `@timestamp` gets the receive time, where its wrapper has one, before its pipeline runs, as an agent's read time would. A pipeline in `OWN_TIME_DATASETS` takes the record's own time only where the field is empty, so it gets the receive time afterwards.
- `event.ingested` is written after the pipeline. So are a syslog header's `host.hostname` and `log.syslog.*` for a `Body` or `Priority` source, `system.auth` and `system.syslog`.
- OTLP's observed time becomes `event.created` once the pipeline has run, where it wrote none. A severity number of 0 and an empty scope are dropped.
- Text in `log` with no `message`, or a blank one, is the line, whichever source it is for. Fluent Bit's tail input, Fluentd and Docker's `json-file` driver put it there. A fetched record and an agent's document are left alone, and an object at `log` is ECS.
- Beside that line, `date`, `@timestamp` or a numeric `timestamp` is the read time, which a time in the line overrides.
- `fluent` and `grpc` have no mark of their own, so under a routing label their `timestamp` isn't lifted unless the line is in `log`.
- A JSON record can hold a `message` of its own. For the datasets in `OWN_MESSAGE_DATASETS`, a record with fields besides a shipper's goes to the pipeline whole, and its `message` stays text. A `message` holding the source's own fields is the record itself. For Elasticsearch's audit, deprecation, server and slow logs, a record with plain text in `message` is the line. `beyondtrust_epm.event` has no field of its own to tell by, so a field no shipper adds beside its `message` makes the outer record the record.
- A receiver record under a routing label is read as a transport only by that transport's own marks: `_signal`, or a text `body` with no `message`, for OTLP, `__name__` for remote-write, and a line in `message` for syslog, gelf and Splunk HEC. A document with `agent.type` is read as syslog where it holds a split header field besides `hostname`, and as no transport otherwise.
- 44 sources keep only the fields their product's JSON defines, as Elastic's pipelines do, and `tests/original.rs` lists them.
- dfe-receiver's syslog doesn't take HAProxy's connection format, which its pipeline reads with the header.
- `DIFFERS` in `tests/any_shipper.rs` names each source seen to differ between shippers on the test samples, and why.

## hyperi-agent records

A `hyperi_agent` record is one log event hyperi-agent read off a host. Any source takes the line of a file it tailed. 17 sources take a record that names its own kind: the Windows channels, the Linux audit log, a [Linux host's](#linux-records) audit and Sysmon records, a Mac's [two streams](#macos-records) and [compliance records](#compliance-records). `src/envelope/hyperi_agent.rs` turns it into the document the winlog or log input writes:

| Record | Lands in |
|---|---|
| `event.system` | `winlog.*`, with `event.code`, `event.provider`, `event.action`, `event.outcome` and `log.level` |
| `event.event_data`, `event.data`, `event.binary` | `winlog.event_data`, unnamed values as `param1` onward |
| `event.user_data` | `winlog.user_data`, its one element flattened and named in `xml_name` |
| A file's `event.message`, `path`, `offset` | `message`, `log.file.path`, `log.offset` |
| `time`, `collected`, `id` | `@timestamp`, `event.created`, `event.id` |
| `host` | `host.name`, `host.id`, `host.os.type`, and a forwarding host in `agent.name` |
| `source`, `stream`, `seq` | `hyperi_agent.*` |
| Any other top-level key, such as `threat`, `tags` and `fields` | Where it was |

- A record is known by `collected`, `id`, a text `source.type` and an `event` object. The agent can leave out `agent` and `host`. A Windows event with no `host` takes its name from `event.system.computer`, and a macOS one from its own `host`.
- Over syslog the record is a message from `hyperi-agent`, as JSON text or under `json` where the receiver parsed it. The receiver's `_` keys beside it stay, and the record's own go, less `_tags`, because the receiver never checked them and `_org_id` picks the tenant.
- Over OTLP the log's body is the event's message, or the whole event as JSON where it has none, and each other field is an attribute. `src/envelope/hyperi_agent/attributes.rs` puts the record back, in either of the receiver's OTLP modes. A record is known by `service.name` of `hyperi-agent` and a `service.version` in the resource, and the attributes `log.record.uid`, `hyperi.collected`, `hyperi.source.type` and `hyperi.source.name`.
- An OTLP body that is JSON is still the message. It is the whole event only from a source that has events with no message (`windows_event_log`, `journald`, `unified_log` and `hyperi_audit`), and only where the attributes under `event.` are the same values.
- What a collector on the way added to an OTLP record stays in `attributes` and `resource`, and any other OTLP field with a value where it was. The severity is left out where the event has a level, because the agent makes it from that.
- Where one OTLP attribute's name starts another's, as `fields.team` does `fields.team.name`, both stay in `fields`, as `team` and `team.name`.
- OTLP has the time in milliseconds. The event's own time is used where it is the same one said more finely.
- An OTLP attribute is always text. The numbers of `event.system`, a file's `offset` and a macOS log line's `pid` and `uid` are read back. Any other number, such as one under `fields`, stays text. A list inside `event.user_data` stays as its JSON text.
- `_tags` comes out as it was sent.
- `event.system.channel` picks the source in agentless mode. With `source.name` set, a record for another source passes through. `windows_forwarded` takes every channel, and one with no source of its own comes out as the winlog input lays it out.
- Some hosts send an event another event's task text. A Sysmon, Security auditing or PowerShell task is named from the event's id or task number in `winlog.task`, and in `event.action` where its pipeline names no action. Opcodes 0 to 9 are named from the number too. Any other keeps the text it came with.
- An audit line is known by its text, `type=` and `msg=audit(`, and a Sysmon for Linux event by its XML, because a file source can have any name.
- A line of any other file is read as another shipper's line is, by the configured source or the one detection finds. The fields above are beside it.
- A journal entry is known by the fields journald itself writes: `_TRANSPORT` of `audit` for an audit record, and `_SYSTEMD_UNIT` of `sysmon.service` with Sysmon's XML in `MESSAGE`. The entry has no `type=` or `msg=audit(`, so the line auditd writes is made again from `MESSAGE`, `_AUDIT_ID` and `_SOURCE_REALTIME_TIMESTAMP`, and holds the whole of `MESSAGE`. Its other fields go to `hyperi_agent.*`.
- The agent sends a user's SID with no name, which a beat looks up on the host. An event with no account name in its data has `user.id` alone.
- hyperi-agent's ATT&CK labels, off by default there, come out as it sent them on Windows, Linux and macOS records: `id` and `name` arrays under `threat.technique`, `threat.technique.subtechnique` and `threat.tactic`. Nothing here adds one, and a technique id in an audit key stays in the key.
- A record no transform runs on is emitted as it arrived and counted by `reason`:

| `reason` | The record is |
|---|---|
| `other_source` | One another source reads |
| `no_system` | A gap, or an event that didn't render |
| `unknown_type` | Any other entry of the journal, or a line the Linux source doesn't read |
| `unsplit_batch` | A sender's whole `{"events": [...]}` body, not split on the way in |

## Windows events from Fluent Bit, NXLog and OpenTelemetry

Set each to send the event's XML, for Sysmon's channel too. `src/envelope/windows.rs` then gives the document hyperi-agent's record of the same event gives, whichever way it reached dfe-receiver.

| Shipper | Set | The XML is in |
|---|---|---|
| Fluent Bit's [`winevtlog`](https://docs.fluentbit.io/manual/data-pipeline/inputs/windows-event-log-winevtlog) input | `render_event_as_xml: true` | `System` |
| OpenTelemetry's [`windows_event_log`](https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/main/receiver/windowseventlogreceiver) receiver | `raw: true` | `body` |
| NXLog's [`im_msvistalog`](https://docs.nxlog.com/refman/current/im/msvistalog.html) input, sent with `to_json()` | `CaptureEventXML TRUE` | `EventXML` |

- NXLog Community Edition's manual has no such directive, so its [own fields](#nxlogs-own-fields) are all it sends.
- Leave OpenTelemetry's `suppress_rendering_info` off, because the event's message is in what it takes out.
- Fluent Bit's XML has no task text, so a task with no name in our tables is its number in `winlog.task`.
- `host.name` is the event's own `Computer`. A shipper on another host is in `agent.name`, where it says which: Fluent Bit's `hostname`, or OpenTelemetry's `resource_detection`.
- `event.created` is when the shipper read the event.
- An event time no pipeline can read is kept in `winlog.time_created_text`, whichever agent sent it. `@timestamp` is then the time the record has, else when it was read or received. `2026-01-02 03:04:05.499152 UTC` is read.
- These records are detected under `auto` and have no pin. XML cut short is a dead letter.

Detection rules need the XML. Without those settings each shipper sends an event's own fields, and less can be read:

| Shipper | What its fields can't say |
|---|---|
| Fluent Bit | The names of the event's values. `StringInserts` is a bare list, and it skips some values, so a place in it doesn't say which value it is. So a process event has none of its `process.*` fields, nor the user its values name. The time is in whole seconds, Sysmon's too |
| NXLog | Which fields are the event's own values, and in Community Edition the time's zone |
| OpenTelemetry | Which number a text stands for. `level`, `task`, `opcode` and `keywords` are in the host's language, and names in our tables are read |

- Fluent Bit's list is kept in `winlog.string_inserts` and counted in `event_data_unnamed_total`. `event_data_as_map: true`, in newer versions, sends names. It still sends whole seconds, and an account's name for its SID.
- A text no table has stays in `body`, with the rest of what the collector sent.
- Windows can give the collector another event's task text. A Windows 11 host sent `Sensitive Privilege Use` for each 4688. The Security events in `audit_task` (`src/envelope/hyperi_agent/task_names.rs`), 4688 among them, are named by id instead. Any other keeps the text it came with, such as 4625 and 4673, which Windows files under two tasks.

### NXLog's own fields

NXLog's JSON has `System`'s fields and the event's values side by side. `src/envelope/nxlog.rs` puts the first in `winlog.*` by NXLog's names for them and the rest in `winlog.event_data`. A field your NXLog config adds goes there too, unless the record has `EventXML` or the `EventData` XML newer versions send. The names and forms follow NXLog's manual, not records from a running host.

Send it over HTTP or `om_kafka`, as dfe-receiver's [NXLog page](https://github.com/hyperi-io/dfe-receiver/blob/main/docs/nxlog.md) sets out. Its syslog output keeps the message alone and its GELF output puts `_` before each name, and neither is read as a Windows event.

These stay where NXLog put them, each counted in `event_fields_unread_total`:

| Field | Why |
|---|---|
| `EventTime` with no zone | The host's local time. `@timestamp` is when the event was received |
| Community Edition's `ProcessID` and `ThreadID` | NXLog's names ignore case, so an event's own `ProcessId` can be the value |
| A name with a dot in it | From `UserData`, whose element it doesn't name for certain |
| An account with no SID in `UserID` | It can be one your config added |

An event's value is lost where NXLog has the same name for a field of its own, such as `EventType` in Sysmon's registry and pipe events.

## Linux records

`filebeat.linux_endpoint.default` reads a Linux host's audit records and Sysmon events from any shipper. `src/envelope/linux.rs` reads the form off each record, puts it where Elastic's `auditd` or `sysmon_linux` pipeline looks and runs that one. `data_stream.dataset` is `auditd.log` or `sysmon_linux.log`, per record.

| Shipper | Audit records | Sysmon for Linux |
|---|---|---|
| hyperi-agent, over HTTPS, syslog or OTLP | A line of `audit.log`, or the journal | The XML in `/var/log/sysmon` or the journal |
| edge-integration-linux, rsyslog | A syslog message | A syslog message |
| Filebeat, Fluent Bit, an OpenTelemetry `filelog` receiver | A line in `message`, `log` or `body` | The same |
| Elastic Agent | Its `auditd` integration | Its `sysmon_linux` integration, already decoded |
| Auditbeat, Elastic Agent's `auditd_manager` | One document an event | Not sent |

- A record starts at its own text, so a syslog tag, a host name or `node=` before it doesn't stop it being read.
- auditd writes several records an event, one a line. Auditbeat merges them into one document. `auditd.log.record_types` lists every record a row holds, and `record_type` is the one that says most: `EXECVE`, else `PATH`, else the event's own. `auditd.log.names` lists every `name` the row's records have, and `name` is the file the event made, else the first that isn't a parent directory.
- auditd names the system call only under `log_format = ENRICHED`. Under `RAW` the name in `auditd.log.SYSCALL` comes from the number, for x86_64, aarch64 and i386. A user or group name can't be got back, so `RAW` rows have ids alone.
- A Sysmon event a log server collected is its own host's: `host.name` is the event's `Computer`, the server's name goes to `agent.name` and what else it said of itself to `observer`. `windows_forwarded` treats an event from a Windows Event Collector the same way.
- XML cut short is a dead letter. Any other record passes through whole, counted under `unknown_type`.
- The match is on what a record holds, and any host that can reach a listener can send one that looks the same. It picks a pipeline and proves nothing about who sent it.

Send auditd's or Sysmon's own file. A line of `/var/log/syslog` or `/var/log/messages` is read here too, but the receiver's Linux source doesn't match one. `ausearch -i` text isn't supported: it has no sequence number, and names where the ids go.

Not read yet, on a Mac: raw `log stream` or `eslogger` output.

## Linux host names

An audit record's `host.name` is the first of these:

1. auditd's `node=`
2. The syslog header's
3. The shipper's name: `host.name`, else OpenTelemetry's `resource`, else Fluent Bit's `hostname`, in the record or the OTLP attributes, or its `host`

An IP address or `localhost` never wins over a real name, wherever either came from.

Where one of them differs from the shipper's name, a log server sent another host's record. The server goes to `agent.name` and what it said of itself to `observer`. A short name and its FQDN are one host, and keep the shipper's spelling. Two different FQDNs are two hosts.

| Shipper | Sends its name | To turn it on |
|---|---|---|
| hyperi-agent, Filebeat, Auditbeat, Elastic Agent | By default | |
| edge-integration-linux | By default, in `node=` and the syslog header | |
| rsyslog | By default, in the syslog header | |
| Fluent Bit | No | The [`sysinfo`](https://docs.fluentbit.io/manual/data-pipeline/filters/sysinfo) filter with `hostname_key: hostname` |
| OpenTelemetry collector | No | The [`resource_detection`](https://github.com/open-telemetry/opentelemetry-collector-contrib/blob/main/processor/resourcedetectionprocessor/README.md) processor with `detectors: [system]`, in the logs pipeline |
| auditd | No | [`name_format = hostname`](https://man7.org/linux/man-pages/man5/auditd.conf.5.html) in `auditd.conf` |

- Set `name_format` on every host whose audit log goes through a central log server, because `node=` stays in the line whatever carries it.
- Fluent Bit's [`opentelemetry` output](https://docs.fluentbit.io/manual/data-pipeline/outputs/opentelemetry) sends the line and drops `hostname`, unless `logs_body_key_attributes: true` puts it in the attributes.
- Fluent Bit's `record_modifier` with `hostname ${HOSTNAME}` works too, where the service has that variable set.
- On an OpenTelemetry gateway set `override: false`. The default replaces the name each host sent with the gateway's.
- A syslog-ng relay rewrites the header's name by default, to the address or name of whatever sent it the line. Set [`keep-hostname(yes)`](https://syslog-ng.github.io/admin-guide/040_Quick-start_guide/002_Configuring_syslog-ng_relays/001_How_relaying_works.html) on each relay and on the server.
- A record with no name goes out without one, counted by source in `endpoint_host_missing_total`.

## macOS records

An `edge_integration_macos` record is one Endpoint Security event or one unified log line from edge-integration-macos. It arrives as JSON of its own, as the text of a syslog message, or inside a `hyperi_agent` record, as an object or as a line of the spool file. `src/envelope/macos.rs` lays all four out alike:

| Record | Lands in |
|---|---|
| `time`, `host` | `@timestamp`, `host.name`, with `host.os.type` as `macos` |
| `key` | `tags`, whole |
| `event`, `seq` | `event.action`, `event.sequence` |
| `Image`, `processImagePath` | `process.executable`, `process.name` |
| `process`, `CommandLine`, `pid` | `process.name`, `process.command_line`, `process.pid` |
| `ParentImage`, `ppid` | `executable`, `name` and `pid` under `process.parent` |
| `signing_id`, `team_id` | The same names under `process.code_signature` |
| `uid`, `ruid` | `user.id`, `process.real_user.id` |
| `TargetPath` | `file.path`, `file.directory`, `file.name`, `file.extension` |
| Both paths of a `rename`, `link` or `clone` | `file.Ext.original.path`, and `file.path` with its parts |
| `level`, `message` | `log.level` in lower case (`Default` is `info`), `message` |
| `threat`, `_tags` | Where it was |
| Any other key, such as `target`, `subsystem` and `category` | `macos.*` |

`event.kind` is `event`, or `metric` for a record about the stream itself, which has a `hyperi_` key such as `hyperi_audit_gap` and no `event`. The other two classes come from `event`:

| `event` | `event.category` | `event.type` |
|---|---|---|
| `exec` | `process` | `start` |
| `create`, `unlink` | `file` | `creation`, `deletion` |
| Any other that names a file | `file` | `change` |
| A login, an unlock, `su`, `sudo` | `authentication` | `start` |
| A logout | `authentication` | `end` |
| Any other | Not set | Not set |

- `filebeat.macos_audit.default` and `filebeat.macos_log.default` each read both streams. `data_stream.dataset` is the record's own, `macos.audit` or `macos.log`.
- Inside a `hyperi_agent` record, the agent's time and host name are the ones kept. A Mac's name that differs from the agent's goes in `host.hostname`.
- `_tags` and `threat` around a record win over the record's own, which go under `macos`. So does any other `_` key inside a syslog message or an agent's record, because the receiver never checked it and `_org_id` picks the tenant.
- A syslog message cut short on the way holds broken JSON, so it's a dead letter.

### Sigma rules

Of the 70 SigmaHQ `process_creation` rules for macOS, 69 read only fields an `exec` record has. The other reads `OriginalFileName`, which a Mac doesn't record.

## Compliance records

A compliance record is a check, a scan summary or a product record from hyperi-agent or an edge integration, as hyperi-agent's `compliance/schema/` defines it. `filebeat.hyperi_compliance.default` reads it as `data_stream.dataset` `hyperi.compliance`, and `src/envelope/compliance.rs` lays it out.

| Arrives as | The record is |
|---|---|
| JSON over HTTPS | The top level |
| A `hyperi_agent` record | `event`, or the first data value of a `HyperI-Compliance` Windows event |
| Syslog from `hyperi-tls`, or from `hyperi-audit` with a `msgid` of `hyperi_report` | The text of `message`, or the object under `json` |
| Winlogbeat | `winlog.event_data.param1` |
| A forwarded Windows event, or another shipper's XML of it | The event's first data value |

| Record | Lands in |
|---|---|
| `time`, `message`, `severity_id` | `@timestamp`, `message`, `event.severity` |
| `device.hostname`, `uid`, `os.name`, `os.type` | `host.name`, `host.id`, `host.os.name`, `host.os.type` |
| `finding_info.uid` | `compliance.finding_uid` |
| `metadata.product` of a check or summary, `app` of a product record | `compliance.product.name` and `version`, and `agent.type` and `agent.version` where nothing else named an agent |
| `class_uid`, `activity_id`, `activity_name` | The same names under `compliance` |
| `compliance`, `profile`, `target`, `check`, `report` | `compliance.*`, with `profile`, `target`, `check` and `report` under it |

- `event.kind` is `state` and `event.category` is `["configuration"]`.
- A check's `event.outcome` is `success` for a pass or a warning, `failure` for a fail and `unknown` for the rest. A summary and a product record have none.
- Empty text is left out where the schema allows it. So are `type_uid`, `category_uid`, `class_name`, `compliance.status`, `finding_info.title`, `metadata.version`, `report.schema`, `app.vendor_name`, `app.url_string` and, of a product record, `metadata.product`.
- A record that doesn't match goes out as it came, counted under `unknown_type`. The check covers the types, the required fields and the numbers the contract allows, not the schema's patterns.
- A field the contract doesn't have never fails a record. The record's text goes to `event.original` and the event is tagged `preserve_original_event`. A record that is the whole event also keeps the field in place, unless the record lands with that path.
- `windows_forwarded` takes the channel's events as any Windows event, so only `hyperi_compliance` reads them as records.

## Scaling and failure

A pinned `source.envelope` unwraps every event as that family. An event that looks like another is counted on `envelope_contradicted_total`. `receiver` also takes the Windows, Linux, macOS and compliance records that name their own kind, because dfe-receiver delivers those too.

## Key metrics

Each counts from the pod's start, `envelope_contradicted_total` by batch.

| Metric | Healthy when |
|---|---|
| `envelope_contradicted_total` | Zero. A count is a batch unlike the pinned envelope |
| `endpoint_unread_total` | Steady. `unsplit_batch` is zero |
| `endpoint_host_missing_total` | Zero. A count is an endpoint record with no `host.name`, by [source](#linux-host-names) |
| `event_data_repeats_total` | Zero. A count is a value dropped from a Windows event's XML, because an earlier one has its name |
| `event_data_unnamed_total` | Zero. A count is an event from Fluent Bit with [`render_event_as_xml`](#windows-events-from-fluent-bit-nxlog-and-opentelemetry) off |
| `event_fields_unread_total` | Zero. A count is a field [NXLog](#nxlogs-own-fields) sent that can't be read for certain |

## Related

- [Transform](transform.md), which runs on the bare event
- [configuration.md](configuration.md), agentless mode and the transports
