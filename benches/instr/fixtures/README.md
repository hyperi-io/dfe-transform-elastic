# benches/instr fixtures

The events the `instr` bench feeds the transform.

| File | What it holds |
|---|---|
| `w1/events.ndjson` | 3 Beats events, one a line: each wraps one line of `tests/fixtures/synthetic/cisco_ios/ios-syslog-header.log` as `message`, with the `preserve_original_event` tag. Every value in them is invented, with addresses from the documentation ranges. |

The copy, parse and transform arms commit the bytes of the input and the emitted count, which follow from the fixture alone. The serialise arm commits the length of the transformed payloads, which has no reference output in this repo: Elastic's expected documents live in the private dev repository and never come back here. Its value was read off the transform and checked field by field against the Cisco IOS pipeline's rules, and a change to the transform that moves it fails the digest test.
