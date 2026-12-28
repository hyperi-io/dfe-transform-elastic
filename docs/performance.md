# Performance counts

The `instr` bench counts the instructions an operation of the transform's batch path costs, on fixed fixtures and one quiet host. The sections after the workloads describe the hot path and the Criterion benches. Every count table but the shipper cost table, which says its own, shares this provenance:

- CPU: x86_64, a 12th-generation Intel Core mobile CPU with performance and efficiency cores, the run pinned to one logical CPU on each of two performance cores, their SMT siblings idle. DFE's default nodes are arm64 and there is no arm64 bench host, so there are no arm64 counts.
- Host for the current rows: none. No quiet-host `table` run has counted these arms yet, so the tables carry no counts.
- Build: the `bench` profile, which is the release profile's opt-level 3 and one codegen unit with thin LTO and unwinding panics. The shipped release build adds fat LTO, PGO and BOLT and aborts on panic, so a count here is not the shipped binary's.
- Allocator: jemalloc, through the `jemalloc` feature, as shipped.
- Runner: Gungraun and `gungraun-runner` at the version `Cargo.lock` resolves, recorded with each row.
- Backend and event: Gungraun's perf backend in direct mode, counting `instructions:u`. That is every userspace instruction any thread of the process runs between the start and the end of an arm's iterations.

## Running the instruction counts

On the quiet bench mule, in this order:

1. Take the lease, `hyperi-ai coord lease take bench-<mule> --mode exclusive`, and read `hyperi-ai coord lease show`.
2. Check the 1-minute load average is under 0.1.
3. Build unpinned: `cargo bench --bench instr --features jemalloc --no-run`.
4. Pick one logical CPU on each of two physical performance cores (`/sys/devices/cpu_core/cpus`, cores from the `lscpu -e` CORE column) and leave their SMT siblings idle.
5. Warm both together for 45 s, one `taskset -c <cpu> timeout 45 sh -c 'while :; do :; done'` on each.
6. Run pinned to both, with `perf` on `PATH` and the `gungraun-runner` `Cargo.lock` resolves (`hyperi-ci bench install-runner`).
7. Read `hyperi-ai remote who --host <mule>` each minute of the run and `coord lease show` after it, then release the lease.

An agent sends steps 2 to 6 as one `hyperi-ai remote run --quiet -- <cmd>` job. The `bench:` block in `.hyperi-ci.yaml` names the target and its features for the `hyperi-ci bench` verbs. `hyperi-ci bench table --before <rev> --after <rev> --build-only --out <dir>` builds both revisions into one bundle, `--wait-load <dir> --cpus <a>,<b>` waits for a quiet host and warms the CPUs, and `--reuse <dir> --cpus <a>,<b>` reads both sides in three ABBA blocks and writes `table.tsv`. A repo with no baseline adds `--first-baseline` to the build and the read. Without the verbs:

```bash
taskset -c <a>,<b> cargo bench --bench instr --features jemalloc -- --default-tool=perf --nocapture
```

perf's `cpu_core` and `cpu_atom` lines are summed. The harness is `bench-harness`, a dev-dependency on bench-harness-rs at the rev `Cargo.toml` pins. Fixtures come from `BENCH_FIXTURES`, else `corpus` beside the executable, else `benches/instr/fixtures` when cargo started the bench.

Each arm's setup warms one step. The arm's digest, the bytes of one step, is committed in its workload's `ARMS` table because the harness reads it before any fixture is open. A unit test holds each digest to the fixtures, so a fixture change fails `cargo nextest run --test instr_digests` with the new value. Teardown checks the count is N x B, the bytes the steps made and the thread set, then appends one `BENCH_ROW` JSON line, record `observed`, to the file `BENCH_ROWS_FILE` names. The row's `cpus` has the pinned CPUs, their SMT siblings and their `/proc/stat` ticks across the counted run.

With `BENCH_ROWS_FILE` set, a run not pinned to two physical cores stops in setup. With it unset, the checks still run, no row is written and stderr says so. The run writes an `inventory` row an arm to `instr-inventory.jsonl` in Gungraun's home, `target/gungraun` under cargo. Rows the bench host counts under a confirmed lease go in [performance.tsv](performance.tsv), one row an arm a revision. The fixtures and how their expected files are made are in [the fixtures README](../benches/instr/fixtures/README.md).

## Techniques

Techniques that won on a W bench, carried to the rest of the code. None yet: a row needs a conclusive win against a baseline.

| Technique | What it does | Where it won | Gain | Code it needs |
|---|---|---|---|---|

## Tried and lost

None yet.

| Technique | Where | What it cost |
|---|---|---|

## Workloads

W1 is B = 100 Kafka records of one Beats event each, cycled from 3 Cisco IOS syslog lines (`benches/instr/fixtures/w1/events.ndjson`), taken one stage further by each arm in the order the service runs them. The source is `filebeat.cisco_ios.default` with the envelope on `auto`.

<!-- doclint-disable-start DOC-TABLE-1 -->

| Arm | Adds | Path | N | B | Unit | Instructions a batch | CPU time | Revision | Fixture fingerprint | Standing | Cold | Runs |
|---|---|---|---:|---:|---|---|---|---|---|---|---|---|
| `control_copy_batch_b100` | A copy of each record, the drift check no transform change touches | control | 1,000 | 100 | batch | - | - | - | - | - | no | - |
| `parse_batch_b100` | Each record parsed into its event | json | 1,000 | 100 | batch | - | - | - | - | - | no | - |
| `transform_batch_b100` | Each event's envelope detected and unwrapped, then the Cisco IOS pipeline run on it | json, beats, cisco_ios | 1,000 | 100 | batch | - | - | - | - | - | no | - |
| `serialise_batch_b100` | Each transformed event written as one payload | json, beats, cisco_ios, serialised | 1,000 | 100 | batch | - | - | - | - | - | no | - |

<!-- doclint-disable-end -->

The arms run on one thread with no runtime. Outside every arm: the Kafka consume, the block cap's flush, the metrics the service records for a batch and the produce.

W1 path files: `src/pipeline.rs`, `src/envelope.rs`, `src/registry.rs` (the Cisco IOS transform and its framing) and `crates/dfe-runtime` and `crates/dfe-transforms` under it.

W2 is B = 100 User-Agent strings through `enrichment::user_agent::parse`, cycled from 4 lines (`benches/instr/fixtures/w2/user_agents.txt`). The arms don't nest.

<!-- doclint-disable-start DOC-TABLE-1 -->

| Arm | Adds | Path | N | B | Unit | Instructions a batch | CPU time | Revision | Fixture fingerprint | Standing | Cold | Runs |
|---|---|---|---:|---:|---|---|---|---|---|---|---|---|
| `control_copy_uas_b100` | A copy of each string, the drift check no parser change touches | control | 10,000 | 100 | batch | - | - | - | - | - | no | - |
| `ua_hit_batch_b100` | Each string answered from the cache | seen string | 3,000 | 100 | batch | - | - | - | - | - | no | - |
| `ua_miss_batch_b100` | Each string read by the rules and kept | unseen string | 300 | 100 | batch | - | - | - | - | - | no | - |

<!-- doclint-disable-end -->

W2 path files: `crates/dfe-runtime/src/enrichment/user_agent.rs` and its rule table.

## The cost of taking a line from any shipper

Instructions an event, before and after one rule for reading and keeping a line from every shipper. Counted with `perf stat -e instructions:u` on one core, 200 batches of 100 records, a release build with jemalloc and without LTO. The harness is not in the repo.

| Path | Before | After | Change |
|---|---:|---:|---:|
| `cisco_ios` through dfe-receiver | 477,848 | 491,925 | +2.9% |
| `cisco_ios` from Beats | 389,401 | 392,993 | +0.9% |
| `panw` through dfe-receiver | 1,076,245 | 1,094,711 | +1.7% |
| `panw` from Beats | 1,004,290 | 1,008,610 | +0.4% |

## Hot path

What the hot path is built from: SIMD byte search, borrowed values, reused buffers, the release profile and the libraries underneath, plus where the benchmarks live. The parts are in [architecture.md](architecture.md), and how grok runs is [parsers.md](parsers.md).

grippo's `SignatureSet` finds every agentless marker in one pass over the line. It dispatches on the CPU features the build targets in `.cargo/config.toml`:

- `x86_64-unknown-linux-gnu`: `-C target-cpu=x86-64-v3` (AVX2, BMI1 and BMI2, FMA, Haswell and later) with `+pclmulqdq`
- `aarch64-unknown-linux-gnu`: `-C target-cpu=generic` (the NEON baseline), linked with mold
- A build with no `--target`: `-C target-cpu=native`

JSON parsing is not SIMD. simd-json lost to `serde_json` on this workload ([transform.md](transform.md#interfaces)).

Values are borrowed where the types allow it. `event.get_str()` returns an `Option<&str>` into the event. A helper that may or may not change a string, such as `url_decode`, returns an `Option<Cow<'_, str>>`, borrowing unchanged input. Events hold their tree: `Event::from_json` parses each record into an owned `serde_json::Value`.

The service holds one event at a time, and writes every one through one reused scratch buffer.

The release profile in `Cargo.toml` is thin LTO, one codegen unit, `panic = "abort"`, stripped, at `opt-level = 3`. The generated transform crates override it with `opt-level = 1` and 16 codegen units, which leaves the transform benches unchanged, because thin LTO re-optimises that code at the binary's level, and keeps each rustc's memory down. Splitting the modules across crates by package is what keeps each rustc inside a 16 GiB runner.

The benchmarks are Criterion, except `instr`, which counts instructions under Gungraun, and `allocations`, which counts allocations with its own allocator and prints a report. Run one with `cargo bench -p <crate> --bench <name>`.

| Crate | Benches |
|---|---|
| root | `detect.rs`, `envelope.rs`, `original.rs`, `instr` (above) |
| `dfe-core` | `codec.rs`, `date_formats.rs`, `event.rs`, `hashing.rs` |
| `dfe-runtime` | `convert.rs`, `geoip.rs`, `grok.rs`, `json_parse.rs` |
| `dfe-transforms` | `transforms.rs`, `allocations.rs` |

## Key dependencies

The libraries the hot path is built on. `Cargo.toml` has the version ranges and the reason for each bound, and this is the map of which crate does what.

<details><summary>Each library the hot path is built on, and what it does</summary>

| Crate | Purpose |
|---|---|
| `serde` / `serde_json` | Both JSON paths. `preserve_order` keeps key order |
| `simd-json` | Dev-only in `dfe-runtime`, for the bench that demoted it |
| `scalo` | The service's runtime, listed below |
| `memchr` | SIMD byte search (`src/pipeline.rs`, `src/detect/verify.rs`) |
| `regex` | Painless matchers and patterns grippo's Java dialect rejects |
| `scalo::grippo` | Grok and the parsing functions, listed below |
| `parking_lot` | The batch loop's state lock, listed below |
| `quick_cache` | The GeoIP and User-Agent caches |
| `chrono` | Timestamp handling |
| `maxminddb` | GeoIP lookups, each database read into memory |
| `base64` | Fingerprint and Community ID encoding |
| `sha1`, `sha2` | Fingerprint, Community ID and Painless digests |
| `murmur3` | The fingerprint processor's MurmurHash3 |
| `clap` | The service's command line |
| `tokio` | Async runtime |
| `thiserror` | Error types in `dfe-core` and the service's `src/error.rs` |
| `tracing` | Logging |
| `criterion` | Benchmarks |

</details>

- `scalo` supplies config, logging, metrics, Kafka and gRPC transport, deployment, memory guard, scaling and DLQ. Its `yaml` support parses the config on serde-saphyr.
- `cached_regex!` compiles a pipeline's pattern on grippo's Java dialect, then on `regex` where that dialect rejects it. A pattern written here for Rust starts at `regex`, and grippo's backtracking engine takes what `regex` rejects by design, lookaround and backreferences.
- `scalo::grippo` also has `gsub`'s Java regex reading, `cached_regex!`'s Java dialect, `convert`, `urldecode`, the CSV parser, `registered_domain` on the compiled-in Public Suffix List, grok with its stock pattern library, the agentless marker scan (`src/detect/`) and the syslog tables.
- The service transforms one block at a time on one thread, so nothing contends for the locks `quick_cache` takes per event. The batch loop takes its own lock once a block.
- Painless's `sha1()` and `sha256()` return lower-case hex.
- The bench for `simd-json` is `crates/dfe-runtime/benches/json_parse.rs`.
