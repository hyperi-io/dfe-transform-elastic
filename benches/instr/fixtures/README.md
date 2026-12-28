# benches/instr fixtures

The inputs of the `instr` bench: Beats events for the transform (`w1`) and User-Agent strings for their parser (`w2`).

| File | What it holds |
|---|---|
| `w1/events.ndjson` | 3 Beats events, one a line: each wraps one line of `tests/fixtures/synthetic/cisco_ios/ios-syslog-header.log` as `message`, with the `preserve_original_event` tag. Every value in them is invented, with addresses from the documentation ranges. |
| `w2/user_agents.txt` | User-Agent strings, one a line: a desktop browser, a phone browser, curl and a value naming no client. The miss arm numbers them so no two are the same. |

The `w1` copy, parse and transform arms commit the bytes of the input and the emitted count, which follow from the fixture alone. The `w2` copy arm commits the bytes of its strings and their line feeds. Its parse arms commit the bytes of the names, versions and devices read. The `w1` serialise arm commits the length of the transformed payloads, which has no reference output in this repo: Elastic's expected documents live in the private dev repository and never come back here. Its value was read off the transform and checked field by field against the Cisco IOS pipeline's rules, and a change to the transform that moves it fails the digest test.
