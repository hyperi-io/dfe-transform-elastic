# Parsers and processors

Grok runs on grippo's grok parser, which reads each pattern as Elasticsearch's joni does. This page covers that, every ingest processor the transforms use, and how far the Painless matchers reach. The step these run in is [Transform](transform.md), and the libraries are [performance.md](performance.md).

`cached_grok!` and `cached_grok_mapped!` build one parser per pattern, once per process, in grippo's Oniguruma dialect. `^` and `$` anchor to lines, the pipeline's `(?m)` lets `.` cross a newline, `\<` is the bracket itself and `$` holds before a final line terminator. grippo lowers a pattern to native steps where it can, runs the rest on its regex, and takes lookaround and backreferences to its backtracking engine.

Pattern names come from grippo's stock library. One is an alias in `grok_cache`: `SYSLOG5424PRI` takes up to five digits with any leading zero and writes a number, where grippo writes text. A name neither defines expands to `.+?`, and `grok_pattern_coverage` counts it. A raw `(?P<a_b>...)` group the generator inlined maps back to its dotted path through the pairs `cached_grok_mapped!` carries.

A processor's pattern list is searched one pattern at a time. The match that starts earliest wins and list order breaks a tie, as one alternation does in Elasticsearch. A pattern whose compiled form weighs over 32 MiB (`MAX_WEIGHT`) matches nothing (one with lookaround or a backreference isn't weighed), and the log says so once: `grok pattern is over the limit; it will match nothing`. A destination captured twice collects a list. Count the sites from the generated tree (`cached_grok!` and `cached_grok_mapped!`) rather than from a figure written here.

## Processor taxonomy

<details><summary>Every processor the transforms use, its weight and the generated code</summary>

| Processor | Weight | Code pattern |
|---|---|---|
| `set`, `append`, `remove`, `rename` | Simple | `event.set`, `event.append`, `event.remove`, `event.rename` |
| `uppercase`, `lowercase`, `trim` | Simple | Read the string, write it back changed |
| `convert` | Simple | `convert_value`, to the types listed below |
| `drop` | Simple | Returns `TransformResult::Drop` |
| `split` | Simple | Splits into an array, `cached_regex!` separators |
| `join` | Simple | `join_values(value, sep)`, `None` on a non-array |
| `uri_parts` | Simple | Scheme, host, port, path and query components |
| `dot_expander` | Simple | `dot_expand(event, path, field)` |
| `fail` | Simple | Returns a `TransformError` with the message |
| `terminate` | Simple | Stops the pipeline and keeps the document |
| `urldecode` | Simple | `url_decode`, read as Java's `URLDecoder` |
| `sort` | Simple | `sort_values`, an error on anything with no natural order |
| `html_strip` | Simple | `html_strip` |
| `grok` | Medium | `cached_grok!` per site, `extract_first_match` for lists |
| `dissect` | Medium | Tokenizer-based split |
| `json` | Medium | `codegen_api::parse_json_str`, on `serde_json` |
| `kv` | Medium | Key-value split with configurable delimiters |
| `csv` | Medium | `cached_csv!`, on grippo's CSV parser |
| `foreach` | Medium | Inner processor per `_ingest._value`, list rebuilt |
| `date` | Medium | `parse_date_out` against the formats the processor names |
| `gsub` | Medium | `gsub_field`, the pattern read as Java's regex |
| `script` (Painless) | Complex | A matched runner, or counted and skipped. See below |
| `geoip` | Complex | `enrichment::geoip` |
| `user_agent` | Complex | `enrichment::user_agent` |
| `community_id` | Complex | `enrichment::community_id` |
| `registered_domain` | Complex | `codegen_api::registered_domain_lookup` |
| `network_direction` | Complex | CIDR-based internal and external classification |
| `fingerprint` | Complex | `fingerprint_default` or `fingerprint_with` |
| `pipeline` (nested) | Complex | Inlined into the caller, not a call |

</details>

- `convert_value` converts to string, integer, long, float, double, boolean or ip.
- `split` and `gsub` patterns read as Java's regex reads them, on grippo's strmatch.
- `url_decode` is grippo's `percent::decode` read as `URLDecoder`: `+` is a space and bytes that aren't UTF-8 become U+FFFD.
- `grok` builds one grippo grok parser per call site, and `extract_first_match` runs a pattern list. `csv` takes the processor's separator and quote.
- `foreach` binds each element to `_ingest._value`, runs the inner processor and rebuilds the list.
- `registered_domain` is grippo's `domain::split` against Mozilla's Public Suffix List.
- `fingerprint_default` is SHA-1, base64, with a NUL before each value. `fingerprint_with` takes a `salt` and SHA-256, SHA-512 or MurmurHash3, and any other method fails.
- `rg -l "Begin nested pipeline"` lists the modules with a nested `pipeline`.

Not implemented, and used by no shipped pipeline: `bytes`, `cef`, `date_index_name`, `enrich`, `geo_grid`, `inference`, `redact`, `reroute` and `set_security_user`.

## Painless coverage

A script the runtime can't execute is skipped rather than failing the event, so the skips are counted, or they would look like a script that did nothing. `painless_exec_plan` lives in `crates/dfe-painless/src/plan.rs`, and generated code reaches it through the runtime prelude. Each call site's `PainlessPlan` resolves a hand-written runner from `crates/dfe-painless/src/bespoke/` first, then the params patterns in `params.rs`, then the `known_patterns` ladder in `common.rs`, and the outcome is recorded through `crates/dfe-painless/src/stats.rs`. The service exports the outcome as `painless_handled_total` and `painless_unhandled_total`.

A generated call site holds no script. The generator resolves the dispatch and emits `compiled_painless!` with the script's hash and that plan as JSON. The runtime looks bespoke runners up by the hash, and the counters key each script by it. The generator stops on a script nothing runs, unless its list of known ones names it.

`crates/dfe-transforms/tests/painless_binding.rs` reads every plan out of the generated tree and asks what it binds to, which says a script is claimed but not that the runner writes anything. The two counters say what ran on live traffic. A pattern can match a script statically and decline at run time, which reads as covered everywhere except those counters.
