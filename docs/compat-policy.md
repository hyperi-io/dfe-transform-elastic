# compat policy -- what counts as a difference

`tests/compare-policy.yaml` is the one definition of which differences between our output and Elasticsearch's are defects. The comparison harness reads it through `crates/dfe-runtime/src/testutil/policy.rs`. The known limits are in [compat.md](compat.md), and what parity means is [parity.md](parity.md).

Byte equality is not the goal. Every rule has a `why:` that says why the difference is not a defect, because adding a rule hides that difference from every run. The section a rule lands in states a claim, and that claim decides what follows:

- `nondeterministic` -- The value varies run to run and says nothing. Removed before comparison, never compared.
- `not_emitted` -- Elastic or Beats plumbing DFE doesn't produce. Never a defect.
- `known_different` -- Both sides produce it, differently. Debt. Each entry should go, and the count should fall.
- `corrected` -- Elasticsearch is wrong and we are right. Permanent. Matching the bug would have scored better.
- `unordered` -- The field's value is a set. The same members in another order are equal.

`known_different` and `corrected` read alike and mean opposite things. The test is whether the difference is ours to close. An array not listed in `unordered` is compared in order.

Scope a rule to its source, or it blinds every other one. A rule with `sources: [name, ...]` holds for those sources alone. Leave `sources` off where the reason is a fact about the field itself: `event.ingested` is write time everywhere.

An unscoped quirk is the expensive mistake. `event.kind` and `error.message` were once excluded everywhere for one source's date failure, so a transform emitting `pipeline_error` for any other source didn't register as a difference. `unordered` is never scoped, because a set is a fact about the field.

`policy.rs` honours `sources` and chains the four rule sections into one skip set, so a skipped path is not compared whichever section it came from. A comparison that doesn't know its source can't honour scoping, so every scoped rule applies to it.

`elastic_wrote` on a rule limits it to the events where Elastic's value starts with that text, or where it wrote none if the text is empty. In a list it names one member and the rest must match. A rule like this fails the corpus if no event needs it. `@timestamp` uses it. Elastic stamps the capture's own clock where a payload has no time, leaves the field out where its date parser fails on a time we read, and reads AEST in January as Sydney's summer time. Every other `@timestamp` is compared, and an event that leaves without one is a defect.

## Correct beats bug-compatible

Elasticsearch's output is the reference for what a pipeline means, not a specification of what it does in every case. Where its output is wrong, we emit the right value and record the divergence in `corrected` rather than reproduce the bug.

Elasticsearch 9.2.2 multiplies milliseconds into a 32-bit int, so azure's 2,826 ms duration becomes `event.duration: -1468967296` where the correct value is 2,826,000,000. symantec_endpoint_security has events with a non-JSON `event.original`, so both engines fail the same `json` processor and report it in different words: the failure agrees and the wording differs. Both rules name the bug in their `why:`, so the difference is left out of the score and stays visible to anyone reading the file.

### A script's own bugs

A pipeline that never does what it is written to do gets the same treatment. cisco_asa has a step that decodes FTD security events (ids 430001 to 430005), but its condition tests a field nothing writes, so Elasticsearch drops `message` with the pairs still in it. Ours decodes them into `source.ip`, `event.action` and `cisco.asa.security`. jamf_protect names the address type of a screen sharing session as it ends, but its script reads a path no event has. Ours reads the path the event uses.

A Sysmon QWORD comes as two 32-bit halves. The pipeline shifts the high half by 8 bits, so `QWORD (0x00000001-0x00000002)` gives 258. Ours gives 4294967298.

A setting that hides a value hides all of it. With github_secret_scanning's `hide_secret` set, Elasticsearch keeps the leaked secret's first and last two characters, all of a four-character one, and the whole alert in `event.original`. Ours stores `XXXXXXXX` and drops `event.original`. An alert that repeats the secret in another field keeps it there. Elasticsearch quotes an alert that isn't valid JSON in `error.message`. Ours doesn't.

### Event times

A log line's time is read the way its sender meant it:

- A date with no year takes the latest year that puts it no more than a day ahead of the clock. Elasticsearch writes the current year, so a line from 31 December read on 1 January lands a year ahead.
- A zone abbreviation is one offset all year, so `CST` is -06:00 in July too. The zone an operator configures keeps Java's meaning.
- cisco_ios and postgresql can't tell which zone `IST` or `SST` means. An abbreviation like that, or one nobody knows, leaves the line's time unread and names the zone in `error.message`. A `@timestamp` the shipper sent stays. `tz_map` settles it.

The same rule holds for parsing. A grok pattern, dissect or date format reads what the pipeline means, and a test pins the correct reading. A grok alias in `crates/dfe-runtime/src/grok_cache.rs` exists only because the pipeline reads a capture as a number and grippo's library writes text, and `every_alias_holds_to_its_reason` checks each one against grippo. No alias copies a parsing bug. Elasticsearch's `SYSLOG5424SD` ends structured data at the first `]`, so `[a m="foo\] bar"] message` gives `[a m="foo\]`. Ours honours the escape and gives `[a m="foo\] bar"]`.
