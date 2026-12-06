// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! The free functions the transform modules call.
//!
//! One flat namespace, re-exported through [`crate::prelude`], so a transform
//! reads as a sequence of processor calls. They wrap the enrichment modules,
//! or stub what needs configuration this build may not have (`GeoIP`
//! databases, a Painless interpreter).

use std::sync::LazyLock;

use scalo::grippo::convert::{self, Width};
use scalo::grippo::domain::{self, Case, SuffixKind};
use scalo::grippo::uri::percent;
use serde_json::{Map, Value};

use crate::enrichment::user_agent;
use crate::error::Result;
use crate::event::Event;

/// Result from a registered domain lookup.
pub struct RegisteredDomainResult {
    /// Absent when the name is ITSELF a public suffix -- `com` has a top-level
    /// domain and nothing registered under it.
    pub registered_domain: Option<String>,
    pub top_level_domain: String,
    pub subdomain: Option<String>,
}

/// Look up `GeoIP` data for an IP address.
///
/// Returns a flat map of field names to values (e.g., "`country_iso_code`" -> "AU").
/// Uses the global auto-initialised enricher (auto-detects MMDB files).
///
/// The map is SHARED with the cache rather than copied out of it, so a call
/// site reads through it and never mutates it.
pub fn geoip_lookup(db_name: &str, ip: &str) -> Result<crate::enrichment::geoip_cache::Fields> {
    Ok(crate::enrichment::geoip_global::geoip_lookup(db_name, ip))
}

/// Parse a User-Agent string into structured components.
pub fn parse_user_agent(ua: &str) -> Result<user_agent::UserAgentResult> {
    Ok(user_agent::parse(ua))
}

/// Compute a Community ID v1 hash for network flow identification.
pub fn community_id_v1(
    src_ip: &str,
    dst_ip: &str,
    src_port: u16,
    dst_port: u16,
    protocol: &str,
) -> std::result::Result<String, String> {
    crate::enrichment::community_id::community_id_v1(
        src_ip, dst_ip, src_port, dst_port, protocol, 0,
    )
}

/// Split a fully qualified domain name into its registered parts.
///
/// An ICANN suffix is honoured whole, which is the only way `211.52.31.172
/// .in-addr.arpa` registers `172.in-addr.arpa` rather than the last two labels.
///
/// A PRIVATE entry of THREE labels or more is the registered domain itself, so
/// `ec2-instance-connect.us-east-1.amazonaws.com` registers
/// `us-east-1.amazonaws.com` under `amazonaws.com`. Any other private entry
/// splits at the name's last label, as does a name that is a private entry
/// itself.
///
/// A name that is an ICANN suffix itself, `com` or `co.uk`, has that suffix as
/// its top-level domain and nothing registered, which is what Elasticsearch
/// writes. A name ending in a dot gets NOTHING, as it does there.
///
/// An unlisted top-level domain gets NOTHING. Elasticsearch's processor is a
/// list lookup and a name off the list has no answer, so `domain.tld` has no
/// registered domain -- which is what the list is a dependency for.
///
/// The list is lowercase and the lookup is case-INSENSITIVE, so a DNS query
/// name arrives as `B.ROOT-SERVERS.NET` and registers `root-servers.net`.
/// Matching the bytes as they came found no suffix at all and wrote nothing.
///
/// The SUBDOMAIN is cut from the name as it arrived, though, so an uppercase
/// name gets none: the registered domain came off the lowercase list and does
/// not end the original text. `B.ROOT-SERVERS.NET` registers with no
/// subdomain, which is what Elasticsearch writes.
pub fn registered_domain_lookup(name: &str) -> Option<RegisteredDomainResult> {
    if name.ends_with('.') {
        return None;
    }
    let split = domain::split(name, Case::Fold)?;
    let suffix = split.suffix.to_ascii_lowercase();
    let (registered, top_level) = match (split.kind, split.registrable) {
        (SuffixKind::Icann, Some(registrable)) => (registrable.to_ascii_lowercase(), suffix),
        (SuffixKind::Icann, None) => {
            return Some(RegisteredDomainResult {
                registered_domain: None,
                top_level_domain: suffix,
                subdomain: None,
            });
        }
        (SuffixKind::Private, Some(_)) if suffix.matches('.').count() >= 2 => {
            let top_level = suffix.split_once('.')?.1.to_string();
            (suffix, top_level)
        }
        (SuffixKind::Private, _) => {
            let lowered = name.to_ascii_lowercase();
            let (head, last) = lowered.rsplit_once('.')?;
            let label = head.rsplit_once('.').map_or(head, |(_, label)| label);
            if label.is_empty() {
                return None;
            }
            (format!("{label}.{last}"), last.to_string())
        }
        _ => return None,
    };
    Some(RegisteredDomainResult {
        subdomain: subdomain_of(name, &registered),
        registered_domain: Some(registered),
        top_level_domain: top_level,
    })
}

/// What precedes the registered domain in the name AS IT ARRIVED.
///
/// Elasticsearch cuts the subdomain out of the original text, and the
/// registered domain came off a lowercase list, so a name that does not end
/// with it -- an uppercase DNS query, say -- gets no subdomain at all.
fn subdomain_of(domain: &str, registered: &str) -> Option<String> {
    domain
        .strip_suffix(registered)
        .and_then(|rest| rest.strip_suffix('.'))
        .filter(|rest| !rest.is_empty())
        .map(str::to_string)
}

// The unplanned script path reads only the Painless matchers and their
// counters, so it lives beside the planned one in `dfe-painless`. Re-exported
// here because the generated call sites and the prelude name it through this
// module.
pub use dfe_painless::plan::{painless_exec, painless_exec_params};

/// Run one processor over every element of an array field, the way Elastic's
/// `foreach` does: each element is exposed at `_ingest._value` for the body,
/// then collected back into the field.
///
/// The array is TAKEN, not cloned -- every element moves through
/// `_ingest._value` and back without an allocation, where the old inline
/// loop copied the whole array up front. The body only ever touches
/// `_ingest._value`; a generated body that names the field itself stays on
/// the cloning inline form, which the generator decides.
///
/// A body that fails part-way leaves what Elastic's shared-reference
/// iteration leaves: the processed prefix with its mutations, the failing
/// element -- still exposed at `_ingest._value`, as the inline loop left it
/// -- and the untouched rest, all back in the field.
///
/// # Errors
///
/// Whatever the body returned, after the field is restored.
pub fn foreach_array<F>(event: &mut Event, field: &str, mut body: F) -> Result<()>
where
    F: FnMut(&mut Event) -> Result<()>,
{
    let Some(items) = event.take_array(field) else {
        // A MAP is a foreach too: Elastic walks its entries, exposing the key
        // at `_ingest._key` and the value at `_ingest._value`, and rebuilds it
        // from whatever the body left in each. mimecast's attachment hashes
        // are a map, and skipping it lost every one of them.
        if event.get(field).is_some_and(Value::is_object) {
            return foreach_map(event, field, body);
        }
        return Ok(());
    };

    // A NESTED foreach borrows the same `_ingest._value` slot, so the
    // enclosing element is saved and put back afterwards -- Elasticsearch's
    // own processor restores the previous scope the same way. Without this
    // the inner loop replaced the outer's element and then wrote back INTO
    // the replacement.
    let enclosing = event.get("_ingest._value").cloned();

    // Probe the `_ingest._value` slot before consuming anything: the one way
    // the per-element set can fail is `_ingest` sitting there as a scalar,
    // and failing NOW lets the array go back untouched.
    if let Err(error) = event.set("_ingest._value", Value::Null) {
        event.set(field, Value::Array(items))?;
        return Err(error);
    }

    let mut out: Vec<Value> = Vec::with_capacity(items.len());
    let mut rest = items.into_iter();
    while let Some(item) = rest.next() {
        // Cannot fail: the probe above proved the path writable.
        event.set("_ingest._value", item)?;
        if let Err(error) = body(event) {
            // A nested loop puts its enclosing element back first, because the
            // field lives inside it. A top-level one leaves the failing element
            // exposed, as Elasticsearch does.
            let failed = match &enclosing {
                Some(previous) => {
                    let failed = event.remove("_ingest._value");
                    event.set("_ingest._value", previous.clone())?;
                    failed
                }
                None => event.get("_ingest._value").cloned(),
            };
            out.extend(failed);
            out.extend(rest);
            event.set(field, Value::Array(out))?;
            return Err(error);
        }
        out.push(event.remove("_ingest._value").unwrap_or(Value::Null));
    }

    // Restore BEFORE the write-back: a nested loop's field lives inside the
    // restored element.
    if let Some(previous) = enclosing {
        event.set("_ingest._value", previous)?;
    } else {
        // Only this loop's own key goes, the way [`foreach_map`] drops only
        // its own: `_ingest` also carries `_grok_match_index`, which a later
        // processor BRANCHES on.
        event.remove("_ingest._value");
        if event
            .get_object("_ingest")
            .is_some_and(serde_json::Map::is_empty)
        {
            event.remove("_ingest");
        }
    }
    event.set(field, Value::Array(out))?;
    Ok(())
}

/// [`foreach_array`] over a MAP: each entry's key and value are exposed, and
/// the map is rebuilt from what the body leaves in them.
///
/// A body that renames `_ingest._key` moves the entry, which is what
/// Elasticsearch's own processor does with the pair it puts back.
fn foreach_map<F>(event: &mut Event, field: &str, mut body: F) -> Result<()>
where
    F: FnMut(&mut Event) -> Result<()>,
{
    let Some(Value::Object(entries)) = event.get(field).cloned() else {
        return Ok(());
    };
    let enclosing_key = event.get("_ingest._key").cloned();
    let enclosing_value = event.get("_ingest._value").cloned();

    let mut out = serde_json::Map::with_capacity(entries.len());
    for (key, value) in entries {
        event.set("_ingest._key", Value::String(key))?;
        event.set("_ingest._value", value)?;
        if let Err(error) = body(event) {
            // As in [`foreach_array`]: a nested loop's enclosing scope goes
            // back, a top-level one leaves the failing entry exposed.
            if enclosing_key.is_some() || enclosing_value.is_some() {
                restore_scope(event, enclosing_key, enclosing_value)?;
            }
            return Err(error);
        }
        let Some(Value::String(key)) = event.remove("_ingest._key") else {
            continue;
        };
        out.insert(key, event.remove("_ingest._value").unwrap_or(Value::Null));
    }

    restore_scope(event, enclosing_key, enclosing_value)?;
    event.set(field, Value::Object(out))?;
    Ok(())
}

/// Put back the `_ingest._key` and `_ingest._value` an enclosing loop had,
/// dropping `_ingest` if nothing else is left in it.
fn restore_scope(event: &mut Event, key: Option<Value>, value: Option<Value>) -> Result<()> {
    for (path, previous) in [("_ingest._key", key), ("_ingest._value", value)] {
        match previous {
            Some(value) => event.set(path, value)?,
            None => {
                event.remove(path);
            }
        }
    }
    if event
        .get_object("_ingest")
        .is_some_and(serde_json::Map::is_empty)
    {
        event.remove("_ingest");
    }
    Ok(())
}

/// What a `json` processor gets when it reads `field`, resolved the way
/// Elasticsearch resolves it.
///
/// Elasticsearch reads the field as an `Object` and coerces it with
/// `toString()` before handing the text to Jackson, so what is STORED there
/// decides the outcome, and only a string is the ordinary case:
///
/// - a string is the text itself, parsed;
/// - a number, a boolean and null each render as exactly their own JSON
///   spelling, so the parse hands the same value straight back. Returned here
///   without the round trip, which is the identical value and no allocation;
/// - an OBJECT or an ARRAY renders through Java's `Map.toString` /
///   `List.toString` -- `{k=v, k2=v2}`, unquoted -- which is not JSON, so
///   Jackson throws and the processor FAILS. We decline it rather than
///   reproduce that text: the failure is the part parity rests on, and the
///   wording is the runtime's own.
///
/// Declining is the whole point of this function. Reading the field with
/// `get_string` answered `None` for a container and took the absent branch, so
/// every generated `json` call site returned `Ok(())` on an object with no
/// parse, no error, no counter and no `on_failure` -- silent data loss with
/// nothing left behind to find it by. `atlassian_cloud` is the worked case: its
/// `message` is an object, the pipeline renames it onto `event.original`, and
/// Elasticsearch fails the `json` processor and emits `error.message` where we
/// ran clean through.
///
/// `Ok(None)` is an ABSENT field. Elasticsearch throws there too, and we
/// deliberately do not -- treating "nothing to read" as a failure would fire
/// `on_failure` under every call site in the tree at once.
fn json_processor_value(event: &Event, field: &str) -> std::result::Result<Option<Value>, String> {
    match event.get(field) {
        None => Ok(None),
        // Text holding no token at all is NULL, not a failure: Elastic's
        // processor reads the first token and leaves the value unset when
        // there is none.
        Some(Value::String(text)) if text.trim().is_empty() => Ok(Some(Value::Null)),
        Some(Value::String(text)) => parse_json_str(text).map(Some),
        Some(scalar @ (Value::Number(_) | Value::Bool(_) | Value::Null)) => {
            Ok(Some(scalar.clone()))
        }
        Some(Value::Object(_)) => {
            Err("failed to parse JSON: the field holds an object, not JSON text".to_string())
        }
        Some(Value::Array(_)) => {
            Err("failed to parse JSON: the field holds an array, not JSON text".to_string())
        }
    }
}

/// Parse one field's JSON string into `target`, the way Elastic's `json`
/// processor does.
///
/// An absent field is a no-op, exactly as the old inline `if let` was; a
/// present one that will not parse is the processor's failure, worded the
/// same way the inline `serde_json` block worded it so `on_failure` output
/// does not shift. `json_processor_value` carries what "will not parse"
/// covers, containers included.
///
/// # Errors
///
/// Returns [`crate::TransformError::ParseError`] naming the FIELD when the
/// text is not JSON or the field holds a container, or whatever `set` returns
/// for an unwritable target.
pub fn parse_json_field(event: &mut Event, field: &str, target: &str) -> Result<()> {
    let fail = |message: String| crate::TransformError::ParseError {
        path: field.into(),
        message,
    };
    let Some(parsed) = json_processor_value(event, field).map_err(fail)? else {
        return Ok(());
    };
    event.set(target, parsed)?;
    Ok(())
}

/// Set a value at a path whose NAME is a mustache template.
///
/// A `set` inside a `foreach` names its target through `_ingest._value`, so the
/// path is only known per iteration. Writing the template literally produced a
/// field actually called `{{{_ingest._value.Name}}}`, and cyberarkpas routes
/// its whole `event.category`/`user.name` fan-out through one of these.
///
/// # Errors
///
/// Propagates whatever [`Event::set`] returns for the rendered path.
pub fn set_templated(event: &mut Event, template: &str, value: Value) -> Result<()> {
    let path = render_path(event, template);
    // An unresolved template names no field, and Elasticsearch's own `set`
    // skips rather than creating one under the empty name.
    if path.is_empty() {
        return Ok(());
    }
    event.set(&path, value)
}

/// Remove the field at a path whose NAME is a mustache template.
///
/// The mirror of [`set_templated`], and needed for the same reason: a `remove`
/// inside a `foreach` names its target through `_ingest._value`. sonicwall
/// defers every source key it has mapped into `_temp_.removes` and drops them
/// in one pass, and passing the template through literally removed nothing --
/// leaving the whole `sonicwall.firewall.*` block behind as extra fields.
pub fn remove_templated(event: &mut Event, template: &str) {
    let path = render_path(event, template);
    // An unresolved template names no field, so there is nothing to remove.
    if path.is_empty() {
        return;
    }
    event.remove(&path);
}

/// Append a value to the list at a path whose NAME is a mustache template.
///
/// The third of the family, and needed for the same reason as the other two:
/// `ti_abusech_malwarebazaar` hangs every code-signing hash off
/// `threat.indicator.file.hash.{{{ _ingest._value.thumbprint_algorithm }}}`, so
/// the algorithm names the field and only the iteration knows it. Appending to
/// the template produced one field whose name was the mustache text.
///
/// # Errors
///
/// Propagates whatever [`Event::append`] returns for the rendered path.
pub fn append_templated(
    event: &mut Event,
    template: &str,
    value: Value,
    unique: bool,
) -> Result<()> {
    let path = render_path(event, template);
    // An unresolved template names no field, so there is nothing to append to.
    if path.is_empty() {
        return Ok(());
    }
    if unique {
        event.append_unique(&path, value)
    } else {
        event.append(&path, value)
    }
}

/// Substitute every `{{expr}}` / `{{{expr}}}` with the event's value for it.
fn render_path(event: &Event, template: &str) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some((head, tail)) = rest.split_once("{{") {
        out.push_str(head);
        let tail = tail.trim_start_matches('{');
        let Some((expr, after)) = tail.split_once("}}") else {
            out.push_str(tail);
            return out;
        };
        out.push_str(
            &event
                .get(expr.trim())
                .map_or_else(String::new, crate::painless_helpers::template_to_string),
        );
        rest = after.trim_start_matches('}');
    }
    out.push_str(rest);
    out
}

/// Parse a JSON field and add its members to the document ROOT.
///
/// Elastic's `add_to_root`. The parsed value must be an object -- anything
/// else throws, which is what hands the document to `on_failure`. `merge`
/// recursively merges an incoming object into an existing one of the same
/// name and throws where either side is not an object; `replace`, the
/// default, overwrites whatever was there.
///
/// Kibana's ECS log line is the whole reason: the message IS the document,
/// and without this its four packages parse nothing at all.
///
/// # Errors
///
/// Returns a `ParseError` naming the field when the text is not JSON, when the
/// field holds a container rather than text (see `json_processor_value`), or
/// when what parses is not an object.
pub fn parse_json_field_to_root(event: &mut Event, field: &str, merge: bool) -> Result<()> {
    let fail = |message: String| crate::TransformError::ParseError {
        path: field.into(),
        message,
    };
    let Some(parsed) = json_processor_value(event, field).map_err(fail)? else {
        return Ok(());
    };
    let Value::Object(members) = parsed else {
        return Err(fail(
            "cannot add non-object root to the document".to_string(),
        ));
    };

    let Some(root) = event.as_value_mut().as_object_mut() else {
        return Err(fail("the document is not an object".to_string()));
    };
    for (key, value) in members {
        match (merge.then(|| root.get_mut(&key)).flatten(), value) {
            (Some(Value::Object(held)), Value::Object(incoming)) => {
                merge_object(held, incoming);
            }
            // Anything that is not two objects: the incoming value WINS, which
            // is what `add_to_root_conflict_strategy: merge` does -- it recurses
            // only where both sides are maps and returns the incoming otherwise.
            // Raising here would abandon the loop and lose every later key.
            (_, incoming) => {
                root.insert(key, incoming);
            }
        }
    }
    Ok(())
}

/// Merge `incoming` into `held`, recursing where both sides hold an object.
fn merge_object(held: &mut Map<String, Value>, incoming: Map<String, Value>) {
    for (key, value) in incoming {
        match (held.get_mut(&key), value) {
            (Some(Value::Object(nested)), Value::Object(value)) => merge_object(nested, value),
            (_, value) => {
                held.insert(key, value);
            }
        }
    }
}

/// Parse a JSON string into the document's own value type.
///
/// `serde_json`, not simd-json. simd-json is faster at building ITS tape;
/// getting a `serde_json::Value` out of it goes tape -> serde deserializer ->
/// `Value`, which is strictly more work than `serde_json` parsing straight
/// into the same tree, and the map here is an `IndexMap` because
/// `preserve_order` is not optional for parity. Measured in
/// `benches/json_parse.rs`: 6.7 vs 8.9 microseconds on an okta document and
/// 115 vs 271 nanoseconds on a small one, with half the allocations.
///
/// # Errors
///
/// Returns the parser's message, prefixed the way the generated modules
/// always worded it.
pub fn parse_json_str(text: &str) -> std::result::Result<Value, String> {
    serde_json::from_str::<Value>(text).map_err(|e| format!("failed to parse JSON: {e}"))
}

/// Two `ctx` paths compared inside an ingest `if` condition.
///
/// A conditional gets a read-only VIEW of the document, and every read of a
/// nested map or list builds a fresh wrapper that does not implement `equals`,
/// so two containers never compare equal there however identical their
/// contents. Absent and explicitly null are the same value to Painless, and
/// two of those DO compare equal.
///
/// gcp's firewall pipeline rests on it: it asks whether the source and
/// destination instances are the same to call the traffic internal, and by
/// then `vm_name` has been renamed onto `source.domain`, leaving two different
/// VMs holding identical `{project_id, region, zone}` maps.
#[must_use]
pub fn condition_eq(left: Option<&Value>, right: Option<&Value>) -> bool {
    fn present(v: Option<&Value>) -> Option<&Value> {
        v.filter(|v| !v.is_null())
    }
    match (present(left), present(right)) {
        (None, None) => true,
        (Some(a), Some(b))
            if !a.is_object() && !a.is_array() && !b.is_object() && !b.is_array() =>
        {
            a == b
        }
        _ => false,
    }
}

/// Turn keys whose NAME contains dots into the nested objects they describe.
///
/// `path` names the object to work on, empty for the document root, and
/// `field` the key to expand -- `*` for every dotted key it holds. A key that
/// is not there, or holds no dot, is left alone.
///
/// # Errors
///
/// Returns an error if the event refuses a write, or
/// [`crate::TransformError::PathTooDeep`] for a key of more segments than a
/// path may write.
pub fn dot_expand(event: &mut crate::Event, path: &str, field: &str) -> crate::Result<()> {
    // Decided on a BORROW, before anything is cloned. The rebuild below copies
    // the whole container, and for the root that is the entire document -- a
    // deep clone per event, on every source whose pipeline opens with a
    // `dot_expander`, whether or not a single key held a dot.
    let dotted = {
        let members = if path.is_empty() {
            event.as_value().as_object()
        } else {
            event.get(path).and_then(Value::as_object)
        };
        let Some(members) = members else {
            return Ok(());
        };
        members
            .keys()
            .any(|key| key.contains('.') && (field == "*" || key == field))
    };
    if !dotted {
        return Ok(());
    }

    let container = if path.is_empty() {
        event.as_value().clone()
    } else {
        match event.get(path) {
            Some(value) => value.clone(),
            None => return Ok(()),
        }
    };
    let Some(members) = container.as_object() else {
        return Ok(());
    };

    // Rebuilt whole rather than removed and re-set key by key: a dotted key
    // and the nested path that replaces it are spelled the same, so the two
    // operations would race over one name.
    let mut rebuilt = serde_json::Map::new();
    let mut expanded = false;
    for (key, value) in members {
        if key.contains('.') && (field == "*" || key == field) {
            dfe_core::event::check_path_depth(key)?;
            expanded = true;
            let mut node = &mut rebuilt;
            let mut segments = key.split('.').peekable();
            while let Some(segment) = segments.next() {
                if segments.peek().is_none() {
                    node.insert(segment.to_string(), value.clone());
                    break;
                }
                node = node
                    .entry(segment.to_string())
                    .or_insert_with(|| Value::Object(serde_json::Map::new()))
                    .as_object_mut()
                    .ok_or_else(|| crate::TransformError::FieldNotFound { path: key.clone() })?;
            }
        } else if let (Some(Value::Object(into)), Value::Object(from)) =
            (rebuilt.get_mut(key), value)
        {
            // MERGE, never replace. A pipeline expands one dotted key per
            // processor, so by the second call the nested container already
            // exists -- and whether it is reached before or after the dotted
            // key decides everything. zeek writes `id.orig_h` BEFORE
            // `id.orig_p`, so expanding `orig_p` first put a nested `id`
            // AFTER the still-dotted `orig_h`; expanding `orig_h` then built
            // its own `id` and this branch overwrote it a moment later.
            // `source.address` vanished on ~30 of its streams that way, while
            // `id.resp_h` -- which sorts after the nested `id` -- survived.
            for (inner, value) in from {
                into.insert(inner.clone(), value.clone());
            }
        } else {
            rebuilt.insert(key.clone(), value.clone());
        }
    }

    if expanded {
        if path.is_empty() {
            *event.as_value_mut() = Value::Object(rebuilt);
        } else {
            event.set(path, Value::Object(rebuilt))?;
        }
    }
    Ok(())
}

/// Convert a value the way Elastic's `convert` processor does.
///
/// An ARRAY is converted element by element -- "if the field value is an
/// array, all members will be converted" -- where stringifying the array
/// whole gave `"[\"0\"]"` for a list that should have been `["0"]`, and the
/// pipeline's own sentinel pass then had nothing it recognised to remove.
///
/// `kind` is the processor's `type`: `integer`, `long`, `float`, `double`,
/// `string`, `boolean` or `ip`. `auto` picks its type at ingest time and a
/// compiled transform cannot do that, so the generator refuses it and it
/// never reaches here.
///
/// # Errors
///
/// Returns the message Elastic's processor throws with, for the caller to
/// wrap in a `ParseError` naming the field.
pub fn convert_value(value: &Value, kind: &str) -> std::result::Result<Value, String> {
    if let Value::Array(items) = value {
        return items
            .iter()
            .map(|item| convert_value(item, kind))
            .collect::<std::result::Result<Vec<_>, _>>()
            .map(Value::Array);
    }

    let cannot = |target: &str| format!("cannot convert '{value}' to {target}");
    match kind {
        // Elastic throws on `0x-1F` and `0x+1F`, and so does `parse_int`.
        "integer" | "long" => match value {
            Value::String(s) => convert::parse_int(s)
                .map(Value::from)
                .map_err(|_| cannot("integer")),
            Value::Number(n) => {
                if let Some(whole) = n.as_i64() {
                    return Ok(Value::from(whole));
                }
                // `Long.parseLong` THROWS on a magnitude `i64` cannot hold,
                // where an `as` cast saturates and invents a value the engine
                // never wrote. It throws at -2^63 too, which `truncate` takes.
                n.as_f64()
                    .and_then(|real| convert::truncate(real).ok())
                    .filter(|&whole| whole != i64::MIN)
                    .map(Value::from)
                    .ok_or_else(|| cannot("integer"))
            }
            // A BOOLEAN is not a number to this processor. Elastic parses the
            // value's `toString()`, so `false` reaches `Long.parseLong` as the
            // word and throws -- which runs the pipeline's `on_failure`, and
            // ti_abusech's removes the field. Reading it as 0 kept a field
            // Elasticsearch had deleted, on every event of a fixture that was
            // otherwise perfect.
            _ => Err(cannot("integer")),
        },
        // `float` is 32-bit in the convert processor and `double` is the
        // 64-bit one, so a rate converted as `float` keeps only the digits a
        // single carries. The route is the shortest decimal that names the
        // f32; widening the f32 back to binary lands further out than the
        // input was. Text rounds to the f32 once, as `Float.parseFloat` does.
        "float" | "double" => {
            let width = if kind == "float" {
                Width::Single
            } else {
                Width::Double
            };
            match value {
                Value::String(s) => convert::parse_float(s, width)
                    .map(Value::from)
                    .map_err(|_| cannot("float")),
                Value::Number(n) => Ok(Value::from(convert::narrow(
                    n.as_f64().unwrap_or(0.0),
                    width,
                ))),
                // `Float.parseFloat("false")` throws for the same reason the
                // integer arm's does.
                _ => Err(cannot("float")),
            }
        }
        // Elastic's `string` convert is `String.valueOf(Object)`, so a
        // container renders as Java's `{k=v, k=v}` / `[a, b]` and never as its
        // JSON. qualys_was keeps a rendered copy of every finding's result list
        // in exactly that form.
        "string" => Ok(Value::from(crate::painless_helpers::painless_to_string(
            value,
        ))),
        // Elastic accepts only the exact strings, case insensitively, and
        // throws on anything else.
        "boolean" => match value {
            Value::Bool(_) => Ok(value.clone()),
            Value::String(s) => convert::parse_bool(s)
                .map(Value::from)
                .map_err(|_| cannot("boolean")),
            _ => Err(cannot("boolean")),
        },
        "ip" => value
            .as_str()
            .and_then(|s| convert::parse_ip(s).ok())
            .map(|ip| Value::from(ip.text))
            .ok_or_else(|| cannot("IP")),
        other => Err(format!("unknown convert type '{other}'")),
    }
}

/// The bytes Elastic's `fingerprint` processor hashes for one value.
///
/// Every LEAF is preceded by a single NUL and written in the engine's own
/// binary form, little-endian throughout: a string as its UTF-8, an integer as
/// four bytes or eight when it will not fit, a double as eight, a boolean as 1
/// for true and 2 for false, and a null as the delimiter alone. A container
/// writes no marker of its own, so an empty one contributes nothing at all --
/// an empty map and an empty list both hash to the digest of no bytes.
///
/// A map's keys are walked SORTED, each written as a string leaf ahead of its
/// value, which is why two documents holding the same pairs in different order
/// fingerprint alike.
///
/// Read off Elasticsearch 9.2.2 through `_ingest/pipeline/_simulate` rather
/// than from its source: sixteen patterns, four methods and a salt, all
/// reproduced exactly.
fn fingerprint_bytes(value: &Value, out: &mut Vec<u8>) {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&str> = map.keys().map(String::as_str).collect();
            keys.sort_unstable();
            for key in keys {
                out.push(0);
                out.extend_from_slice(key.as_bytes());
                if let Some(nested) = map.get(key) {
                    fingerprint_bytes(nested, out);
                }
            }
            return;
        }
        Value::Array(items) => {
            for item in items {
                fingerprint_bytes(item, out);
            }
            return;
        }
        _ => {}
    }

    out.push(0);
    match value {
        Value::Bool(set) => out.push(if *set { 1 } else { 2 }),
        Value::String(text) => out.extend_from_slice(text.as_bytes()),
        Value::Number(number) => {
            if let Some(whole) = number.as_i64() {
                match i32::try_from(whole) {
                    Ok(narrow) => out.extend_from_slice(&narrow.to_le_bytes()),
                    Err(_) => out.extend_from_slice(&whole.to_le_bytes()),
                }
            } else if let Some(real) = number.as_f64() {
                out.extend_from_slice(&real.to_le_bytes());
            }
        }
        // A null contributes the delimiter and nothing else.
        _ => {}
    }
}

/// The digest Elastic's `fingerprint` processor writes at its defaults.
///
/// Method `SHA-1`, no salt, and the result base64-encoded. `values` arrives in
/// the order the caller's FIELD NAMES sort, because the processor sorts them
/// and never hashes the names themselves.
#[must_use]
pub fn fingerprint_default(values: &[Value]) -> String {
    use sha1::{Digest, Sha1};

    encode_digest(&Sha1::digest(fingerprint_payload(values, "")))
}

/// The digest for a named `method`, with `salt` prepended to the payload.
///
/// The catalogue asks for `SHA-256` in 21 pipelines, `MurmurHash3` in three
/// and `MD5` in one.
///
/// # Errors
///
/// Names a method the runtime cannot produce, which is `MD5` -- no MD5
/// implementation is vendored, and one is not worth hand-rolling for the
/// single pipeline that asks.
pub fn fingerprint_with(
    values: &[Value],
    method: &str,
    salt: &str,
) -> std::result::Result<String, String> {
    use sha1::{Digest, Sha1};
    use sha2::{Sha256, Sha512};

    let payload = fingerprint_payload(values, salt);
    Ok(match method {
        "SHA-1" => encode_digest(&Sha1::digest(&payload)),
        "SHA-256" => encode_digest(&Sha256::digest(&payload)),
        "SHA-512" => encode_digest(&Sha512::digest(&payload)),
        "MurmurHash3" => {
            let (high, low) = murmur3_x64_128(&payload);
            let mut bytes = [0u8; 16];
            bytes[..8].copy_from_slice(&high.to_be_bytes());
            bytes[8..].copy_from_slice(&low.to_be_bytes());
            encode_digest(&bytes)
        }
        other => return Err(format!("unsupported fingerprint method '{other}'")),
    })
}

/// The bytes a fingerprint hashes: the salt, then every value in turn.
fn fingerprint_payload(values: &[Value], salt: &str) -> Vec<u8> {
    let mut payload = salt.as_bytes().to_vec();
    for value in values {
        fingerprint_bytes(value, &mut payload);
    }
    payload
}

fn encode_digest(digest: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(digest)
}

/// `MurmurHash3` x64 128-bit at seed 0, returned as its two halves in the
/// order Elasticsearch writes them.
///
/// Hand-written rather than taken from `murmur3` 0.4.1, which is the only
/// version vendored and does not build on this edition -- it spells `panic!(e)`
/// and `9...15`. The algorithm is fixed and the engine's own digests pin it.
fn murmur3_x64_128(data: &[u8]) -> (u64, u64) {
    const C1: u64 = 0x87c3_7b91_1142_53d5;
    const C2: u64 = 0x4cf5_ad43_2745_937f;

    fn fmix64(mut k: u64) -> u64 {
        k ^= k >> 33;
        k = k.wrapping_mul(0xff51_afd7_ed55_8ccd);
        k ^= k >> 33;
        k = k.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
        k ^= k >> 33;
        k
    }

    let (mut h1, mut h2) = (0u64, 0u64);
    let (blocks, tail) = data.as_chunks::<16>();
    for block in blocks {
        let (first, second) = block.split_at(8);
        let mut k1 = u64::from_le_bytes(first.try_into().unwrap_or_default());
        let mut k2 = u64::from_le_bytes(second.try_into().unwrap_or_default());

        k1 = k1.wrapping_mul(C1).rotate_left(31).wrapping_mul(C2);
        h1 ^= k1;
        h1 = h1.rotate_left(27).wrapping_add(h2);
        h1 = h1.wrapping_mul(5).wrapping_add(0x52dc_e729);

        k2 = k2.wrapping_mul(C2).rotate_left(33).wrapping_mul(C1);
        h2 ^= k2;
        h2 = h2.rotate_left(31).wrapping_add(h1);
        h2 = h2.wrapping_mul(5).wrapping_add(0x3849_5ab5);
    }

    let (mut k1, mut k2) = (0u64, 0u64);
    for (index, byte) in tail.iter().enumerate() {
        if index < 8 {
            k1 |= u64::from(*byte) << (8 * index);
        } else {
            k2 |= u64::from(*byte) << (8 * (index - 8));
        }
    }
    if tail.len() > 8 {
        k2 = k2.wrapping_mul(C2).rotate_left(33).wrapping_mul(C1);
        h2 ^= k2;
    }
    if !tail.is_empty() {
        k1 = k1.wrapping_mul(C1).rotate_left(31).wrapping_mul(C2);
        h1 ^= k1;
    }

    let length = data.len() as u64;
    h1 ^= length;
    h2 ^= length;
    h1 = h1.wrapping_add(h2);
    h2 = h2.wrapping_add(h1);
    h1 = fmix64(h1);
    h2 = fmix64(h2);
    h1 = h1.wrapping_add(h2);
    h2 = h2.wrapping_add(h1);
    (h1, h2)
}

/// Sort an array's elements, the way Elastic's `sort` processor does.
///
/// Elastic sorts by the elements' natural ordering, so the array has to be
/// all-numbers or all-strings; anything mixed throws in Java. Booleans sort
/// false before true, which is Java's `Boolean.compareTo`.
///
/// Returns `None` when the value is not an array, or holds something with no
/// natural ordering -- an object, a nested array, a null, or a mix of kinds.
/// That is the case Elastic throws on, so the caller raises.
#[must_use]
pub fn sort_values(value: &Value, descending: bool) -> Option<Vec<Value>> {
    let items = value.as_array()?;

    let mut sorted = items.clone();
    let all = |f: fn(&Value) -> bool| items.iter().all(f);
    if all(Value::is_string) {
        sorted.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
    } else if all(Value::is_number) {
        sorted.sort_by(|one, two| match (one.as_i64(), two.as_i64()) {
            // Two integers past an `f64`'s 53-bit mantissa compare EQUAL once
            // widened, so distinct ids would tie and keep their input order.
            (Some(one), Some(two)) => one.cmp(&two),
            _ => one
                .as_f64()
                .partial_cmp(&two.as_f64())
                .unwrap_or(std::cmp::Ordering::Equal),
        });
    } else if all(Value::is_boolean) {
        sorted.sort_by_key(Value::as_bool);
    } else if !items.is_empty() {
        return None;
    }

    if descending {
        sorted.reverse();
    }
    Some(sorted)
}

/// Percent-decode a string the way Elastic's `urldecode` processor does.
///
/// The processor calls Java's `URLDecoder.decode(value, "UTF-8")`, which is
/// the `application/x-www-form-urlencoded` reading rather than the RFC 3986
/// one: `+` becomes a SPACE. Zscaler's rule labels arrive that way.
///
/// Returns `None` on a malformed escape -- a `%` without two hex digits after
/// it, `%+5` included -- which is where Java throws and the processor's
/// `on_failure` runs. Bytes that aren't UTF-8 decode to U+FFFD, as Java's do.
/// Borrows when there is nothing to decode.
#[must_use]
pub fn url_decode(text: &str) -> Option<std::borrow::Cow<'_, str>> {
    percent::decode(text, percent::Mode::FORM).ok()
}

/// Join an array's elements into one separated string, the way Elastic's
/// `join` processor does.
///
/// Every element is stringified first: Elastic's join is
/// `map(Object::toString)`, so a list of numbers joins as readily as a list of
/// strings and a NESTED container renders through Java's own `Map.toString` /
/// `List.toString` -- `{k=v}` and `[a, b]`, which is what
/// [`crate::painless_helpers::painless_to_string`] produces. Skipping those
/// dropped an element the engine wrote.
///
/// A null element is the one Elastic does NOT render: `Object::toString`
/// throws on it, so the processor fails and the document takes its
/// `on_failure`. Skipping it here writes a shorter string than Elastic writes
/// nothing at all for, which is the narrower divergence of the two.
///
/// Returns `None` when the value is not an array, which is the case Elastic
/// throws on: writing a joined string for a scalar would invent one.
#[must_use]
pub fn join_values(value: &Value, separator: &str) -> Option<String> {
    let items = value.as_array()?;
    let mut out = String::new();
    // A `first` flag, not `out.is_empty()`: an empty string as the FIRST
    // element leaves `out` empty and would swallow the separator after it.
    let mut first = true;
    for item in items {
        let piece = match item {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.to_string(),
            Value::Bool(b) => b.to_string(),
            Value::Array(_) | Value::Object(_) => crate::painless_helpers::painless_to_string(item),
            Value::Null => continue,
        };
        if !first {
            out.push_str(separator);
        }
        first = false;
        out.push_str(&piece);
    }
    Some(out)
}

/// Close the gap between a delimiter and an opening quote, and nothing else.
///
/// Elasticsearch's CSV processor treats `, "a,b"` as a quoted field; a strict
/// reader treats the space as content, so the field is unquoted and its
/// embedded commas shift every column after it. Trimming the whole field would
/// fix that and also strip whitespace the vendor keeps -- panw's descriptions
/// carry it -- so only the run between a delimiter and a quote is removed.
///
/// Borrows unless there is something to remove.
#[must_use]
pub fn csv_close_quote_gap(line: &str, delimiter: char, quote: char) -> std::borrow::Cow<'_, str> {
    let mut out: Option<String> = None;
    let mut inside = false;
    let mut at_field_start = true;
    let mut chars = line.char_indices().peekable();

    while let Some((index, c)) = chars.next() {
        if c == quote {
            inside = !inside;
            at_field_start = false;
        } else if c == delimiter && !inside {
            at_field_start = true;
        } else if at_field_start && c.is_whitespace() && !inside {
            // Whitespace opening a field: drop it only if a quote follows the
            // whole run, which is what makes the field a quoted one.
            let run: String = std::iter::once(c)
                .chain(std::iter::from_fn(|| {
                    chars.next_if(|(_, n)| n.is_whitespace()).map(|(_, n)| n)
                }))
                .collect();
            if chars.peek().is_some_and(|(_, n)| *n == quote) {
                out.get_or_insert_with(|| line[..index].to_string());
                continue;
            }
            if let Some(kept) = out.as_mut() {
                kept.push_str(&run);
            }
            at_field_start = false;
            continue;
        } else {
            at_field_start = false;
        }
        if let Some(kept) = out.as_mut() {
            kept.push(c);
        }
    }

    out.map_or(std::borrow::Cow::Borrowed(line), std::borrow::Cow::Owned)
}

/// Convert a grok pattern string to a regex pattern string.
///
/// Expands `%{NAME:field}` to named capture groups with type-appropriate
/// sub-patterns, and returns the regex alone -- the capture-name map is what
/// [`grok_to_regex_with_map`] adds, and the capture TYPES what
/// [`grok_to_regex_typed`] adds on top of that.
#[must_use]
pub fn grok_to_regex(pattern: &str) -> String {
    grok_to_regex_with_map(pattern).0
}

/// As [`grok_to_regex`], plus a map of `capture_name` to the original dotted
/// field path.
///
/// A regex capture name cannot contain a dot, so `user.name` is captured as
/// `user_name` and the map is what restores the path a field is set at.
#[must_use]
pub fn grok_to_regex_with_map(
    pattern: &str,
) -> (String, std::collections::HashMap<String, String>) {
    let (regex, field_map, _) = grok_to_regex_typed(pattern);
    (regex, field_map)
}

/// How Elastic types a grok capture, where it types it at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureType {
    Number,
    Boolean,
}

/// As [`grok_to_regex_with_map`], plus the type Elastic gives each capture
/// that names one.
///
/// A `%{NUMBER:bytes:long}` or `%{WORD:flag:boolean}` suffix is a type, not
/// part of the field name, and dropping it leaves every one of them a string.
#[must_use]
pub fn grok_to_regex_typed(
    pattern: &str,
) -> (
    String,
    std::collections::HashMap<String, String>,
    std::collections::HashMap<String, CaptureType>,
) {
    use std::fmt::Write as _;

    let pattern = collapse_redundant_ipv6(pattern);
    let pattern = if has_backreference(&pattern) {
        pattern
    } else {
        std::borrow::Cow::Owned(uncapture(&pattern))
    };
    let pattern: &str = &pattern;
    let mut result = String::with_capacity(pattern.len());
    let mut field_map = std::collections::HashMap::new();
    let mut capture_types = std::collections::HashMap::new();
    // Every group name emitted so far. One ledger for both kinds of capture,
    // because a `%{DATA:process.name}` and a literal `(?P<process_name>)` in
    // the same pattern collide just as surely as two of either.
    let mut used: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut chars = pattern.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '(' && starts_named_group(&chars) {
            // A named group written out in full, either by the vendor or by
            // the generator inlining a pattern definition. Java's engine takes
            // the same name in several alternation branches; Rust's rejects
            // the pattern outright, so each repeat is renamed and pointed at
            // the same destination -- only the branch that matched writes.
            let prefix: String = chars.by_ref().take_while(|c| *c != '<').collect();
            let name: String = chars.by_ref().take_while(|c| *c != '>').collect();
            let safe = unique_group_name(&sanitise_group_name(&name), &mut used);
            field_map.insert(safe.clone(), name);
            let _ = write!(result, "({prefix}<{safe}>");
            continue;
        }
        if c == '%' && chars.peek() == Some(&'{') {
            chars.next(); // consume '{'
            let mut name = String::new();
            let mut field = String::new();
            let mut in_field = false;

            for ch in chars.by_ref() {
                if ch == '}' {
                    break;
                } else if ch == ':' && !in_field {
                    in_field = true;
                } else if in_field {
                    field.push(ch);
                } else {
                    name.push(ch);
                }
            }

            // The library's own groups are never named by a vendor and Elastic's
            // grok never captured them, so they must not cost a slot each.
            let sub_pattern = uncapture(grok_pattern_regex(&name));

            if field.is_empty() {
                // A few builtins carry their own destination, as Elastic's own
                // registry defines them -- used bare, they still capture.
                if let Some((safe, path, inner)) = grok_implicit_capture(&name) {
                    used.insert(safe.to_string());
                    field_map.insert(safe.to_string(), path.to_string());
                    capture_types.insert(safe.to_string(), CaptureType::Number);
                    let _ = write!(result, "{inner}");
                } else {
                    // Elastic's grok captures only what a pattern names, so an
                    // unnamed reference is a group and not a capture. Each
                    // capture adds a slot to every state of the compiled regex.
                    let _ = write!(result, "(?:{sub_pattern})");
                }
            } else {
                // Strip Elastic type suffix (e.g., "source.ip:ip" -> "source.ip")
                let mut parts = field.splitn(2, ':');
                let field_name = parts.next().unwrap_or(&field);
                // Java allows one field name in several alternation branches
                // and Rust's engine rejects a duplicate group name outright, so
                // the whole pattern fails to compile and matches nothing. Each
                // repeat gets a group of its own pointing at the same field;
                // only the branch that matched writes.
                let safe_field = unique_group_name(&sanitise_group_name(field_name), &mut used);

                if let Some(capture_type) = parts.next().and_then(capture_type_of) {
                    capture_types.insert(safe_field.clone(), capture_type);
                }
                field_map.insert(safe_field.clone(), field_name.to_string());
                let _ = write!(result, "(?P<{safe_field}>{sub_pattern})");
            }
        } else if c == '\\' {
            // Copy an escape whole, so the char it protects is never read as
            // syntax on the next turn of the loop.
            result.push(c);
            if let Some(escaped) = chars.next() {
                result.push(escaped);
                // `\p{L}` names a Unicode general category, and its brace is
                // part of the escape. Left to the arm below it became `\p\{L}`,
                // which is not a class at all -- hpe_aruba_cx is the first
                // vendor pattern to reach for one.
                if matches!(escaped, 'p' | 'P') && chars.peek() == Some(&'{') {
                    for ch in chars.by_ref() {
                        result.push(ch);
                        if ch == '}' {
                            break;
                        }
                    }
                }
            }
        } else if c == '{' && !opens_repetition(&chars) {
            // Elasticsearch groks with Oniguruma, which reads a brace that is
            // not a valid repetition as ordinary text. Rust's engine reads it
            // as a repetition with nothing to repeat and rejects the pattern.
            // Elastic's own SYSLOG_HEADER carries `(?:{DATA})?` -- a `%` short
            // of a pattern reference, and so a harmless optional literal there
            // and a dead grok here.
            result.push_str(r"\{");
        } else {
            result.push(c);
        }
    }

    resolve_capture_paths(&mut field_map, &mut capture_types);
    (result, field_map, capture_types)
}

/// Drop an `%{IPV6}` alternative that the `%{IP}` beside it already covers.
///
/// `%{IP}` is `%{IPV6}|%{IPV4}`, so in `%{IPV6:a}|%{IP:a}` the first branch
/// matches nothing the second would not, and tries it first. Each expansion of
/// `%{IPV6}` is about 3,700 states, and `cisco_asa`'s 302021 teardown pattern
/// spells the pair six times (`faddr`, `gaddr` and `laddr`, each with and
/// without an interface), so the redundant branch is half of its 54,000 states.
///
/// Only the exact shape is rewritten: both branches carry the same field spec,
/// the IPV6 branch opens its alternative, and the IP branch fills its whole
/// alternative. `x%{IPV6:a}|%{IP:a}` and `%{IPV6:a}|%{IP:a}:%{PORT}` are not
/// redundant and are left alone, as is `%{IPV6:a}|%{IP:b}`, which names two
/// fields.
fn collapse_redundant_ipv6(pattern: &str) -> std::borrow::Cow<'_, str> {
    const IPV6: &str = "%{IPV6";
    if !pattern.contains(IPV6) {
        return std::borrow::Cow::Borrowed(pattern);
    }
    let mut out = String::with_capacity(pattern.len());
    let mut rest = pattern;
    while let Some(at) = rest.find(IPV6) {
        let (before, from) = rest.split_at(at);
        out.push_str(before);
        let after = &from[IPV6.len()..];
        let twin = after.find('}').and_then(|end| {
            let spec = &after[..end];
            if !(spec.is_empty() || spec.starts_with(':')) {
                return None;
            }
            let tail = after[end + 1..].strip_prefix("|%{IP")?;
            let tail = tail.strip_prefix(spec)?.strip_prefix('}')?;
            let closes = tail.is_empty() || tail.starts_with([')', '|']);
            (opens_alternative(&out) && closes).then_some(&after[end + 2..])
        });
        if let Some(without_ipv6) = twin {
            rest = without_ipv6;
        } else {
            out.push_str(IPV6);
            rest = after;
        }
    }
    out.push_str(rest);
    std::borrow::Cow::Owned(out)
}

/// Whether the next token starts an alternative of the pattern built so far:
/// at its start, or right after an unescaped `(`, `(?:` or `|`.
fn opens_alternative(built: &str) -> bool {
    let head = ["(?:", "(", "|"]
        .iter()
        .find_map(|opener| built.strip_suffix(opener));
    match head {
        None => built.is_empty(),
        Some(head) => {
            let escapes = head.bytes().rev().take_while(|b| *b == b'\\').count();
            escapes % 2 == 0
        }
    }
}

/// Whether the pattern refers back to a numbered group (`\1` to `\9`), which
/// only the backtracking engine supports and which needs the numbering intact.
fn has_backreference(pattern: &str) -> bool {
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        if c == '\\' && chars.next().is_some_and(|n| ('1'..='9').contains(&n)) {
            return true;
        }
    }
    false
}

/// Rewrite every unnamed capturing group `(...)` of a grok pattern as
/// `(?:...)`.
///
/// Elastic's grok engine captures only the groups a pattern names, so a group
/// without a name is grouping and nothing else. Left capturing, each
/// group adds a slot to every state of the compiled regex, and `%{IP}` and
/// `%{IPV6}` carry 77 of them apiece: the 302021 teardown pattern held 967
/// groups over 58,031 states, and the regex engine's per-thread search cache is
/// states times slots, which came to 1.8 GB on the first match.
///
/// Escapes and character classes are copied whole, so a `(` inside either is
/// left alone. `(?` and `(*` open something that is not a plain group.
fn uncapture(pattern: &str) -> String {
    let mut out = String::with_capacity(pattern.len());
    let mut chars = pattern.chars().peekable();
    // Depth of nested `[...]`, and whether the next char is the first in a
    // class, where a `]` is a literal.
    let mut class_depth = 0usize;
    let mut class_start = false;

    while let Some(c) = chars.next() {
        out.push(c);
        match c {
            '\\' => {
                if let Some(escaped) = chars.next() {
                    out.push(escaped);
                }
                class_start = false;
            }
            '[' => {
                class_depth += 1;
                class_start = true;
                if class_depth == 1 && chars.peek() == Some(&'^') {
                    out.extend(chars.next());
                }
            }
            ']' if class_depth > 0 && !class_start => class_depth -= 1,
            '(' if class_depth == 0 && !matches!(chars.peek(), Some('?' | '*')) => {
                out.push_str("?:");
            }
            _ => class_start = false,
        }
        if c != '[' && c != '\\' {
            class_start = false;
        }
    }
    out
}

/// Does an opening paren begin a named capture, rather than a look-behind?
///
/// `(?P<x>` and `(?<x>` are captures; `(?<=` and `(?<!` are assertions, and
/// renaming inside one would corrupt the pattern.
fn starts_named_group(chars: &std::iter::Peekable<std::str::Chars<'_>>) -> bool {
    let mut ahead = chars.clone();
    if ahead.next() != Some('?') {
        return false;
    }
    match ahead.next() {
        Some('P') => ahead.next() == Some('<'),
        Some('<') => !matches!(ahead.next(), Some('=' | '!') | None),
        _ => false,
    }
}

/// Does a brace begin a repetition -- `{2}`, `{2,}`, `{2,5}` -- or is it text?
fn opens_repetition(chars: &std::iter::Peekable<std::str::Chars<'_>>) -> bool {
    let inner: String = chars.clone().take(16).take_while(|c| *c != '}').collect();
    if inner.is_empty() || inner.len() == 16 {
        return false;
    }
    let (low, high) = inner.split_once(',').unwrap_or((inner.as_str(), ""));
    !low.is_empty()
        && low.bytes().all(|b| b.is_ascii_digit())
        && high.bytes().all(|b| b.is_ascii_digit())
}

/// Reduce a capture name to what a regex group name may hold.
///
/// Elastic's grok reads the name as `[pattern:]field[:type]` and the vendor
/// pipelines write dotted paths straight into it, so a name arrives carrying
/// dots and colons that Rust's engine will not accept. The real destination is
/// recovered from the name by [`resolve_capture_paths`]; this only has to
/// produce something the engine can compile.
fn sanitise_group_name(name: &str) -> String {
    let mut safe: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    if safe.starts_with(|c: char| c.is_ascii_digit()) {
        safe.insert(0, 'g');
    }
    if safe.is_empty() {
        safe.push('g');
    }
    safe
}

/// Return `base`, or the first `base__N` nobody has taken.
fn unique_group_name(base: &str, used: &mut std::collections::HashSet<String>) -> String {
    if used.insert(base.to_string()) {
        return base.to_string();
    }
    for n in 2.. {
        let candidate = format!("{base}__{n}");
        if used.insert(candidate.clone()) {
            return candidate;
        }
    }
    unreachable!("the counter is unbounded")
}

/// Numeric type suffixes Elastic's grok understands.
const NUMERIC_TYPES: [&str; 4] = ["int", "long", "float", "double"];

/// The [`CaptureType`] a grok type suffix names, when it names one at all.
///
/// The single point where a suffix string is read against both categories,
/// so [`grok_to_regex_typed`] and [`read_capture_name`] cannot drift apart on
/// which suffixes count.
fn capture_type_of(ty: &str) -> Option<CaptureType> {
    if NUMERIC_TYPES.contains(&ty) {
        Some(CaptureType::Number)
    } else if ty == "boolean" {
        Some(CaptureType::Boolean)
    } else {
        None
    }
}

/// Read a grok capture name as Elastic does: `[pattern:]field[:type]`.
///
/// The vendor pipelines write the internal form by hand -- `cisco_asa`'s repeat
/// counter is `(?<INT:_temp_.cisco.message_repeats:int>\d+)` -- so the field is
/// the middle part and the type the last, not the whole string.
///
/// Returns the destination path and the type Elastic gives it, if the suffix
/// names one it recognises.
#[must_use]
pub fn read_capture_name(name: &str) -> (&str, Option<CaptureType>) {
    let parts: Vec<&str> = name.split(':').collect();
    match parts.as_slice() {
        [_, field, ty] => (field, capture_type_of(ty)),
        [field, ty] => match capture_type_of(ty) {
            Some(capture_type) => (field, Some(capture_type)),
            None => (name, None),
        },
        _ => (name, None),
    }
}

/// Rewrite every destination in `field_map` to the path Elastic would write,
/// recording each capture's type. Idempotent, so it can run again once a
/// caller's own mapping has been substituted in.
pub fn resolve_capture_paths<S: std::hash::BuildHasher>(
    field_map: &mut std::collections::HashMap<String, String, S>,
    capture_types: &mut std::collections::HashMap<String, CaptureType, S>,
) {
    for (capture, path) in field_map.iter_mut() {
        let (field, capture_type) = read_capture_name(path);
        if let Some(capture_type) = capture_type {
            capture_types.insert(capture.clone(), capture_type);
        }
        if field.len() != path.len() {
            *path = field.to_string();
        }
    }
}

/// Builtins whose Elastic definition captures a field of its own.
///
/// `%{SYSLOG5424PRI}` is written without a field name throughout the vendor
/// pipelines because the destination is part of the pattern. Elastic's registry
/// defines it as `<%{NONNEGINT:syslog5424_pri}>`, and the pipelines that use it
/// then remove that field by name -- writing it to `log.syslog.priority`
/// instead left a field Elastic does not emit on every event.
///
/// Returns `(safe capture name, dotted path, the regex to emit)`.
fn grok_implicit_capture(name: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match name {
        "SYSLOG5424PRI" => Some((
            "syslog5424_pri",
            "syslog5424_pri",
            r"<(?P<syslog5424_pri>\d{1,5})>",
        )),
        _ => None,
    }
}

/// A month name, abbreviated or spelled out.
///
/// `\w+` would do here too, but it also matches a bare word, so a pattern
/// meant to anchor on a date matches text that holds none.
const MONTH: &str = concat!(
    r"(?:Jan(?:uary)?|Feb(?:ruary)?|Mar(?:ch)?|Apr(?:il)?|May|Jun(?:e)?|Jul(?:y)?",
    r"|Aug(?:ust)?|Sep(?:tember)?|Oct(?:ober)?|Nov(?:ember)?|Dec(?:ember)?)",
);

/// A clock time. Elastic's `SECOND` carries an optional fraction, so a
/// pattern anchored on `%{TIME}` has to accept `13:20:48.739`.
const TIME: &str = r"\d{1,2}:\d{2}(?::\d{2}(?:[.,]\d+)?)?";

/// `%{MONTHDAY}/%{MONTH}/%{YEAR}:%{TIME} %{INT}` -- the Apache common-log
/// date, which the AWS load-balancer and cloudfront pipelines grok.
///
/// Built once at first use rather than spelled with `concat!`, which will not
/// expand a const, so [`MONTH`] and [`TIME`] are named here rather than copied.
static HTTPDATE: LazyLock<String> =
    LazyLock::new(|| format!(r"\d{{1,2}}/{MONTH}/\d{{4}}:{TIME} [+-]?\d+"));

/// `%{MONTH} +%{MONTHDAY} %{TIME}` -- the BSD syslog date, fraction and all.
static SYSLOG_TIMESTAMP: LazyLock<String> = LazyLock::new(|| format!(r"{MONTH} +\d{{1,2}} {TIME}"));

/// Cisco's syslog date: the year may sit on either side of the time, and the
/// seconds may carry a fraction -- `Jan  6 2022 20:52:12.861`.
static CISCO_TIMESTAMP: LazyLock<String> = LazyLock::new(|| {
    format!(r"{MONTH} +\d{{1,2}}(?: \d{{4}})? \d{{2}}:\d{{2}}:\d{{2}}(?:\.\d+)?(?: \d{{4}})?")
});

/// Elastic's own `IPV6`, verbatim from logstash-patterns-core's ecs-v1 set.
///
/// The `[0-9a-fA-F:]+` this replaces matched any run of hex and colons -- a
/// bare `2a02` included -- and `IP` carried no v6 branch at all, so a grok
/// reading a v6 address failed outright and took every capture in the pattern
/// with it. `cisco_ios`'s syslog header is exactly that pattern.
///
/// The ZONE ID is bounded rather than logstash's `(%.+)?`, which crosses
/// spaces: an iis access line reads `fe81::64ae:95c0:196e:8adf%3` and the
/// greedy tail took the user agent after it into `source.address`, shifting
/// every later field one token left and costing six of them an event.
/// RFC 6874 spells a zone id as unreserved characters, so a space ends it.
///
/// Digits are `[0-9]`, not `\d`: the Unicode digit class compiles to hundreds
/// of states wherever it appears and this pattern spells it forty times, so
/// one `%{IP}` was 4,000 states and the `cisco_asa` teardown line (six of them)
/// held a 34 MB search cache per thread.
const IPV6: &str = r"((([0-9A-Fa-f]{1,4}:){7}([0-9A-Fa-f]{1,4}|:))|(([0-9A-Fa-f]{1,4}:){6}(:[0-9A-Fa-f]{1,4}|((25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])(\.(25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])){3})|:))|(([0-9A-Fa-f]{1,4}:){5}(((:[0-9A-Fa-f]{1,4}){1,2})|:((25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])(\.(25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])){3})|:))|(([0-9A-Fa-f]{1,4}:){4}(((:[0-9A-Fa-f]{1,4}){1,3})|((:[0-9A-Fa-f]{1,4})?:((25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])(\.(25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])){3}))|:))|(([0-9A-Fa-f]{1,4}:){3}(((:[0-9A-Fa-f]{1,4}){1,4})|((:[0-9A-Fa-f]{1,4}){0,2}:((25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])(\.(25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])){3}))|:))|(([0-9A-Fa-f]{1,4}:){2}(((:[0-9A-Fa-f]{1,4}){1,5})|((:[0-9A-Fa-f]{1,4}){0,3}:((25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])(\.(25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])){3}))|:))|(([0-9A-Fa-f]{1,4}:){1}(((:[0-9A-Fa-f]{1,4}){1,6})|((:[0-9A-Fa-f]{1,4}){0,4}:((25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])(\.(25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])){3}))|:))|(:(((:[0-9A-Fa-f]{1,4}){1,7})|((:[0-9A-Fa-f]{1,4}){0,5}:((25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])(\.(25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])){3}))|:)))(%[0-9A-Za-z_.~-]+)?";

/// The simplified `IPV4`. Elastic's own guards it with `(?<![0-9])` and
/// `(?![0-9])` and range-checks every octet; the range check is still missing
/// here, so `999.999.999.999` is accepted.
///
/// The guards themselves are spelt as word boundaries. Lookaround is what
/// Elastic writes and what this cannot afford -- `Pattern::compile` falls back
/// to grippo's fancy-regex tier for it, the way `BASE16NUM` below does, and that engine
/// measures 55x slower than `regex` on a line the pattern does not match, with
/// `%{IP}` and `%{IPORHOST}` spelt across most of the generated tree. A `\b`
/// either end rejects the same starts and ends the lookaround does: without
/// them a greedy `%{GREEDYDATA}` in front backed off to the shortest satisfying
/// suffix and `[AF_INET]175.16.199.1:34745` read a `source.ip` of `5.16.199.1`.
///
/// It is not the same assertion. `(?<![0-9])` admits a letter before the first
/// digit and `\b` does not, so a run abutting a word character is refused here
/// and taken by Elasticsearch; no capture in the tree spells one.
///
/// The boundaries COST, unlike `WORD`'s. Measured in `benches/grok.rs` against
/// the bare form in the same run: 120 -> 158 ns on a line that matches, 69 ->
/// 71 ns on one that does not, and 924 ns -> 1.32 us behind a greedy prefix.
/// Paid because the alternative is a wrong address in a security event rather
/// than a missing one.
const IPV4: &str = r"\b[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}\b";

/// A hostname as Elastic defines it, for the composites below.
///
/// Each label starts with an ALPHANUMERIC, which is what separates this from
/// [`USERNAME`]: traefik groks a service address with
/// `(%{IP:destination.ip}|%{HOSTNAME:destination.domain})` and the vendor's
/// own `-` placeholder must fail it, as it does in Elasticsearch.
const HOSTNAME: &str = concat!(
    r"\b(?:[0-9A-Za-z][0-9A-Za-z-]{0,62})",
    r"(?:\.(?:[0-9A-Za-z][0-9A-Za-z-]{0,62}))*(?:\.?|\b)",
);

/// A user name as Elastic defines it, which is the loose form `HOSTNAME` used
/// to share. `%{USER}` is `%{USERNAME}` in the same registry.
const USERNAME: &str = r"[a-zA-Z0-9._-]+";

/// `%{IP}` is `(?:%{IPV6}|%{IPV4})` and `%{IPORHOST}` is `(?:%{IP}|%{HOSTNAME})`,
/// v6 first, exactly as Elastic orders them. Built once because `concat!` will
/// not expand a const, and this runs when a pattern compiles, never per event.
static IP: LazyLock<String> = LazyLock::new(|| format!("(?:{IPV6}|{IPV4})"));
static IPORHOST: LazyLock<String> = LazyLock::new(|| format!("(?:{IPV6}|{IPV4}|{HOSTNAME})"));

/// Elastic's own URI parts, verbatim.
const URIPROTO: &str = r"[A-Za-z][A-Za-z0-9+\-.]+";
const URIPATH: &str = r"(?:/[A-Za-z0-9$.+!*'(){},~:;=@#%&_\-]*)+";
const URIPARAM: &str = r"\?[A-Za-z0-9$.+!*'|(){},~@#%&/=:;_?\-\[\]<>]*";
const URIPATHPARAM: &str = concat!(
    r"(?:/[A-Za-z0-9$.+!*'(){},~:;=@#%&_\-]*)+",
    r"(?:\?[A-Za-z0-9$.+!*'|(){},~@#%&/=:;_?\-\[\]<>]*)?",
);

/// `%{URIHOST}` is `%{IPORHOST}(?::%{POSINT})?` and `%{URI}` is
/// `%{URIPROTO}://(?:%{USER}(?::[^@]*)?@)?(?:%{URIHOST})?(?:%{URIPATHPARAM})?`.
///
/// The `\S+` this replaces took any run without a space, so pfsense's squid
/// grok read `github.com:443` as a whole `url.original` and never reached the
/// `%{IPORHOST}(?::%{DATA})?` alternative beside it that Elasticsearch reads it
/// with -- costing the source a `url.domain` and a `url.port` and giving it a
/// `url.scheme` of `github.com` from the `uri_parts` that then ran.
static URIHOST: LazyLock<String> =
    LazyLock::new(|| format!(r"{}(?::\b(?:[1-9][0-9]*)\b)?", IPORHOST.as_str()));
static URI: LazyLock<String> = LazyLock::new(|| {
    format!(
        "{URIPROTO}://(?:{USERNAME}(?::[^@]*)?@)?(?:{})?(?:{URIPATHPARAM})?",
        URIHOST.as_str()
    )
});

/// Map well-known grok pattern names to their regex equivalents.
fn grok_pattern_regex(name: &str) -> &'static str {
    match name {
        "USER" | "USERNAME" => USERNAME,
        "HOSTNAME" => HOSTNAME,
        "IP" => IP.as_str(),
        "IPV4" => IPV4,
        "IPV6" => IPV6,
        // Elastic's own, word boundaries and all. Without them a digit run can
        // be entered part-way or split in two, and both cost real fields:
        // `%{DATA}.%{NONNEGINT:observer.ingress.vlan.id}` over `igb1.12` read
        // the `1` out of `igb1` instead of the vlan, and pfsense's TCP grok
        // spelt `%{NONNEGINT:pfsense.tcp.seq:long}?:?%{NONNEGINT}` split
        // `1891286705` into a named `189128670` and an unnamed `5` where
        // Elasticsearch declines the optional capture and reads the whole run.
        // `PORT` keeps the bare form: Elastic defines it `(?:[\d]{1,5})`, with
        // no boundary of its own.
        "NONNEGINT" => r"\b(?:[0-9]+)\b",
        "POSINT" => r"\b(?:[1-9][0-9]*)\b",
        "PORT" => r"\d+",
        "INT" => r"[+-]?\d+",
        // Logstash's `BASE10NUM` requires a DIGIT after the dot, and the form
        // here admitted a trailing one: cisco_asa's 313005 ends its sentence
        // `dst 175.16.199.1/10872.` and the port capture took the full stop
        // with it, where the pattern's own `[.]?` is what reads it.
        // Elastic's leading `(?<![0-9.+-])` is deliberately left out --
        // `Pattern::compile` drops to fancy-regex for lookaround, measured
        // 55x slower on a line the pattern does not match, and `%{NUMBER}` is
        // spelt across most of the generated tree.
        "NUMBER" | "BASE10NUM" => r"[+-]?(?:\d+(?:\.\d+)?|\.\d+)",
        // Elastic's own, look-behind and all, so it compiles on fancy-regex.
        // Without the guard `deadbeef` would match starting at `eadbeef`.
        "BASE16NUM" => r"(?<![0-9A-Fa-f])(?:[+-]?(?:0x)?(?:[0-9A-Fa-f]+))",
        "NOTSPACE" => r"\S+",
        // Elastic's own URI parts, verbatim. On the catch-all `URIPATHPARAM`
        // captured arbitrary text, so pfsense's haproxy line read the whole
        // request target AND the `HTTP/1.1` after it into `url.original`.
        "URI" => URI.as_str(),
        "URIHOST" => URIHOST.as_str(),
        "URIPROTO" => URIPROTO,
        "URIPATH" => URIPATH,
        "URIPARAM" => URIPARAM,
        "URIPATHPARAM" => URIPATHPARAM,
        "GREEDYDATA" => r".*",
        "DATA" => r".*?",
        // Elastic's own, boundaries and all. The bare `\w+` can be entered
        // part-way, so `.*.%{WORD}` read one letter out of the last word
        // instead of the word -- `sublime_security`'s `event.action`.
        // Re-measured in `benches/grok.rs`: the boundaries cost 17.8% on a
        // grok that matches and SAVE 28.1% on one that does not, because the
        // engine rejects a candidate start without matching a word run first.
        // A grok list tries each alternative in turn, so the second case is
        // the common one.
        "WORD" => r"\b\w+\b",
        "MONTH" => MONTH,
        // Elastic's `MAC` is `(?:%{CISCOMAC}|%{WINDOWSMAC}|%{COMMONMAC})`, so
        // the dotted Cisco form `0200.0000.0000` must match too.
        // Wrapped, because an unnamed `%{MAC}` substitutes BARE and a top-level
        // `|` would then split the whole enclosing pattern rather than itself.
        "MAC" => {
            r"(?:(?:[A-Fa-f0-9]{4}\.){2}[A-Fa-f0-9]{4}|(?:[0-9a-fA-F]{2}[:-]){5}[0-9a-fA-F]{2})"
        }
        "EMAILADDRESS" => r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}",
        // Elastic's own three. A Windows path admits SPACES between its
        // backslashes, which `[^\s]+` refused: sophos_central's
        // `C:\Program Files\Bad Vendor\Bad Program.exe` failed the whole
        // ips_threat grok and took every `raw_data` field with it. The atomic
        // group Elastic writes around the drive letter is dropped -- it changes
        // backtracking, not the language, and `(?>` would push every pattern
        // that uses PATH onto the backtracking engine.
        "UNIXPATH" => r"(?:/(?:[\w_%!$@:.,+~-]+|\\.)*)+",
        "WINPATH" => r"(?:[A-Za-z]+:|\\)(?:\\[^\\?*]*)+",
        "PATH" => r"(?:(?:/(?:[\w_%!$@:.,+~-]+|\\.)*)+|(?:[A-Za-z]+:|\\)(?:\\[^\\?*]*)+)",
        // Azure custom patterns (from pipeline pattern_definitions)
        "SUBID" => {
            r"(?:\{)?[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}(?:\})?"
        }
        // A path segment. `PROVIDER` on the catch-all `.+?` matched lazily,
        // so `/providers/Microsoft.aadiam` yielded "M".
        "GROUPID" | "PROVIDERNAME" | "PROVIDER" | "NAMESPACE" | "RULE" | "NAME" => r"[^/]+",
        "MONTHDAY" | "MONTHNUM" => r"\d{1,2}",
        // Elastic's own: the ZERO-PADDED month, two digits always. Grouped,
        // because an inlined alternation would reach past whatever sits either
        // side of it in the pattern.
        "MONTHNUM2" => r"(?:0[1-9]|1[0-2])",
        // Elastic's own takes TWO digits or four, so a vendor date written
        // `2/20/25` reads as a year at all: eset_protect's detection grok
        // spells `%{MONTHNUM}/%{MONTHDAY}/%{YEAR}` and the four-digit form
        // failed the whole pattern. The atomic group Elastic writes round it is
        // dropped -- it changes backtracking, not the language, and `(?>` would
        // push every pattern spelling a year onto the backtracking engine.
        "YEAR" => r"(?:\d\d){1,2}",
        // Elastic's own, and each part earns its pattern. HOUR takes one digit
        // or two, because an offset is written `-5:00` as often as `-05:00`.
        // SECOND carries an optional fraction, without which checkpoint's
        // `16:39:12.000Z` leaves `.000Z` for the next literal to fail on.
        "HOUR" | "ISO8601_HOUR" => r"(?:2[0-3]|[01]?\d)",
        "MINUTE" => r"[0-5]\d",
        "SECOND" => r"(?:[0-5]?\d|60)(?:[:.,]\d+)?",
        "ISO8601_TIMEZONE" => r"(?:Z|[+-](?:2[0-3]|[01]?\d)(?::?[0-5]\d))",
        // Whitespace, not "anything". The catch-all below made every pattern
        // containing %{SPACE} match arbitrary text -- 152 sites' worth.
        "SPACE" => r"\s*",
        "TIME" => TIME,
        "HTTPDATE" => HTTPDATE.as_str(),
        "IPORHOST" | "SYSLOGHOST" => IPORHOST.as_str(),
        // Elastic accepts the abbreviation or the full name, either case.
        "DAY" => {
            r"(?i:Mon(?:day)?|Tue(?:sday)?|Wed(?:nesday)?|Thu(?:rsday)?|Fri(?:day)?|Sat(?:urday)?|Sun(?:day)?)"
        }
        "SYSLOGPRI" => r"<\d+>",
        // Elastic's own: a syslog program name is any printable character but
        // a `[`, which is what ends it before the pid.
        "PROG" => r"[\x21-\x5a\x5c\x5e-\x7e]+",
        // RFC 5424 structured data, one or more bracketed elements.
        "SYSLOG5424SD" => r"(?:\[.*?\]+)",
        "UUID" => r"[A-Fa-f0-9]{8}-(?:[A-Fa-f0-9]{4}-){3}[A-Fa-f0-9]{12}",
        // Elastic's own, and each is GROUPED: an inlined alternation would
        // otherwise reach past whatever sits either side of it in the pattern.
        "BASE16FLOAT" => {
            r"(?:\b(?<![0-9A-Fa-f.])(?:[+-]?(?:0x)?(?:(?:[0-9A-Fa-f]+(?:\.[0-9A-Fa-f]*)?)|(?:\.[0-9A-Fa-f]+)))\b)"
        }
        "JAVACLASS" => r"(?:(?:[a-zA-Z$_][a-zA-Z$_0-9]*\.)*[a-zA-Z$_][a-zA-Z$_0-9]*)",
        // `logstash-patterns-core` defines this as `(.*)` -- no dotall. Ours
        // carried a `(?s)`, which was compensating for a vendor `(?m)` that
        // used to arrive as a no-op: kafka's header grok stopped at the first
        // line, so the re-capture after it could swallow the rest and still
        // land on the right answer. With `(?m)` now respelt as the dotall it
        // is, the header takes the whole event and this one has to stop at the
        // newline, exactly as joni does, or a stack trace ends up in `message`.
        "JAVALOGMESSAGE" => r"(?:.*)",
        // The facility half of a syslog priority: a name or a number.
        "SYSLOGFACILITY" => r"(?:<\d+\.\d+>)",
        // Elastic's own, grouped: an inlined alternation would otherwise reach
        // past whatever sits either side of it in the pattern.
        "MONGO3_SEVERITY" => r"\w",
        "MONGO3_COMPONENT" => r"(?:\w+|-)",
        "SYSLOG5424PRI" => r"<\d{1,5}>",
        // Printable ASCII minus space, `=`, `]` and `"` -- RFC 5424's own
        // definition, which is what bounds a structured-data name.
        "SYSLOG5424PRINTASCII" => r"[!#-<>-\\\^-~]+",
        "SYSLOGTIMESTAMP" => SYSLOG_TIMESTAMP.as_str(),
        "CISCOTIMESTAMP" => CISCO_TIMESTAMP.as_str(),
        "CISCOMAC" => r"(?:[A-Fa-f0-9]{4}\.){2}[A-Fa-f0-9]{4}",
        // Elastic quotes with any of the three, and reading only the double
        // form left cisco_meraki's `ssid=''` unmatched -- which took the whole
        // key-value line with it, on every airmarshal event.
        "QS" | "QUOTEDSTRING" => r#"(?:"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'|`(?:[^`\\]|\\.)*`)"#,
        "LOGLEVEL" => r"(?i:emerg|alert|crit|err|warn|notice|info|debug|trace)\w*",
        // Elastic composes this one `%{HOUR}:?%{MINUTE}(?::?%{SECOND})?`, so
        // the SECONDS are optional and `12:30` is a whole time. SECOND's body
        // is inlined the way the other composites inline theirs, which is
        // where the fraction's colon and comma come from -- hadoop's log4j
        // writes `05:04:53,776` and checkpoint writes `16:39:12.000Z`.
        "TIMESTAMP_ISO8601" => {
            r"\d{4}-\d{2}-\d{2}[T ]\d{2}:\d{2}(?::?(?:[0-5]?\d|60)(?:[:.,]\d+)?)?(?:Z|[+-]\d{2}:?\d{2})?"
        }
        // Unknown name. `.+?` captures arbitrary text rather than failing, so
        // the field is populated with the wrong thing and nothing says so --
        // `unknown_grok_patterns` exists to make that visible.
        _ => ".+?",
    }
}

/// Pattern names still falling through to the catch-all, and how often.
///
/// The vendor-specific ones (`CISCO_*`, `NEXUS_*`, `IPV6PORTSEP`, ...) come
/// from `pattern_definitions` in the upstream ingest pipelines and have to be
/// carried across before they can be defined here.
#[must_use]
pub fn is_known_grok_pattern(name: &str) -> bool {
    grok_pattern_regex(name) != ".+?"
}

/// Check whether an IP address is in a private/internal range.
///
/// Recognises RFC 1918 (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16),
/// loopback (127.0.0.0/8), and link-local (169.254.0.0/16).
pub fn is_internal_ip(ip: &str) -> bool {
    use std::net::IpAddr;
    match ip.parse::<IpAddr>() {
        Ok(IpAddr::V4(v4)) => v4.is_private() || v4.is_loopback() || v4.is_link_local(),
        Ok(IpAddr::V6(v6)) => v6.is_loopback(),
        Err(_) => false,
    }
}

#[cfg(test)]
mod unicode_class_tests {
    /// The brace of `\p{L}` belongs to the escape, not to a repetition.
    /// Escaping it gave `\p\{L}`, which is not a class at all, and a pattern
    /// that will not compile matches nothing rather than failing loudly.
    /// `hpe_aruba_cx` is the first vendor pattern to reach for one.
    #[test]
    fn a_unicode_general_category_survives_expansion() {
        let site = r#"is (?P<aruba_status>(?:[\p{L},":;\s\-]*)). %{GREEDYDATA:event.reason}"#;
        let (expanded, _, _) = super::grok_to_regex_typed(site);
        assert!(expanded.contains(r"\p{L}"), "{expanded}");
        assert!(regex::Regex::new(&expanded).is_ok(), "{expanded}");
    }

    /// A brace that is NOT part of an escape is still ordinary text, which is
    /// what Elastic's own `(?:{DATA})?` relies on.
    #[test]
    fn a_bare_brace_is_still_escaped() {
        let (expanded, _, _) = super::grok_to_regex_typed("(?:{DATA})?");
        assert!(expanded.contains(r"\{DATA"), "{expanded}");
        assert!(regex::Regex::new(&expanded).is_ok(), "{expanded}");
    }
}

/// Lucene's inline elements. Every other element is block level.
///
/// This is the `InlineElment` macro from Lucene's
/// `analysis/common/src/java/org/apache/lucene/analysis/charfilter/HTMLStripCharFilter.jflex`
/// (the misspelling is upstream's), folded to lower case and sorted so the
/// lookup is a binary search. The macro's first alternative is the character
/// class `[aAbBiIqQsSuU]`, which is the six single-letter names here.
///
/// It is shorter than HTML's own inline list: `applet`, `button`, `del`,
/// `iframe`, `ins`, `map`, `object` and `param` are absent, so Lucene treats
/// those as block level and so do we.
const INLINE_ELEMENTS: [&str; 31] = [
    "a", "abbr", "acronym", "b", "basefont", "bdo", "big", "cite", "code", "dfn", "em", "font",
    "i", "img", "input", "kbd", "label", "q", "s", "samp", "select", "small", "span", "strike",
    "strong", "sub", "sup", "textarea", "tt", "u", "var",
];

/// The longest name in [`INLINE_ELEMENTS`] -- `basefont` and `textarea`.
const MAX_INLINE_NAME: usize = 8;

/// The longest reference [`decode_entity`] resolves: `#x10FFFF` and `#1114111`
/// are both 8 characters between the `&` and the `;`.
const MAX_ENTITY_BODY: usize = 8;

/// The text of an HTML fragment, with its markup removed.
///
/// Elastic's `html_strip` processor runs Lucene's `HTMLStripCharFilter`, and
/// that filter does NOT drop a tag silently: it emits a **newline** where a
/// block-level element opened or closed, and nothing where an inline one did.
/// Running the sentences together is the difference between
/// `... 22.04\n\n\n\nVulnerable software ...` and one unreadable line, and it
/// fails the field on every event that carries markup.
/// `INLINE_ELEMENTS` holds the list Lucene draws that line with.
///
/// Trimming is NOT part of this. `rapid7_insightvm` puts a `trim` processor
/// after each `html_strip` precisely because the leading `<p><p>` leaves two
/// newlines behind; `doppler` has no trim and keeps what the markup implied.
///
/// Entity decoding runs AFTER the tag scan, and the order is the point:
/// Lucene resolves an entity inline, so a decoded `<` is text and never opens
/// a tag. rapid7's GRUB remediation depends on it -- `password &lt;password&gt;`
/// has to survive as `password <password>` rather than lose the word between
/// the brackets. Decoding first would strip it.
///
/// One behaviour here is Elastic's rather than Lucene's, and it is reproduced:
/// the processor hands back a value holding no `<` or no `>` untouched, before
/// Lucene ever sees it, so `a &lt; b` with no markup keeps its entity.
///
/// What this does NOT reproduce:
/// - Lucene's full HTML4 entity table, all 253 names. Only the five predefined
///   XML names and numeric character references are resolved, which is every
///   entity the corpus carries. The table is Apache-2.0 source data, so
///   vendoring it into a BUSL file is a licensing call, not a coding one.
/// - A `>` inside a quoted attribute value, which Lucene's longest-match
///   grammar keeps inside the tag and this scan closes the tag on.
/// - Lucene DROPS a trailing `<name` that never closes; this keeps it as text,
///   which loses nothing.
#[must_use]
pub fn html_strip(text: &str) -> String {
    // Elasticsearch's own shortcut, and it is behaviour rather than an
    // optimisation: with no tag to strip the value is returned verbatim,
    // entities included.
    if !text.contains('<') || !text.contains('>') {
        return text.to_string();
    }

    let mut out = String::with_capacity(text.len());
    let mut cursor = 0;

    while let Some(offset) = text[cursor..].find('<') {
        let open = cursor + offset;
        out.push_str(&text[cursor..open]);
        cursor = strip_one_construct(text, open, &mut out);
    }
    out.push_str(&text[cursor..]);

    if out.contains('&') {
        out = decode_entities(&out);
    }
    out
}

/// Consume the construct opening at the `<` at `open`, appending whatever
/// Lucene emits in its place, and answer the byte index to resume at.
///
/// The answer is always greater than `open`, so the caller's scan advances.
fn strip_one_construct(text: &str, open: usize, out: &mut String) -> usize {
    let after = open + 1;
    let rest = &text[after..];

    // A comment carries no element, so no newline. Lucene swallows the rest of
    // the input when the comment never closes.
    if let Some(body) = rest.strip_prefix("!--") {
        return body
            .find("-->")
            .map_or_else(|| text.len(), |at| after + 3 + at + 3);
    }

    // A CDATA section is text, delimiters aside.
    if let Some(body) = rest.strip_prefix("![CDATA[") {
        let Some(at) = body.find("]]>") else {
            out.push_str(body);
            return text.len();
        };
        out.push_str(&body[..at]);
        return after + 8 + at + 3;
    }

    // A doctype or other declaration, and a processing instruction: dropped,
    // and neither is an element, so neither earns a newline.
    if rest.starts_with(['!', '?']) {
        let Some(at) = rest.find('>') else {
            out.push_str(&text[open..]);
            return text.len();
        };
        return after + at + 1;
    }

    let closing = rest.starts_with('/');
    let name_at = skip_whitespace(text, after + usize::from(closing));
    let Some((name, name_end)) = read_element_name(text, name_at) else {
        // Not a tag at all. Lucene pushes the `<` back as ordinary text and
        // carries on scanning, which is what keeps `1 < 2 > 3` intact.
        out.push('<');
        return after;
    };

    // `script` and `style` hold raw text rather than markup. Lucene drops the
    // content and emits one newline at the closing tag, so a page's JavaScript
    // never lands in a keyword field.
    if !closing && (name.eq_ignore_ascii_case("script") || name.eq_ignore_ascii_case("style")) {
        let Some(end) = skip_raw_text_element(text, name, name_end) else {
            // Unclosed: Lucene drops everything from the `<` onwards.
            return text.len();
        };
        out.push('\n');
        return end;
    }

    let Some(at) = text[name_end..].find('>') else {
        out.push_str(&text[open..]);
        return text.len();
    };
    if !is_inline_element(name) {
        out.push('\n');
    }
    name_end + at + 1
}

/// Whether Lucene calls `name` an inline element, matched without regard to
/// case the way its character classes are written.
fn is_inline_element(name: &str) -> bool {
    if name.len() > MAX_INLINE_NAME || !name.is_ascii() {
        return false;
    }
    let mut folded = [0_u8; MAX_INLINE_NAME];
    folded[..name.len()].copy_from_slice(name.as_bytes());
    folded[..name.len()].make_ascii_lowercase();
    let key = std::str::from_utf8(&folded[..name.len()]).unwrap_or_default();
    INLINE_ELEMENTS.binary_search(&key).is_ok()
}

/// The byte index of the first non-whitespace character at or after `from`.
fn skip_whitespace(text: &str, from: usize) -> usize {
    text[from..]
        .char_indices()
        .find(|(_, ch)| !ch.is_whitespace())
        .map_or_else(|| text.len(), |(idx, _)| from + idx)
}

/// The element name starting at `from`, with the byte index just past it.
///
/// Lucene spells the name with XML's production,
/// `[:_\p{ID_Start}] [-.:_\p{ID_Continue}]*`. `char::is_alphabetic` stands in
/// for `ID_Start` and `is_alphanumeric` for `ID_Continue`; they part company
/// only on characters no vendor spells a tag with.
fn read_element_name(text: &str, from: usize) -> Option<(&str, usize)> {
    let rest = text.get(from..)?;
    let mut chars = rest.char_indices();
    let (_, first) = chars.next()?;
    if !(first.is_alphabetic() || first == '_' || first == ':') {
        return None;
    }
    let end = chars
        .find(|(_, ch)| !(ch.is_alphanumeric() || matches!(ch, '-' | '.' | ':' | '_')))
        .map_or_else(|| rest.len(), |(idx, _)| idx);
    Some((&rest[..end], from + end))
}

/// The byte index past the `</script>` or `</style>` closing the element whose
/// name ends at `name_end`, or `None` when the text never closes it.
fn skip_raw_text_element(text: &str, name: &str, name_end: usize) -> Option<usize> {
    let mut from = name_end + text[name_end..].find('>')? + 1;
    while let Some(offset) = text[from..].find("</") {
        let at = from + offset;
        let after = skip_whitespace(text, at + 2);
        if let Some((found, found_end)) = read_element_name(text, after)
            && found.eq_ignore_ascii_case(name)
            && let Some(shut) = text[found_end..].find('>')
        {
            return Some(found_end + shut + 1);
        }
        from = at + 2;
    }
    None
}

/// Resolve every character reference in `text` in one left-to-right pass.
///
/// One pass is also what makes `&amp;lt;` come back as the text `&lt;` rather
/// than as `<`: the `&amp;` is consumed and the scan resumes past it.
fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut cursor = 0;

    while let Some(offset) = text[cursor..].find('&') {
        let amp = cursor + offset;
        out.push_str(&text[cursor..amp]);
        let body_at = amp + 1;
        // A reference longer than the window is not one, so the search for the
        // terminator is bounded rather than running to the end of the field.
        let window_end = text.len().min(body_at + MAX_ENTITY_BODY + 1);
        let resolved = text.as_bytes()[body_at..window_end]
            .iter()
            .position(|byte| *byte == b';')
            .and_then(|at| decode_entity(&text[body_at..body_at + at]).map(|ch| (ch, at)));

        if let Some((ch, at)) = resolved {
            out.push(ch);
            cursor = body_at + at + 1;
        } else {
            out.push('&');
            cursor = body_at;
        }
    }
    out.push_str(&text[cursor..]);
    out
}

/// The character a `&<body>;` reference stands for, or `None` when `body` is
/// not a reference Lucene resolves -- which leaves it as the text it was.
fn decode_entity(body: &str) -> Option<char> {
    let Some(numeric) = body.strip_prefix('#') else {
        return named_entity(body);
    };
    // Lucene bounds the digits at what a code point can hold: 6 hexadecimal or
    // 7 decimal. Anything else is text -- an empty reference, a sign, or more
    // digits than a code point has room for.
    let point = match numeric.strip_prefix(['x', 'X']) {
        Some(hex) if is_digit_run(hex, 6, u8::is_ascii_hexdigit) => {
            u32::from_str_radix(hex, 16).ok()?
        }
        None if is_digit_run(numeric, 7, u8::is_ascii_digit) => numeric.parse().ok()?,
        _ => return None,
    };
    // A lone surrogate is not a character, and Lucene substitutes U+FFFD for
    // it rather than dropping the reference.
    if (0xD800..=0xDFFF).contains(&point) {
        return Some(char::REPLACEMENT_CHARACTER);
    }
    char::from_u32(point)
}

/// Whether `digits` is a run of one to `max` characters that all pass `class`.
fn is_digit_run(digits: &str, max: usize, class: fn(&u8) -> bool) -> bool {
    (1..=max).contains(&digits.len()) && digits.bytes().all(|byte| class(&byte))
}

/// The five predefined entity names, plus the upper-case spellings Lucene's
/// `upperCaseVariantsAccepted` table admits. `apos` has no such variant there.
fn named_entity(name: &str) -> Option<char> {
    Some(match name {
        "lt" | "LT" => '<',
        "gt" | "GT" => '>',
        "quot" | "QUOT" => '"',
        "apos" => '\'',
        "amp" | "AMP" => '&',
        _ => return None,
    })
}

#[cfg(test)]
mod html_strip_tests {
    use super::html_strip;

    /// Every expectation below the sorted check came back from Elasticsearch
    /// 9.2.2 in the compat corpus at
    /// `rapid7_insightvm/asset_vulnerability/test-asset-vulnerability` and
    /// `doppler/activity/test-doppler-activity`, so they are the engine's
    /// answer rather than a restatement of the code above.
    #[test]
    fn the_inline_table_is_sorted() {
        // `binary_search` answers nonsense on an unsorted table, and a wrong
        // answer here is a missing or a spurious newline, not a crash.
        assert!(super::INLINE_ELEMENTS.is_sorted());
        assert!(
            super::INLINE_ELEMENTS
                .iter()
                .all(|name| name.len() <= super::MAX_INLINE_NAME)
        );
    }

    /// The four tags between rapid7's two sentences leave four newlines, and
    /// the two that open and the two that close the document leave the ones
    /// the pipeline's own `trim` processor then takes off.
    #[test]
    fn a_block_element_leaves_a_newline_where_it_opened_and_closed() {
        let raw = "<p><p>Vulnerable OS: Ubuntu Linux 22.04<p></p></p><p>Vulnerable software \
                   installed: Azul Systems JRE 17.54.22 \
                   (/root/infaagent/jdk/lib/jrt-fs.jar)</p></p>";
        let stripped = html_strip(raw);

        assert_eq!(
            stripped,
            "\n\nVulnerable OS: Ubuntu Linux 22.04\n\n\n\nVulnerable software installed: Azul \
             Systems JRE 17.54.22 (/root/infaagent/jdk/lib/jrt-fs.jar)\n\n"
        );
        // What the corpus holds, once the pipeline's `trim` has run.
        assert_eq!(
            stripped.trim(),
            "Vulnerable OS: Ubuntu Linux 22.04\n\n\n\nVulnerable software installed: Azul Systems \
             JRE 17.54.22 (/root/infaagent/jdk/lib/jrt-fs.jar)"
        );
    }

    /// doppler's description runs `<a>` and `<br>` together. The anchor is
    /// inline and contributes nothing; `br` is not in Lucene's inline list, so
    /// it breaks the line. The hrefs are shortened -- nothing else is.
    #[test]
    fn an_inline_anchor_and_a_line_break_are_told_apart() {
        let raw = "Modified secrets in <a class=\"text-purple-500 hover:underline\" rel=\"noopener\" \
                   href=\"https://x/y\">example-config-1</a> project with <a \
                   href=\"https://x/z\">3 added</a>:<br>\u{2022} EXAMPLE_SECRET_1";

        assert_eq!(
            html_strip(raw),
            "Modified secrets in example-config-1 project with 3 added:\n\u{2022} EXAMPLE_SECRET_1"
        );
    }

    /// rapid7's GRUB remediation is why the entities are resolved AFTER the
    /// tag scan and not before: decoding first would turn `&lt;password&gt;`
    /// into a tag and lose the word between the brackets.
    #[test]
    fn an_entity_is_decoded_once_the_tag_scan_has_finished() {
        assert_eq!(
            html_strip("<pre>   password &lt;password&gt;</pre>"),
            "\n   password <password>\n"
        );
    }

    /// Three of rapid7's events carry `&#39;`, which the five predefined names
    /// do not cover.
    #[test]
    fn a_numeric_character_reference_is_decoded_too() {
        let raw = "<p><ul><li>Running CIFS service</li><li>Configuration item smb2-enabled set to \
                   &#39;true&#39; matched</li></ul></p>";

        assert_eq!(
            html_strip(raw).trim(),
            "Running CIFS service\n\nConfiguration item smb2-enabled set to 'true' matched"
        );
        assert_eq!(html_strip("<p>&#x41;&#66;</p>"), "\nAB\n");
        // A lone surrogate is not a character; Lucene writes U+FFFD for it.
        assert_eq!(html_strip("<p>&#xD800;</p>"), "\n\u{FFFD}\n");
        // Past the last code point it is text, not a reference.
        assert_eq!(html_strip("<p>&#x110000;</p>"), "\n&#x110000;\n");
    }

    /// A single pass is what keeps an escaped ampersand escaped: `&amp;lt;` is
    /// the TEXT `&lt;`, not a second reference to resolve.
    #[test]
    fn an_escaped_ampersand_does_not_decode_twice() {
        assert_eq!(html_strip("<p>&amp;lt;</p>"), "\n&lt;\n");
    }

    /// Elasticsearch's own processor returns a value holding no `<` or no `>`
    /// untouched, entities and all, before Lucene ever sees it.
    #[test]
    fn a_value_with_no_markup_keeps_its_entities() {
        assert_eq!(html_strip("a &lt; b"), "a &lt; b");
        assert_eq!(html_strip("2 > 1"), "2 > 1");
    }

    /// `<` opens a tag only when a name follows it. Lucene pushes the bracket
    /// back as text otherwise, so an inequality survives.
    #[test]
    fn a_bare_angle_bracket_is_still_text() {
        assert_eq!(html_strip("1 < 2 > 3"), "1 < 2 > 3");
    }

    /// A comment, a declaration and a CDATA section are not elements, so none
    /// of them earns a newline -- and a `>` inside a comment does not end it.
    #[test]
    fn the_non_element_constructs_leave_no_newline() {
        assert_eq!(html_strip("<p>a<!-- a > b -->c</p>"), "\nac\n");
        assert_eq!(html_strip("<!doctype html><p>a</p>"), "\na\n");
        assert_eq!(
            html_strip("<p>a<![CDATA[raw > text]]>b</p>"),
            "\naraw > textb\n"
        );
    }

    /// `script` holds raw text rather than markup, so Lucene drops the body
    /// and emits one newline at the closing tag. Emitting the JavaScript as
    /// text is the failure this stops.
    #[test]
    fn a_script_body_never_reaches_the_output() {
        assert_eq!(
            html_strip("<p>a</p><script>if (1 > 0) { x(); }</script><p>b</p>"),
            "\na\n\n\nb\n"
        );
        assert_eq!(
            html_strip("<p>a</p><style>i > b { top: 0 }</style>"),
            "\na\n\n"
        );
    }
}

/// Whether an address falls in any of the ranges `network_direction` names.
///
/// Elastic takes either a CIDR or one of its own range NAMES, and a pipeline
/// that lists several means the union of them. `unicast` and `global_unicast`
/// are almost everything, so a list carrying one calls nearly every address
/// internal -- which is what opencanary and stormshield mean by it.
#[must_use]
pub fn ip_in_networks(ip: &str, networks: &[&str]) -> bool {
    use std::net::IpAddr;

    let Ok(address) = ip.parse::<IpAddr>() else {
        return false;
    };
    networks.iter().any(|network| match *network {
        "loopback" => address.is_loopback(),
        "unspecified" => address.is_unspecified(),
        "multicast" => address.is_multicast(),
        "private" => match address {
            IpAddr::V4(v4) => v4.is_private(),
            // The v6 unique-local block, which `Ipv6Addr::is_unique_local` is
            // still unstable for.
            IpAddr::V6(v6) => (v6.segments()[0] & 0xfe00) == 0xfc00,
        },
        "link_local_unicast" => match address {
            IpAddr::V4(v4) => v4.is_link_local(),
            IpAddr::V6(v6) => (v6.segments()[0] & 0xffc0) == 0xfe80,
        },
        "link_local_multicast" => match address {
            IpAddr::V4(v4) => v4.is_multicast() && v4.octets()[..3] == [224, 0, 0],
            IpAddr::V6(v6) => v6.is_multicast() && (v6.segments()[0] & 0x000f) == 2,
        },
        "interface_local_multicast" => match address {
            IpAddr::V4(_) => false,
            IpAddr::V6(v6) => v6.is_multicast() && (v6.segments()[0] & 0x000f) == 1,
        },
        // `unicast` is anything that is not multicast; `global_unicast` also
        // excludes the addresses that never leave the host or the link.
        "unicast" => !address.is_multicast(),
        "global_unicast" => {
            !address.is_multicast() && !address.is_loopback() && !address.is_unspecified()
        }
        "public" => !ip_in_networks(ip, &["private", "loopback", "link_local_unicast"]),
        cidr => cidr_contains(cidr, address),
    })
}

/// Whether `address` falls in a `<network>/<bits>` block.
fn cidr_contains(cidr: &str, address: std::net::IpAddr) -> bool {
    use std::net::IpAddr;

    let Some((network, bits)) = cidr.split_once('/') else {
        return network_equals(cidr, address);
    };
    let Ok(bits) = bits.parse::<u32>() else {
        return false;
    };
    match (network.parse::<IpAddr>(), address) {
        (Ok(IpAddr::V4(network)), IpAddr::V4(address)) if bits <= 32 => {
            let mask = if bits == 0 {
                0
            } else {
                u32::MAX << (32 - bits)
            };
            u32::from(network) & mask == u32::from(address) & mask
        }
        (Ok(IpAddr::V6(network)), IpAddr::V6(address)) if bits <= 128 => {
            let mask = if bits == 0 {
                0
            } else {
                u128::MAX << (128 - bits)
            };
            u128::from(network) & mask == u128::from(address) & mask
        }
        _ => false,
    }
}

/// A bare address in the list, which Elastic reads as a single-host range.
fn network_equals(network: &str, address: std::net::IpAddr) -> bool {
    network.parse::<std::net::IpAddr>() == Ok(address)
}

/// Resolve a field PATH that carries mustache references, against the event.
///
/// A processor's `field` may name itself from the document -- `cisco_meraki`
/// renames `cisco_meraki.{{{cisco_meraki.event_subtype}}}.client_mac`, so the
/// subtree it reads is whatever the event's subtype says. Emitting the template
/// verbatim gave a path nothing ever matched.
///
/// Returns `None` when a reference resolves to nothing, because the name it
/// would build has an empty segment and matches no field either.
///
/// Borrows the template where it carries no reference, which is most of them.
#[must_use]
pub fn resolve_path<'t>(event: &Event, template: &'t str) -> Option<std::borrow::Cow<'t, str>> {
    if !template.contains("{{") {
        return Some(std::borrow::Cow::Borrowed(template));
    }

    let mut resolved = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find("{{") {
        resolved.push_str(&rest[..open]);

        // Mustache spells an unescaped reference with three braces and an
        // escaped one with two; a field path wants the value either way.
        let after = &rest[open..];
        let inner = after.trim_start_matches('{');
        let close = "}".repeat(after.len() - inner.len());
        let (name, tail) = inner.split_once(&close)?;

        let value = event.get_as_string(name.trim())?;
        if value.is_empty() {
            return None;
        }
        resolved.push_str(&value);
        rest = tail;
    }
    resolved.push_str(rest);
    Some(std::borrow::Cow::Owned(resolved))
}

/// The pieces of a URI reference, borrowed from the string they came from.
struct UriRef<'a> {
    scheme: Option<&'a str>,
    user_info: Option<&'a str>,
    host: Option<&'a str>,
    port: Option<&'a str>,
    path: &'a str,
    query: Option<&'a str>,
    fragment: Option<&'a str>,
}

/// Split a URI reference into its parts, per RFC 3986's generic syntax.
///
/// A relative reference is the case that matters and the one a URL crate will
/// not take: fortinet's `url` field is a bare path far more often than a whole
/// URL, and rejecting those loses `url.path` on every one of them.
fn split_uri(uri: &str) -> UriRef<'_> {
    let (rest, fragment) = match uri.split_once('#') {
        Some((before, after)) => (before, Some(after)),
        None => (uri, None),
    };
    let (rest, query) = match rest.split_once('?') {
        Some((before, after)) => (before, Some(after)),
        None => (rest, None),
    };

    // A scheme runs to the first `:`, but only when nothing before it could
    // make that colon part of a path or an authority instead.
    let (rest, scheme) = match rest.find(':') {
        Some(colon) if is_scheme(&rest[..colon]) => (&rest[colon + 1..], Some(&rest[..colon])),
        _ => (rest, None),
    };

    let Some(after_slashes) = rest.strip_prefix("//") else {
        return UriRef {
            scheme,
            user_info: None,
            host: None,
            port: None,
            path: rest,
            query,
            fragment,
        };
    };

    let end = after_slashes.find('/').unwrap_or(after_slashes.len());
    let (authority, path) = after_slashes.split_at(end);

    let (user_info, host_port) = match authority.rsplit_once('@') {
        Some((user, host)) => (Some(user), host),
        None => (None, authority),
    };

    // Only a colon after the closing bracket separates an IPv6 host from its
    // port -- the address is full of them.
    let colon = match host_port.rfind(']') {
        Some(bracket) => host_port[bracket..].find(':').map(|at| bracket + at),
        None => host_port.rfind(':'),
    };
    let (host, port) = match colon {
        Some(at) => (&host_port[..at], Some(&host_port[at + 1..])),
        None => (host_port, None),
    };

    UriRef {
        scheme,
        user_info,
        host: Some(host),
        port,
        path,
        query,
        fragment,
    }
}

/// Whether `candidate` is a scheme: `ALPHA *( ALPHA / DIGIT / "+" / "-" / "." )`.
fn is_scheme(candidate: &str) -> bool {
    let mut chars = candidate.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

/// Percent-decode a string the way `java.net.URI` does: `%XX` only, no `+`
/// handling, and `None` on a malformed escape or invalid UTF-8 -- the cases
/// where Java rejects the whole URI.
fn percent_decode_strict(text: &str) -> Option<String> {
    if !text.contains('%') {
        return None;
    }
    let bytes = text.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = text.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// The extension of a path, or `None` when its last segment has no dot.
///
/// Elasticsearch takes the extension from the segment after the LAST `/` and
/// gives a path with no slash at all none -- `elastic/elasticsearch#105689`, and
/// the corpus agrees: `/api/v2/cmdb/log.fortianalyzer/setting` and the bare
/// `subdomain.domain.tld` both come back without one, `/virus/eicar.com` gives
/// `com`, and `/config/` gives none.
fn path_extension(path: &str) -> Option<&str> {
    let segment = &path[path.rfind('/')?..];
    let dot = segment.rfind('.')?;
    let extension = &segment[dot + 1..];
    (!extension.is_empty()).then_some(extension)
}

/// Write one `kv` pair, APPENDING where the field already holds something.
///
/// Elastic's processor asks `hasField` first and appends when it does, so a key
/// that repeats in the line collects a list. Overwriting kept only the last:
/// checkpoint logs several `match_id` and `rule_action` per connection and we
/// reported one of each.
///
/// # Errors
///
/// Propagates a failure to set or append.
pub fn kv_put(event: &mut Event, path: &str, value: impl AsRef<str>) -> Result<()> {
    let value = value.as_ref();
    if event.get(path).is_some() {
        event.append(path, value)
    } else {
        event.set(path, value)
    }
}

/// Elastic's string processors: `lowercase`, `uppercase` and `trim`.
///
/// Each is an `AbstractStringProcessor` there, and every one of them walks a
/// LIST element by element -- the same rule [`gsub_field`] needed.
///
/// # Errors
///
/// Propagates a failure to set the target.
pub fn map_strings(
    event: &mut Event,
    field: &str,
    target: &str,
    each: impl Fn(&str) -> String,
) -> Result<()> {
    let mapped = match event.get(field) {
        Some(Value::String(text)) => Value::String(each(text)),
        Some(Value::Array(items)) => Value::Array(
            items
                .iter()
                .map(|item| match item {
                    Value::String(text) => Value::String(each(text)),
                    other => other.clone(),
                })
                .collect(),
        ),
        _ => return Ok(()),
    };
    event.set(target, mapped)
}

/// Elastic's `gsub` processor: replace every match in `field` into `target`.
///
/// The pattern and replacement read as Java's `Matcher.replaceAll` reads
/// them ([`crate::grok_cache::Pattern::replace_all_java`]).
///
/// A LIST is rewritten element by element, which is what Elasticsearch's own
/// processor does and what a string-only reader skipped: mimecast APPENDS the
/// sender address, so the field it then scrubs `<>` out of is a one-element
/// list, and the empty sender survived into `email.from.address`.
///
/// # Errors
///
/// Propagates a failure to set the target.
pub fn gsub_field(
    event: &mut Event,
    field: &str,
    target: &str,
    pattern: &crate::grok_cache::Pattern,
    replacement: &str,
) -> Result<()> {
    let rewrite =
        |text: &str| Value::String(pattern.replace_all_java(text, replacement).into_owned());
    let replaced = match event.get(field) {
        Some(Value::String(text)) => rewrite(text),
        Some(Value::Array(items)) => Value::Array(
            items
                .iter()
                .map(|item| match item {
                    Value::String(text) => rewrite(text),
                    other => other.clone(),
                })
                .collect(),
        ),
        _ => return Ok(()),
    };
    event.set(target, replaced)
}

/// Whether `java.net.URI` accepts every character of `text`.
///
/// Its legal set is RFC 2396's unreserved, reserved and escaped, widened to any
/// non-ASCII character that is neither a control nor a space. So a raw space, a
/// control character, one of the excluded ASCII punctuation marks, or a `%` not
/// followed by two hex digits throws `URISyntaxException` -- which is where
/// Elasticsearch drops to the `java.net.URL` fallback below.
///
/// The PATH is narrower than the rest and has to be checked separately: Java's
/// `L_PATH` is `pchar` plus `;` and `/`, so it carries no bracket, where the
/// query's `L_URIC` admits one through `reserved`.
fn java_uri_legal(text: &str, uri: &UriRef<'_>) -> bool {
    if !java_scheme_prefix_legal(text) || !java_authority_legal(uri) {
        return false;
    }
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if !b.is_ascii() {
            // A multi-byte character: only the leading byte is inspected, and
            // every non-ASCII scalar but a control or space char is legal.
            i += 1;
            continue;
        }
        if b == b'%' {
            let hex = bytes.get(i + 1..i + 3);
            if !hex.is_some_and(|h| h.iter().all(u8::is_ascii_hexdigit)) {
                return false;
            }
            i += 3;
            continue;
        }
        if !(b.is_ascii_alphanumeric() || b"-_.!~*'();/?:@&=+$,[]#".contains(&b)) {
            return false;
        }
        i += 1;
    }
    if uri.path.contains(['[', ']']) {
        return false;
    }
    text.chars().all(|c| !c.is_control() && !is_space_char(c))
}

/// Whether the colon `java.net.URI` looks for first has a scheme name in front.
///
/// `URI$Parser.parse` scans for the first `:` that comes before any `/`, `?` or
/// `#`, and once it finds one the text in front of it MUST be a scheme name --
/// so a RELATIVE reference whose first path segment carries a colon throws
/// rather than parsing as a path. `ti_threatq` ships `89.160.20.156:8080/maf.html`
/// and Elasticsearch writes no `url.*` at all for it, which also leaves the
/// source field standing where `remove_if_successful` would have taken it.
fn java_scheme_prefix_legal(text: &str) -> bool {
    let stop = text.find(['/', '?', '#']).unwrap_or(text.len());
    match text[..stop].find(':') {
        Some(0) => false,
        Some(colon) => is_scheme(&text[..colon]),
        None => true,
    }
}

/// Whether the AUTHORITY holds a bracket Java will not read.
///
/// A bracket is legal there only as an IPv6 literal, which opens the host and
/// closes it. Anywhere else the server parse fails on it AND `L_REG_NAME`
/// refuses it, so neither reading is available and the whole URI throws --
/// where we read the authority as written and gave `ti_misp` a `url.scheme` and
/// `url.path` Elasticsearch has not got.
fn java_authority_legal(uri: &UriRef<'_>) -> bool {
    let bracketed = |part: &str| part.contains(['[', ']']);
    if uri.user_info.is_some_and(bracketed) || uri.port.is_some_and(bracketed) {
        return false;
    }
    match uri.host {
        Some(host) if bracketed(host) => java_ipv6_reference(host),
        _ => true,
    }
}

/// Whether `host` is the bracketed IPv6 literal `java.net.URI` would read.
///
/// The brackets alone are not enough. `parseIPv6Reference` parses the ADDRESS
/// inside them and throws where it is not one, and `L_REG_NAME` carries no
/// bracket either -- so neither reading is left and the URI fails outright.
/// `arista_ngfw`'s web filter logs `http://[81.2.69.142:80]/...`, which we read
/// as a host and gave the source five `url.*` fields Elasticsearch has not got.
fn java_ipv6_reference(host: &str) -> bool {
    let Some(inner) = host.strip_prefix('[').and_then(|h| h.strip_suffix(']')) else {
        return false;
    };
    // RFC 6874 spells a zone id after the address, and the address is what
    // decides the form.
    let address = inner.split_once('%').map_or(inner, |(head, _)| head);
    address.parse::<std::net::Ipv6Addr>().is_ok()
}

/// The text `java.net.URL` parses, which is not the text it was given.
///
/// Its constructor walks the leading and trailing characters at or below a
/// space off the spec before it looks at anything, so netskope's `https:// `
/// reaches the parser as `https://` and reports an EMPTY host rather than a
/// host of one space.
fn java_url_spec(text: &str) -> &str {
    text.trim_matches(|c: char| c <= ' ')
}

/// The scheme of a URI `java.net.URI` reads as OPAQUE, if it is one.
///
/// A scheme whose scheme-specific part does not start with `/` has no
/// hierarchy at all: `getPath`, `getHost` and `getQuery` all answer null and
/// the processor writes the scheme alone. `blob:chrome-extension://...` is one,
/// and reading it as a path gave `google_workspace` a `url.path` and a
/// `url.extension` Elasticsearch does not write. Only the fragment survives,
/// because the parser cuts that off before the opaque part.
fn java_opaque_scheme(text: &str) -> Option<&str> {
    let stop = text.find(['/', '?', '#']).unwrap_or(text.len());
    let colon = text[..stop].find(':')?;
    let scheme = &text[..colon];
    if !is_scheme(scheme) {
        return None;
    }
    let part = &text[colon + 1..text.find('#').unwrap_or(text.len())];
    // An empty scheme-specific part is `failExpecting`, not an opaque URI --
    // the character check above has already refused the text by then.
    (!part.is_empty() && !part.starts_with('/')).then_some(scheme)
}

/// Java's `Character.isSpaceChar`: the Unicode space separators.
fn is_space_char(c: char) -> bool {
    c == ' '
        || c == '\u{a0}'
        || c == '\u{1680}'
        || ('\u{2000}'..='\u{200a}').contains(&c)
        || matches!(
            c,
            '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}'
        )
}

/// Whether `java.net.URI` would read this authority as SERVER-BASED, which is
/// the only way `getHost` and `getPort` answer anything.
///
/// Java tries `[userinfo@]host[:port]` first, with `host` a hostname, an IPv4
/// address or a bracketed IPv6 literal and `port` nothing but digits. Where
/// that fails the authority is REGISTRY-BASED, and then `getHost` is null and
/// `getPort` is -1 however much of it reads like a host -- so the processor
/// writes neither part. A mongodb replica-set URI is the case in the corpus:
/// `mongodb://mongo-1:27017,mongo-2:27018/` has an authority full of commas and
/// colons, and Elasticsearch emits its scheme, path and query and no
/// `url.domain` or `url.port` at all.
///
/// Both halves have to hold together. A legal host with an illegal port fails
/// the server parse as a whole, so the host goes with it.
fn java_server_authority(uri: &UriRef<'_>) -> bool {
    let Some(host) = uri.host else {
        return false;
    };
    if !uri
        .port
        .is_none_or(|port| port.bytes().all(|b| b.is_ascii_digit()))
    {
        return false;
    }
    if let Some(inner) = host.strip_prefix('[') {
        // The address itself passed `java_uri_legal` already; what decides the
        // form here is that the bracket closes the authority.
        return inner.ends_with(']');
    }
    java_ipv4_address(host) || java_hostname(host)
}

/// Java's `parseIPv4Address`: four dotted groups of one to three digits, none
/// above 255. Leading zeros are allowed, which is why this is not
/// [`std::net::Ipv4Addr`]'s parse -- that rejects `010.1.1.1` and Java takes it.
fn java_ipv4_address(host: &str) -> bool {
    let mut groups = 0usize;
    for group in host.split('.') {
        groups += 1;
        if group.is_empty() || group.len() > 3 || !group.bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
        if group.parse::<u16>().is_ok_and(|octet| octet > 255) {
            return false;
        }
    }
    groups == 4
}

/// Java's `parseHostname`: dot-separated labels of alphanumerics that may carry
/// an internal dash, with a trailing dot allowed, and -- where there is more
/// than one label -- a last label starting with a letter.
///
/// That last rule is why `172.16.200.55` needs [`java_ipv4_address`]: as a
/// hostname its final label is a number and Java refuses it.
fn java_hostname(host: &str) -> bool {
    // `foo.example.com.` is a legal fully qualified name, so one trailing dot
    // comes off before the labels are walked. A lone `.` keeps it and fails on
    // the empty label below.
    let trimmed = host
        .strip_suffix('.')
        .filter(|head| !head.is_empty())
        .unwrap_or(host);

    let mut labels = 0usize;
    let mut last = "";
    for label in trimmed.split('.') {
        let bytes = label.as_bytes();
        if bytes.is_empty()
            || !bytes
                .iter()
                .all(|b| b.is_ascii_alphanumeric() || *b == b'-')
        {
            return false;
        }
        if !bytes[0].is_ascii_alphanumeric() || !bytes[bytes.len() - 1].is_ascii_alphanumeric() {
            return false;
        }
        labels += 1;
        last = label;
    }
    // A single label needs no letter -- Java asks only of a QUALIFIED name's
    // rightmost one, which is what keeps `1a.example` and refuses `a.1`.
    labels == 1 || last.as_bytes()[0].is_ascii_alphabetic()
}

/// Whether `java.net.URL` -- what Elasticsearch falls back to when
/// `java.net.URI` refuses the text -- would parse it.
///
/// It is far more forgiving about characters and far less about two things: it
/// needs a protocol the JDK ships a handler for, and it runs the port through a
/// bare `Integer.parseInt`, so a port like `80-` throws out of the constructor
/// and the whole processor fails. Both together are why an ALB log's
/// `http://host:80-/ ` yields NO `url.*` at all.
fn java_url_parses(uri: &UriRef<'_>) -> bool {
    let Some(scheme) = uri.scheme else {
        return false;
    };
    if !matches!(
        scheme.to_ascii_lowercase().as_str(),
        "http" | "https" | "file" | "ftp" | "jar" | "mailto"
    ) {
        return false;
    }
    // The one character check it does make: a host opening with a bracket is
    // run through `isIPv6LiteralAddress` and throws where it is not one.
    if uri.host.is_some_and(|host| host.starts_with('['))
        && !uri.host.is_some_and(java_ipv6_reference)
    {
        return false;
    }
    uri.port
        .is_none_or(|port| port.is_empty() || port.bytes().all(|b| b.is_ascii_digit()))
}

/// Split `field` into ECS `url.*` components under `target`.
///
/// Elastic's `uri_parts` processor. Returns whether anything was written, so
/// the caller can run its `on_failure` block: a value that is not a string, an
/// empty one, or one neither `java.net.URI` nor `java.net.URL` will parse,
/// writes nothing.
///
/// # Errors
///
/// Returns [`crate::TransformError`] if a component cannot be set.
pub fn uri_parts(
    event: &mut Event,
    field: &str,
    target: &str,
    keep_original: bool,
    remove_if_successful: bool,
) -> Result<bool> {
    let Some(original) = event.get_string(field) else {
        return Ok(false);
    };
    if original.is_empty() {
        return Ok(false);
    }

    let uri = split_uri(&original);
    let uri_legal = java_uri_legal(&original, &uri);
    // The fallback reads a DIFFERENT text from the one `java.net.URI` refused,
    // because `java.net.URL` trims the spec before it parses.
    let uri = if uri_legal {
        uri
    } else {
        split_uri(java_url_spec(&original))
    };
    if !uri_legal && !java_url_parses(&uri) {
        return Ok(false);
    }
    let mut parts = serde_json::Map::new();

    // An OPAQUE URI has no hierarchy for the processor to report, so the
    // scheme and the fragment are the whole of it.
    if let Some(scheme) = uri_legal.then(|| java_opaque_scheme(&original)).flatten() {
        parts.insert("scheme".into(), Value::String(scheme.to_owned()));
        if let Some(fragment) = uri.fragment {
            parts.insert("fragment".into(), Value::String(fragment.to_owned()));
        }
        if keep_original {
            parts.insert("original".into(), Value::String(original.clone()));
        }
        if remove_if_successful && field != target {
            event.remove(field);
        }
        event.set(target, Value::Object(parts))?;
        return Ok(true);
    }

    if let Some(scheme) = uri.scheme {
        parts.insert("scheme".into(), Value::String(scheme.to_owned()));
    }
    if let Some(user_info) = uri.user_info {
        parts.insert("user_info".into(), Value::String(user_info.to_owned()));
        match user_info.split_once(':') {
            Some((username, password)) => {
                parts.insert("username".into(), Value::String(username.to_owned()));
                parts.insert("password".into(), Value::String(password.to_owned()));
            }
            None => {
                parts.insert("username".into(), Value::String(user_info.to_owned()));
            }
        }
    }
    // Only a server-based authority has a host and a port to report. The URL
    // fallback splits an authority by its own laxer rules, so this gates the
    // `java.net.URI` path alone.
    if !uri_legal || java_server_authority(&uri) {
        if let Some(host) = uri.host.filter(|h| !h.is_empty()) {
            parts.insert("domain".into(), Value::String(host.to_owned()));
        }
        // A port that is not a number is left out rather than stored as text:
        // the ECS field is numeric and Elastic's processor drops it the same way.
        if let Some(port) = uri.port.and_then(|p| p.parse::<u32>().ok()) {
            parts.insert("port".into(), Value::Number(port.into()));
        }
    }
    if uri.path.is_empty() {
        // Elasticsearch's processor goes through java.net.URI, whose getPath
        // returns the empty string for a URL with an authority and no path --
        // and the processor writes it. Verbatim in the umbrella corpus.
        if uri.host.is_some() {
            parts.insert("path".into(), Value::String(String::new()));
        }
    } else {
        // `getPath` DECODES percent escapes once, the way `getQuery` below
        // does, so f5_bigip's asm alert reads `/admin/..%2F..%2F../file` as
        // `/admin/../../file`. The URL fallback decodes nothing, so a text
        // java.net.URI refused keeps its path as written.
        let path = if uri_legal {
            percent_decode_strict(uri.path).unwrap_or_else(|| uri.path.to_owned())
        } else {
            uri.path.to_owned()
        };
        let extension = path_extension(&path).map(str::to_owned);
        parts.insert("path".into(), Value::String(path));
        if let Some(extension) = extension {
            parts.insert("extension".into(), Value::String(extension));
        }
    }
    if let Some(query) = uri.query {
        // java.net.URI's getQuery DECODES percent escapes once, and that is
        // what Elasticsearch emits -- umbrella's double-encoded overwolf URLs
        // carry the proof. The URL fallback decodes nothing, so a text java.net
        // .URI refused keeps its query as written.
        let decoded = if uri_legal {
            percent_decode_strict(query).unwrap_or_else(|| query.to_owned())
        } else {
            query.to_owned()
        };
        parts.insert("query".into(), Value::String(decoded));
    }
    if let Some(fragment) = uri.fragment {
        parts.insert("fragment".into(), Value::String(fragment.to_owned()));
    }
    if keep_original {
        parts.insert("original".into(), Value::String(original.clone()));
    }

    if remove_if_successful && field != target {
        event.remove(field);
    }

    // Elasticsearch's processor ends in `setFieldValue(targetField, uriParts)`,
    // which REPLACES the target rather than merging into it. Anything written
    // under `url` beforehand is gone: ece renames `query_parameters` to
    // `url.query` and reads `url.origin`, and Elastic's own capture carries
    // neither.
    event.set(target, Value::Object(parts))?;
    Ok(true)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use serde_json::json;

    // --- parse_json_field_to_root ---

    /// `add_to_root_conflict_strategy: merge` recurses only where BOTH sides
    /// are maps. An array meeting an array is not a conflict to refuse -- the
    /// incoming one wins, and the keys after it still have to be merged.
    #[test]
    fn a_root_merge_replaces_a_non_map_and_keeps_going() {
        let mut event = Event::new(json!({
            "tags": ["preserve_original_event"],
            "message": r#"{"tags":["Malware"],"ticura":{"indicator":{"uuid":"u-1"}}}"#,
        }));
        parse_json_field_to_root(&mut event, "message", true).expect("the merge succeeds");

        assert_eq!(event.get("tags"), Some(&json!(["Malware"])));
        // The key AFTER the conflicting one, which a mid-loop error lost.
        assert_eq!(event.get_str("ticura.indicator.uuid"), Some("u-1"));
    }

    /// Two maps at one key are the case that does recurse, so a key held on
    /// only one side survives from either.
    #[test]
    fn a_root_merge_recurses_where_both_sides_are_maps() {
        let mut event = Event::new(json!({
            "event": { "kind": "enrichment" },
            "message": r#"{"event":{"category":["threat"]}}"#,
        }));
        parse_json_field_to_root(&mut event, "message", true).expect("the merge succeeds");

        assert_eq!(event.get_str("event.kind"), Some("enrichment"));
        assert_eq!(event.get("event.category"), Some(&json!(["threat"])));
    }

    /// Without `merge` the strategy is `replace`, which is a whole-key putAll.
    #[test]
    fn a_root_replace_overwrites_the_whole_key() {
        let mut event = Event::new(json!({
            "event": { "kind": "enrichment" },
            "message": r#"{"event":{"category":["threat"]}}"#,
        }));
        parse_json_field_to_root(&mut event, "message", false).expect("the replace succeeds");

        assert_eq!(event.get_str("event.kind"), None);
        assert_eq!(event.get("event.category"), Some(&json!(["threat"])));
    }

    // --- fingerprint ---

    /// Every digest here came back from Elasticsearch 9.2.2 over
    /// `_ingest/pipeline/_simulate`, so the case list is the engine's answer
    /// and not a restatement of the code below it.
    #[test]
    fn the_fingerprint_matches_the_engine() {
        for (value, want) in [
            (
                json!({ "user": { "goog-gke-node": "" } }),
                "vP7l3YwKK9Mr+96HYpEj/Of6zVI=",
            ),
            (json!("abc"), "3TdC7BpNKltWOitirvf8Skb6bMo="),
            (json!(42), "/sRTDA6PwOI3ZlQA3Smv+XKzX/U="),
            (json!(42.5), "aeqOWcRKjs8fMmJx9bDV3Ii13O8="),
            (json!(true), "PylUZFNni4VZMcF0qX1sCJS49UY="),
            (json!(false), "msUh4y+OGUc7yRThr4rkI6bYwSI="),
            (
                json!(["a", "b", 1, 2.5, true]),
                "woDd6Sys2NjwMnAHPgls6Q9G5vw=",
            ),
            // Sorted keys, so a different insertion order is the same digest.
            (
                json!({ "z": 1, "a": 2, "m": 3 }),
                "iVtWh2nj2Y2tfu/JYNpbouUPATs=",
            ),
            (
                json!({ "a": { "b": { "c": "d" } } }),
                "hFYqlDQ7WMyVT3I/OBPd9TbFOik=",
            ),
            (json!({ "k": null }), "yW/bSvwAiTeESSxhjDcr21ekMsM="),
            (
                json!({ "a": null, "b": "c" }),
                "K3hlNi1Cczj7yiVlzt9Gjdx2hfA=",
            ),
            (json!(2_147_483_647), "u2sHUJ3ZGXJ0H+atgiAL4cKp9VI="),
            // Past an int, so eight bytes rather than four.
            (json!(2_147_483_648_i64), "7UBBR8UYA5FYijlBTjXWJjJ5tsw="),
            (json!(-2_147_483_648_i64), "+gVtPuvxhZqLcC0lINP4eZE86Nc="),
            (json!(1_234_567_890_123_i64), "rPjo3pVCgwPhGBtFWVE4OG1VNxE="),
            (
                json!({ "n": [{ "x": 1 }, { "y": "z" }] }),
                "71TTrLlh4rOvdr2I74vczknw9H4=",
            ),
            // A container writes no marker, so an empty one hashes as no bytes.
            (json!({}), "2jmj7l5rSw0yVb/vlWAYkK/YBwk="),
            (json!([]), "2jmj7l5rSw0yVb/vlWAYkK/YBwk="),
        ] {
            assert_eq!(
                fingerprint_default(std::slice::from_ref(&value)),
                want,
                "{value}"
            );
        }
    }

    /// Every method the catalogue asks for, over the same six payloads, and
    /// every digest read back off Elasticsearch 9.2.2.
    #[test]
    fn every_method_matches_the_engine() {
        let probes = [
            json!("abc"),
            json!(""),
            json!(42),
            json!({ "user": { "goog-gke-node": "" } }),
            json!(["a", "b", 1, 2.5, true]),
            json!("the quick brown fox jumps over the lazy dog, twice over"),
        ];
        for (method, wanted) in [
            (
                "SHA-1",
                [
                    "3TdC7BpNKltWOitirvf8Skb6bMo=",
                    "W6k8nbDP+T9StSHXQg5D9u2ieE8=",
                    "/sRTDA6PwOI3ZlQA3Smv+XKzX/U=",
                    "vP7l3YwKK9Mr+96HYpEj/Of6zVI=",
                    "woDd6Sys2NjwMnAHPgls6Q9G5vw=",
                    "6qWlPxLu0S4oZHkpS54dFw/JsrI=",
                ],
            ),
            (
                "SHA-256",
                [
                    "YJ9uNtJAVYUYjVz9dh9AfHzEan0/MUyIJwRp3eMV/NE=",
                    "bjQLnP+zepicpUTmu3gKLHiQHT+zNzh2hRGjBhevoB0=",
                    "8INMiB4uAAkzNgEyKXFeZ1EzBs5RBqnRqwEnMzUYU4A=",
                    "PFusDdBOVhwfy4tmRF8BhsAPYPiiNT/iUFXkyod+nUQ=",
                    "v6oE/OluPilqemIkARAcnDwLiGhjHTzLI1FFRRajc4U=",
                    "em2xIq3u1Py5SElyVe5rV/U5MeZ4nXWE+4dpKdcTVvo=",
                ],
            ),
            (
                "MurmurHash3",
                [
                    "fLPgJ47SvqixVKJpLWJP8Q==",
                    "RhCr5W7/XLVRYi2qePg1gw==",
                    "sRR5d4WUqD/w5xTps9osGA==",
                    "FjmoeN/lClaJjOJ9llCalg==",
                    "sDEqQ+MjnXsNTNY5jvWXeA==",
                    "TKbYelInHjaOI4MTotTy9w==",
                ],
            ),
        ] {
            for (value, want) in probes.iter().zip(wanted) {
                assert_eq!(
                    fingerprint_with(std::slice::from_ref(value), method, ""),
                    Ok(want.to_string()),
                    "{method} over {value}"
                );
            }
        }
    }

    /// The salt is prepended to the payload, whatever the method.
    #[test]
    fn a_salt_prefixes_the_payload() {
        assert_eq!(
            fingerprint_with(&[json!("abc")], "SHA-256", "pepper"),
            Ok("5mj1sW5EFQ22O56c7nfHHHJvLcf2YjtsmhatUq+Ntr0=".to_string())
        );
        assert_eq!(
            fingerprint_with(&[json!("abc")], "MurmurHash3", "pepper"),
            Ok("3g8ZwiWpayzFDS7mEm9BvQ==".to_string())
        );
    }

    /// A method with no implementation is named rather than silently wrong.
    #[test]
    fn an_unsupported_method_is_an_error() {
        assert!(fingerprint_with(&[json!("abc")], "MD5", "").is_err());
    }

    /// Two fields hash as one payload, so where they split does not vanish.
    #[test]
    fn two_fields_are_not_one_concatenated_string() {
        assert_eq!(
            fingerprint_default(&[json!("ab"), json!("c")]),
            "RJTTsHYwQbpBCX3TwVt+qKFyjSU="
        );
        assert_eq!(
            fingerprint_default(&[json!("a"), json!("bc")]),
            "fBBN16RIC/4tsZ7sbZHgFYHPJfM="
        );
        assert_ne!(
            fingerprint_default(&[json!("abc")]),
            fingerprint_default(&[json!("ab"), json!("c")])
        );
    }

    // --- condition_eq ---

    /// Two maps holding the same thing are still two wrappers, so a
    /// conditional reads them as different.
    #[test]
    fn two_equal_containers_are_not_equal_in_a_condition() {
        let same = json!({ "project_id": "p", "region": "r", "zone": "z" });
        assert!(!condition_eq(Some(&same), Some(&same.clone())));
        assert!(!condition_eq(Some(&json!([1, 2])), Some(&json!([1, 2]))));
    }

    /// Scalars are not wrapped, so they compare on value, and Painless reads
    /// an absent field and an explicit null as one.
    #[test]
    fn scalars_and_nulls_compare_on_value() {
        assert!(condition_eq(Some(&json!("a")), Some(&json!("a"))));
        assert!(!condition_eq(Some(&json!("a")), Some(&json!("b"))));
        assert!(condition_eq(None, Some(&Value::Null)));
        assert!(condition_eq(None, None));
        assert!(!condition_eq(Some(&json!("a")), None));
    }

    // --- dot_expander ---

    /// A dotted key becomes the nested path it spells, and the others are
    /// carried across untouched.
    #[test]
    fn a_dotted_key_expands_into_objects() {
        let mut event = Event::new(json!({
            "aws.cloudwatch.namespace": "AWS/EC2",
            "aws.ec2.metrics.CPUUtilization.avg": 42,
            "message": "left alone",
        }));
        dot_expand(&mut event, "", "*").unwrap();
        assert_eq!(event.get_str("aws.cloudwatch.namespace"), Some("AWS/EC2"));
        assert_eq!(
            event.get("aws.ec2.metrics.CPUUtilization.avg"),
            Some(&json!(42))
        );
        assert_eq!(event.get_str("message"), Some("left alone"));
        // Nested for real, not still a flat key.
        assert!(event.get("aws").is_some_and(|v| v.is_object()));
    }

    /// Naming ONE field expands that key and leaves the rest flat.
    #[test]
    fn a_named_field_expands_alone() {
        let mut event = Event::new(json!({"a.b": 1, "c.d": 2}));
        dot_expand(&mut event, "", "a.b").unwrap();
        assert_eq!(event.get("a.b"), Some(&json!(1)));
        assert!(event.get("a").is_some_and(|v| v.is_object()));
        assert!(event.as_value().get("c.d").is_some(), "c.d stays flat");
    }

    /// Expanding SIBLINGS one at a time must not lose the earlier one.
    ///
    /// A pipeline names one field per `dot_expander`, so the second call finds
    /// a nested container already there. zeek writes `id.orig_h` before
    /// `id.orig_p`, which put the nested `id` AFTER the still-dotted key --
    /// and rebuilding then overwrote what the expansion had just built.
    /// `source.address` disappeared on ~30 of its streams.
    #[test]
    fn expanding_siblings_in_turn_keeps_them_all() {
        let mut event = Event::new(json!({
            "id.orig_h": "192.168.86.167", "id.orig_p": 38339,
            "id.resp_h": "192.168.86.1", "id.resp_p": 53
        }));
        // The pipeline's own order: the ports and the responder expand around
        // the originator, and none of the four may be lost.
        for field in ["id.orig_p", "id.orig_h", "id.resp_h", "id.resp_p"] {
            dot_expand(&mut event, "", field).unwrap();
        }

        assert_eq!(event.get_str("id.orig_h"), Some("192.168.86.167"));
        assert_eq!(event.get("id.orig_p"), Some(&json!(38339)));
        assert_eq!(event.get_str("id.resp_h"), Some("192.168.86.1"));
        assert_eq!(event.get("id.resp_p"), Some(&json!(53)));
        // One nested container, not four flat keys left behind.
        assert!(event.as_value().get("id.orig_h").is_none());
    }

    /// A container with no dotted key is left exactly as it was, without the
    /// deep clone the rebuild would otherwise cost on every event.
    #[test]
    fn a_container_with_no_dotted_key_is_untouched() {
        let before = json!({"message": "plain", "event": {"action": "x"}});
        let mut event = Event::new(before.clone());
        dot_expand(&mut event, "", "*").unwrap();
        assert_eq!(event.as_value(), &before);
    }

    /// Scoped to a path, and a path that is not there is not an error.
    #[test]
    fn a_scoped_expansion_only_touches_its_own_object() {
        let mut event = Event::new(json!({"json": {"a.b": 1}, "top.level": 2}));
        dot_expand(&mut event, "json", "*").unwrap();
        assert_eq!(event.get("json.a.b"), Some(&json!(1)));
        assert!(
            event.as_value().get("top.level").is_some(),
            "the root is out of scope"
        );

        dot_expand(&mut event, "absent", "*").unwrap();
    }

    // --- uri_parts: the java.net.URI behaviours the corpus pinned ---

    /// Verbatim from the umbrella corpus: the raw query is double-encoded
    /// and Elasticsearch emits it decoded ONCE.
    #[test]
    fn a_query_is_percent_decoded_once() {
        let mut event = Event::new(json!({ "src": "http://h/p?Extra=%255b%2522x%2522%255d" }));
        assert!(uri_parts(&mut event, "src", "url", false, false).unwrap());
        assert_eq!(event.get("url.query"), Some(&json!("Extra=%5b%22x%22%5d")));
    }

    /// Verbatim from the cloudfront corpus: `.tld` is not on the Public Suffix
    /// List, and Elasticsearch writes nothing rather than inventing a
    /// registration under it.
    #[test]
    fn an_unlisted_top_level_domain_registers_nothing() {
        assert!(registered_domain_lookup("domain.tld").is_none());
        assert!(registered_domain_lookup("host.invalidtld").is_none());
        assert!(registered_domain_lookup("localhost").is_none());
    }

    /// A two-label PRIVATE entry lands on the same split whichever half of the
    /// list is read, so it stays on the ICANN path: the corpus has
    /// Elasticsearch registering `akamaized.net` under `net`.
    #[test]
    fn a_private_suffix_keeps_the_two_label_split() {
        let result = registered_domain_lookup("static-s-msn-com.akamaized.net").expect("known");
        assert_eq!(result.registered_domain.as_deref(), Some("akamaized.net"));
        assert_eq!(result.top_level_domain, "net");
        assert_eq!(result.subdomain.as_deref(), Some("static-s-msn-com"));
    }

    /// Verbatim from the `microsoft_dnsserver` audit corpus: a DNS query name
    /// arrives uppercase. The list is lowercase and the lookup ignores case,
    /// but the SUBDOMAIN is cut from the name as it arrived -- so the
    /// registered domain, which came off the list, does not end the original
    /// text and no subdomain is written at all.
    #[test]
    fn an_uppercase_name_registers_without_a_subdomain() {
        let result = registered_domain_lookup("B.ROOT-SERVERS.NET").expect("the suffix is listed");
        assert_eq!(
            result.registered_domain.as_deref(),
            Some("root-servers.net")
        );
        assert_eq!(result.top_level_domain, "net");
        assert_eq!(result.subdomain, None);

        // The same name in lowercase does get one.
        let lower = registered_domain_lookup("b.root-servers.net").expect("the suffix is listed");
        assert_eq!(lower.registered_domain.as_deref(), Some("root-servers.net"));
        assert_eq!(lower.subdomain.as_deref(), Some("b"));
    }

    /// A PRIVATE entry of three labels or more IS the registered domain, with
    /// its own first label peeled off as the top-level domain. Both cases are
    /// verbatim from the route53 corpus.
    #[test]
    fn a_long_private_suffix_is_the_registered_domain() {
        let short = registered_domain_lookup("ec2-instance-connect.us-east-1.amazonaws.com")
            .expect("known");
        assert_eq!(
            short.registered_domain.as_deref(),
            Some("us-east-1.amazonaws.com")
        );
        assert_eq!(short.top_level_domain, "amazonaws.com");
        assert_eq!(short.subdomain.as_deref(), Some("ec2-instance-connect"));

        let long = registered_domain_lookup(
            "amazonlinux-2-repos-us-east-1.s3.dualstack.us-east-1.amazonaws.com",
        )
        .expect("known");
        assert_eq!(
            long.registered_domain.as_deref(),
            Some("s3.dualstack.us-east-1.amazonaws.com")
        );
        assert_eq!(long.top_level_domain, "dualstack.us-east-1.amazonaws.com");
        assert_eq!(
            long.subdomain.as_deref(),
            Some("amazonlinux-2-repos-us-east-1")
        );
    }

    /// An ICANN suffix IS honoured whole -- reverse DNS is the case that needs
    /// it, and `co.uk` is the same pattern.
    #[test]
    fn an_icann_suffix_is_honoured_whole() {
        let reverse = registered_domain_lookup("211.52.31.172.in-addr.arpa").expect("known");
        assert_eq!(
            reverse.registered_domain.as_deref(),
            Some("172.in-addr.arpa")
        );
        assert_eq!(reverse.top_level_domain, "in-addr.arpa");
        assert_eq!(reverse.subdomain.as_deref(), Some("211.52.31"));

        let uk = registered_domain_lookup("a.example.co.uk").expect("known");
        assert_eq!(uk.registered_domain.as_deref(), Some("example.co.uk"));
        assert_eq!(uk.top_level_domain, "co.uk");
        assert_eq!(uk.subdomain.as_deref(), Some("a"));
    }

    /// Against Elasticsearch 9.2.2's `registered_domain`, from
    /// `_ingest/pipeline/_simulate`: a bare public suffix is the top-level
    /// domain with nothing registered, and a trailing dot writes nothing.
    #[test]
    fn a_bare_suffix_and_a_trailing_dot_match_elasticsearch() {
        for (name, top_level) in [("co.uk", "co.uk"), ("com", "com"), ("CO.UK", "co.uk")] {
            let result = registered_domain_lookup(name).expect("a listed suffix");
            assert_eq!(result.top_level_domain, top_level, "{name}");
            assert_eq!(result.registered_domain, None, "{name}");
            assert_eq!(result.subdomain, None, "{name}");
        }
        for name in ["example.com.", ".", "co.uk."] {
            assert!(registered_domain_lookup(name).is_none(), "{name}");
        }
    }

    /// A name that is a private entry itself splits at its last label.
    #[test]
    fn a_bare_private_suffix_splits_at_its_last_label() {
        let result = registered_domain_lookup("s3.amazonaws.com").expect("listed");
        assert_eq!(result.registered_domain.as_deref(), Some("amazonaws.com"));
        assert_eq!(result.top_level_domain, "com");
        assert_eq!(result.subdomain.as_deref(), Some("s3"));
    }

    #[test]
    fn a_two_label_name_has_no_subdomain() {
        let result = registered_domain_lookup("example.com").expect("a known suffix");
        assert_eq!(result.registered_domain.as_deref(), Some("example.com"));
        assert_eq!(result.top_level_domain, "com");
        assert_eq!(result.subdomain, None);
    }

    /// A malformed escape fails java.net.URI wholesale, so the raw text is
    /// what the java.net.URL fallback -- which decodes nothing -- keeps.
    #[test]
    fn a_query_that_will_not_decode_is_kept_raw() {
        let mut event = Event::new(json!({ "src": "http://h/p?bad=%ZZ" }));
        assert!(uri_parts(&mut event, "src", "url", false, false).unwrap());
        assert_eq!(event.get("url.query"), Some(&json!("bad=%ZZ")));
    }

    /// Verbatim from the elb corpus: a space fails java.net.URI and the `80-`
    /// port fails the java.net.URL fallback's `Integer.parseInt`, so
    /// Elasticsearch writes NO url parts at all.
    #[test]
    fn a_url_neither_java_parser_takes_writes_nothing() {
        let mut event =
            Event::new(json!({ "src": "http://internal-service-alb.example.com:80-/ " }));
        assert!(!uri_parts(&mut event, "src", "url", true, false).unwrap());
        assert!(event.get("url.scheme").is_none());
        assert!(event.get("url.original").is_none());

        // The space alone still goes through the URL fallback.
        let mut spaced = Event::new(json!({ "src": "http://h/a b" }));
        assert!(uri_parts(&mut spaced, "src", "url", false, false).unwrap());
        assert_eq!(spaced.get("url.path"), Some(&json!("/a b")));
    }

    /// A URL with an authority and no path gets `path: ""`, which is what
    /// java.net.URI's getPath returns and the processor writes.
    #[test]
    fn a_pathless_url_with_a_host_writes_an_empty_path() {
        let mut event = Event::new(json!({ "src": "http://example.com?q=1" }));
        assert!(uri_parts(&mut event, "src", "url", false, false).unwrap());
        assert_eq!(event.get("url.path"), Some(&json!("")));

        // A pure relative reference with no path still writes nothing.
        let mut event = Event::new(json!({ "src": "?q=1" }));
        assert!(uri_parts(&mut event, "src", "url", false, false).unwrap());
        assert_eq!(event.get("url.path"), None);
    }

    // --- foreach_array ---

    /// The happy path: every element moves through `_ingest._value`, the
    /// mutated list lands back on the field, and `_ingest` is gone.
    #[test]
    fn foreach_array_rebuilds_the_field_from_the_mutated_elements() {
        let mut event = Event::new(json!({ "tags": ["a", "b"] }));
        foreach_array(&mut event, "tags", |event| {
            let text = event.get_str("_ingest._value").unwrap().to_uppercase();
            event.set("_ingest._value", text)
        })
        .unwrap();
        assert_eq!(event.as_value(), &json!({ "tags": ["A", "B"] }));
    }

    /// A MAP is a foreach too: the key and the value are both exposed, and the
    /// map is rebuilt from what the body leaves in them. mimecast's attachment
    /// hashes arrive that way, and skipping the map lost every one.
    #[test]
    fn foreach_array_walks_a_map_by_key_and_value() {
        let mut event = Event::new(json!({ "hash": { "sha1": "aa", "md5": "bb" } }));
        let mut seen: Vec<String> = Vec::new();
        foreach_array(&mut event, "hash", |event| {
            seen.push(event.get_str("_ingest._key").unwrap().to_string());
            let text = event.get_str("_ingest._value").unwrap().to_uppercase();
            event.set("_ingest._value", text)
        })
        .unwrap();

        assert_eq!(
            event.as_value(),
            &json!({ "hash": { "sha1": "AA", "md5": "BB" } })
        );
        assert_eq!(seen, ["sha1", "md5"]);
    }

    /// A value that is not an array is a no-op, exactly as the inline
    /// `if let Some(Value::Array(..))` was -- and it is NOT removed.
    #[test]
    fn foreach_array_leaves_a_non_array_alone() {
        let mut event = Event::new(json!({ "tags": "scalar" }));
        foreach_array(&mut event, "tags", |_| {
            panic!("the body must not run");
        })
        .unwrap();
        assert_eq!(event.as_value(), &json!({ "tags": "scalar" }));
    }

    /// A body that fails part-way leaves the processed prefix, the failing
    /// element -- still exposed at `_ingest._value` -- and the untouched
    /// rest, all back in the field.
    #[test]
    fn foreach_array_restores_the_field_when_the_body_fails() {
        let mut event = Event::new(json!({ "tags": ["a", "bad", "c"] }));
        let error = foreach_array(&mut event, "tags", |event| {
            let text = event.get_str("_ingest._value").unwrap().to_string();
            if text == "bad" {
                return Err(crate::TransformError::FieldNotFound { path: text });
            }
            event.set("_ingest._value", text.to_uppercase())
        })
        .unwrap_err();
        assert!(error.to_string().contains("bad"));
        assert_eq!(event.get("tags"), Some(&json!(["A", "bad", "c"])));
        assert_eq!(event.get("_ingest._value"), Some(&json!("bad")));
    }

    /// An inner loop that fails under `ignore_failure` writes back into the
    /// element the outer loop is on, and leaves that element in place, for an
    /// inner array and an inner map alike.
    #[test]
    fn a_failing_nested_foreach_puts_the_enclosing_element_back() {
        for inner in [json!(["ok", "bad"]), json!({ "a": "ok", "b": "bad" })] {
            let mut event = Event::new(json!({ "findings": [{ "id": 1, "inner": inner }] }));
            foreach_array(&mut event, "findings", |event| {
                let ignored = foreach_array(event, "_ingest._value.inner", |event| {
                    if event.get_str("_ingest._value") == Some("bad") {
                        return Err(crate::TransformError::FieldNotFound { path: "bad".into() });
                    }
                    event.set("_ingest._value", "OK")
                });
                assert!(ignored.is_err(), "the inner body failed");
                Ok(())
            })
            .unwrap();

            let finding = event.get("findings").and_then(|f| f.get(0)).cloned();
            let finding = finding.unwrap_or_default();
            assert_eq!(
                finding.get("id"),
                Some(&json!(1)),
                "outer element lost: {event:?}"
            );
            assert!(
                finding.get("inner").is_some(),
                "inner field lost: {event:?}"
            );
            assert_eq!(event.get("_ingest"), None, "scope left behind: {event:?}");
        }
    }

    /// An empty array still clears the loop's own `_ingest._value` and writes
    /// the field back, which is what the inline loop did.
    #[test]
    fn foreach_array_handles_an_empty_array() {
        let mut event = Event::new(json!({ "tags": [] }));
        foreach_array(&mut event, "tags", |_| Ok(())).unwrap();
        assert_eq!(event.as_value(), &json!({ "tags": [] }));
    }

    /// The loop drops only its own key. `_ingest` also carries
    /// `_grok_match_index`, which a pipeline that asks for it BRANCHES on --
    /// removing the whole container took that answer with it.
    #[test]
    fn foreach_array_keeps_the_rest_of_the_ingest_metadata() {
        let mut event = Event::new(json!({
            "tags": ["a", "b"],
            "_ingest": { "_grok_match_index": 2 },
        }));
        foreach_array(&mut event, "tags", |event| {
            let text = event.get_str("_ingest._value").unwrap().to_string();
            event.set("_ingest._value", text.to_uppercase())
        })
        .unwrap();

        assert_eq!(event.get("tags"), Some(&json!(["A", "B"])));
        assert_eq!(event.get("_ingest._grok_match_index"), Some(&json!(2)));
        assert_eq!(event.get("_ingest._value"), None);

        // With nothing else left in it the container still goes, so a
        // document that never had one does not grow an empty `_ingest`.
        let mut bare = Event::new(json!({ "tags": ["a"] }));
        foreach_array(&mut bare, "tags", |_| Ok(())).unwrap();
        assert_eq!(bare.as_value(), &json!({ "tags": ["a"] }));
    }

    // --- parse_json_field ---

    /// An absent field is a no-op, which is what the old inline `if let` did.
    #[test]
    fn parse_json_field_skips_an_absent_field() {
        let mut event = Event::new(json!({ "other": 1 }));
        parse_json_field(&mut event, "message", "json").unwrap();
        assert_eq!(event.as_value(), &json!({ "other": 1 }));
    }

    /// A field that will not parse is the processor's failure, naming the
    /// field and keeping the wording the generated `on_failure` blocks wrote.
    #[test]
    fn parse_json_field_fails_with_the_inline_blocks_wording() {
        let mut event = Event::new(json!({ "message": "{not json" }));
        let err = parse_json_field(&mut event, "message", "json").unwrap_err();
        let text = err.to_string();
        assert!(text.contains("message"), "{text}");
        assert!(text.contains("failed to parse JSON:"), "{text}");
    }

    /// The parsed object lands whole on the target.
    #[test]
    fn parse_json_field_writes_the_target() {
        let mut event = Event::new(json!({ "message": r#"{"a": [1, 2]}"# }));
        parse_json_field(&mut event, "message", "json").unwrap();
        assert_eq!(event.get("json"), Some(&json!({ "a": [1, 2] })));
    }

    /// A container is the processor's FAILURE, not an absent field.
    ///
    /// Elasticsearch coerces with `Object::toString` and Java spells a map
    /// `{format=simple, content=...}`, which Jackson will not parse. Reading
    /// the field with `get_string` answered `None` here and took the absent
    /// branch, so the processor silently succeeded on data it never parsed and
    /// `on_failure` never ran. `atlassian_cloud`'s `message` is exactly this.
    #[test]
    fn parse_json_field_declines_a_container() {
        for value in [json!({ "format": "simple" }), json!(["a", "b"])] {
            let mut event = Event::new(json!({ "message": value.clone() }));
            let err = parse_json_field(&mut event, "message", "json").unwrap_err();
            let text = err.to_string();
            assert!(text.contains("message"), "{value}: {text}");
            assert!(text.contains("not JSON text"), "{value}: {text}");
            // Nothing was written, and the field it could not read is intact.
            assert_eq!(event.get("json"), None, "{value}");
            assert_eq!(event.get("message"), Some(&value));
        }
    }

    /// A number, a boolean and null render as their own JSON spelling, so
    /// Elasticsearch's stringify-then-parse hands the same value back. We pass
    /// it through, which is that round trip without the allocation.
    #[test]
    fn parse_json_field_passes_a_scalar_through() {
        for value in [json!(42), json!(-1.5), json!(true), json!(null)] {
            let mut event = Event::new(json!({ "message": value.clone() }));
            parse_json_field(&mut event, "message", "json").unwrap();
            assert_eq!(event.get("json"), Some(&value));
        }
    }

    /// Verbatim from `testdata/compat/vectra_detect/log/test-host-scoring`:
    /// three events send `""` for the detection profile, and failing them cost
    /// each one an `error.message` and a `pipeline_error` Elasticsearch does
    /// not raise.
    #[test]
    fn parse_json_field_reads_empty_text_as_null() {
        for text in ["", "   ", "\n"] {
            let mut event = Event::new(json!({ "message": text }));
            parse_json_field(&mut event, "message", "json").unwrap();
            assert_eq!(event.get("json"), Some(&Value::Null), "{text:?}");
        }
    }

    /// `add_to_root` reads the field the same way, so a container declines
    /// there too rather than merging an object it never parsed.
    #[test]
    fn parse_json_field_to_root_declines_a_container() {
        let mut event = Event::new(json!({ "message": { "a": 1 } }));
        let err = parse_json_field_to_root(&mut event, "message", false).unwrap_err();
        assert!(err.to_string().contains("not JSON text"), "{err}");
        assert_eq!(event.get("a"), None);
    }

    /// A scalar parses to something that is not an object, which is the
    /// `add_to_root` failure Elasticsearch already raises.
    #[test]
    fn parse_json_field_to_root_declines_a_scalar() {
        let mut event = Event::new(json!({ "message": 42 }));
        let err = parse_json_field_to_root(&mut event, "message", false).unwrap_err();
        assert!(err.to_string().contains("non-object root"), "{err}");
    }

    /// An absent field stays a no-op on the root path as well -- the branch a
    /// container used to share with it.
    #[test]
    fn parse_json_field_to_root_skips_an_absent_field() {
        let mut event = Event::new(json!({ "other": 1 }));
        parse_json_field_to_root(&mut event, "message", false).unwrap();
        assert_eq!(event.as_value(), &json!({ "other": 1 }));
    }

    /// Verbatim from `proofpoint_on_demand/message`, which converts a LIST of
    /// suborg recipients to string. Rendering the array whole gave the string
    /// `["0"]`, which the pipeline's own sentinel pass does not recognise.
    #[test]
    fn convert_walks_an_array_element_by_element() {
        assert_eq!(
            convert_value(&json!([0, 1]), "string").unwrap(),
            json!(["0", "1"])
        );
        assert_eq!(
            convert_value(&json!(["7", "8"]), "long").unwrap(),
            json!([7, 8])
        );
    }

    /// One bad member fails the whole conversion, which is where Elastic
    /// throws and the processor's `on_failure` runs.
    #[test]
    fn one_unconvertible_member_fails_the_array() {
        assert!(convert_value(&json!(["7", "not a number"]), "long").is_err());
    }

    /// A CONTAINER converts through Java's `String.valueOf`, so it renders
    /// `{k=v, k=v}` with the members in Java's hash order -- not its JSON.
    ///
    /// Verbatim from `qualys_was/vulnerability/test-verbose-findings`, whose
    /// `result_list_text` Elasticsearch wrote with `offset` ahead of `length`
    /// though the document carries them the other way round.
    #[test]
    fn a_container_converts_to_java_text_and_not_to_json() {
        assert_eq!(
            convert_value(
                &json!([{ "payloadResponse": { "length": 25, "offset": 271 } }]),
                "string"
            )
            .unwrap(),
            json!(["{payloadResponse={offset=271, length=25}}"])
        );
        assert_eq!(
            convert_value(&json!({ "a": ["x", 1], "b": null }), "string").unwrap(),
            json!("{a=[x, 1], b=null}")
        );
    }

    /// Verbatim from the compat corpus: `m365_defender/event/test-device`
    /// carries both the fingerprint's input and the digest Elasticsearch
    /// wrote, so this pins the encoding rather than describing it.
    #[test]
    fn the_default_fingerprint_is_base64_sha1_over_nul_delimited_values() {
        let value = json!("4248|2022-11-07T17:07:41.698Z|de6509d550e605faf3bbeac0905ab9590fe12345");
        assert_eq!(
            fingerprint_default(std::slice::from_ref(&value)),
            "utLjuzbrOqM8u+fh65n5nL10vuE="
        );
    }

    /// A string is hashed as its own text, quotes excluded -- and a NUMBER is
    /// hashed as its bytes, so the two never collide however alike they read.
    #[test]
    fn a_string_and_the_number_it_spells_differ() {
        assert_ne!(
            fingerprint_default(&[json!("4248")]),
            fingerprint_default(&[json!(4248)]),
        );
        assert_eq!(
            fingerprint_default(&[json!("42")]),
            "mV7xHXro5tXMlz9d1arNzS3QkcQ="
        );
        assert_eq!(
            fingerprint_default(&[json!(42)]),
            "/sRTDA6PwOI3ZlQA3Smv+XKzX/U="
        );
    }

    /// A space before the quote of a field that itself holds commas, in a line
    /// laid out as Cisco Umbrella documents its DNS log, with invented values.
    #[test]
    fn a_gap_before_a_quote_closes_so_the_field_reads_as_quoted() {
        let line = r#""2026-03-04 05:06:07","WS-SYN-01","WS-SYN-01,Synthetic Site", "192.0.2.50","203.0.113.5","Allowed","1 (A)","NOERROR","www.example.com.","Software/Technology,Business Services""#;
        assert!(line.contains(r#"", ""#), "{line}");

        let closed = csv_close_quote_gap(line, ',', '"');
        assert_eq!(closed, line.replace(r#"", ""#, r#"",""#), "{line}");
    }

    /// Whitespace that is part of a value is content, not a gap.
    #[test]
    fn whitespace_inside_a_field_is_left_alone() {
        for line in [
            r#""a"," spaced value ","b""#,
            "a, spaced value ,b",
            r#""a", b c,"d""#,
        ] {
            assert_eq!(csv_close_quote_gap(line, ',', '"'), line, "{line}");
        }
    }

    /// A line with nothing to close is returned borrowed.
    #[test]
    fn a_line_with_no_gap_is_not_reallocated() {
        let line = r#""a","b","c""#;
        assert!(matches!(
            csv_close_quote_gap(line, ',', '"'),
            std::borrow::Cow::Borrowed(_)
        ));
    }

    /// A delimiter inside a quoted field does not open a new one.
    #[test]
    fn a_quoted_delimiter_does_not_start_a_field() {
        let line = r#""a,  b", "c""#;
        assert_eq!(csv_close_quote_gap(line, ',', '"'), r#""a,  b","c""#);
    }

    // --- duplicate grok capture names ---

    /// Verbatim from `pipelines/cisco/ios/default.yml`. Java takes one field
    /// name in several alternation branches; Rust's engine rejects a duplicate
    /// group name outright, so the whole pattern failed to compile and the
    /// `BADAUTH` grok matched nothing on eighteen events.
    #[test]
    fn a_field_named_twice_compiles_and_both_branches_write_it() {
        let pattern = r"from %{DATA:source.address}(\(%{INT:source.port}\)|\:%{INT:source.port})";
        let (expanded, field_map, _) = grok_to_regex_typed(pattern);

        let re = regex::Regex::new(&expanded).expect("a repeated field name still compiles");
        assert_eq!(
            field_map.values().filter(|p| *p == "source.port").count(),
            2,
            "both groups must point at the same field"
        );

        for input in ["from 192.168.0.1(64999)", "from 192.168.0.1:64999"] {
            let caps = re.captures(input).unwrap_or_else(|| panic!("{input}"));
            let port = field_map
                .iter()
                .filter(|(_, path)| *path == "source.port")
                .find_map(|(group, _)| caps.name(group))
                .unwrap_or_else(|| panic!("{input}"));
            assert_eq!(port.as_str(), "64999", "{input}");
        }
    }

    /// Verbatim from `pipelines/cisco/meraki/events.yml`, where the subtree a
    /// rename reads is named by the event's own subtype.
    #[test]
    fn resolve_path_names_a_field_from_the_document() {
        let event = Event::new(json!({
            "cisco_meraki": { "event_subtype": "disassociation" },
        }));

        assert_eq!(
            resolve_path(
                &event,
                "cisco_meraki.{{{cisco_meraki.event_subtype}}}.client_mac"
            )
            .as_deref(),
            Some("cisco_meraki.disassociation.client_mac")
        );
    }

    /// A reference that resolves to nothing would build a path with an empty
    /// segment, which matches no field -- so it is no path at all.
    #[test]
    fn resolve_path_refuses_an_unresolvable_reference() {
        let event = Event::new(json!({ "cisco_meraki": { "event_subtype": "" } }));
        assert_eq!(
            resolve_path(
                &event,
                "cisco_meraki.{{{cisco_meraki.event_subtype}}}.client_mac"
            ),
            None
        );

        let empty = Event::new(json!({}));
        assert_eq!(resolve_path(&empty, "a.{{{missing}}}.b"), None);
    }

    /// A path with no reference in it is itself, and costs nothing to ask for.
    #[test]
    fn resolve_path_passes_a_plain_path_through() {
        let event = Event::new(json!({}));
        assert_eq!(
            resolve_path(&event, "client.mac").as_deref(),
            Some("client.mac")
        );
    }

    /// Mustache spells an escaped reference with two braces and an unescaped
    /// one with three; a field path wants the value either way.
    #[test]
    fn resolve_path_reads_both_brace_forms() {
        let event = Event::new(json!({ "kind": "assoc" }));
        assert_eq!(
            resolve_path(&event, "a.{{kind}}.b").as_deref(),
            Some("a.assoc.b")
        );
        assert_eq!(
            resolve_path(&event, "a.{{{kind}}}.b").as_deref(),
            Some("a.assoc.b")
        );
    }

    // --- uri_parts ---

    /// Every one of these is a real fortinet input paired with what
    /// Elasticsearch 9.2.2 produced for it, taken from `testdata/compat`.
    #[test]
    fn uri_parts_matches_the_captured_elasticsearch_output() {
        let cases: &[(&str, Value)] = &[
            ("/config/", json!({ "path": "/config/" })),
            ("/", json!({ "path": "/" })),
            (
                "http://172.16.200.55/virus/eicar.com",
                json!({
                    "scheme": "http",
                    "domain": "172.16.200.55",
                    "path": "/virus/eicar.com",
                    "extension": "com",
                }),
            ),
            (
                "/ips/sig1.pdf",
                json!({ "path": "/ips/sig1.pdf", "extension": "pdf" }),
            ),
            (
                "/api/v2/monitor/system/usb-log?vdom=root",
                json!({ "path": "/api/v2/monitor/system/usb-log", "query": "vdom=root" }),
            ),
            // The dotted DIRECTORY must not become an extension.
            (
                "/api/v2/cmdb/log.fortianalyzer/setting?vdom=root",
                json!({ "path": "/api/v2/cmdb/log.fortianalyzer/setting", "query": "vdom=root" }),
            ),
            // Neither must a bare hostname, which java.net.URI reads as a
            // relative PATH. m365_defender and zscaler both ship these.
            (
                "subdomain.domain.tld",
                json!({ "path": "subdomain.domain.tld" }),
            ),
            ("url.com", json!({ "path": "url.com" })),
            (
                "https://172.16.200.88/dlp/files/fortiauto.pdf",
                json!({
                    "scheme": "https",
                    "domain": "172.16.200.88",
                    "path": "/dlp/files/fortiauto.pdf",
                    "extension": "pdf",
                }),
            ),
        ];

        for (input, expected) in cases {
            let mut event = Event::new(json!({ "src": input }));
            assert!(uri_parts(&mut event, "src", "url", false, false).unwrap());
            assert_eq!(event.get("url"), Some(expected), "input: {input}");
        }
    }

    #[test]
    fn uri_parts_splits_an_authority_with_credentials_and_a_port() {
        let mut event =
            Event::new(json!({ "src": "https://bob:hunter2@example.com:8443/a?b=1#c" }));
        assert!(uri_parts(&mut event, "src", "url", true, false).unwrap());

        assert_eq!(event.get_str("url.scheme"), Some("https"));
        assert_eq!(event.get_str("url.domain"), Some("example.com"));
        assert_eq!(event.get("url.port"), Some(&json!(8443)));
        assert_eq!(event.get_str("url.user_info"), Some("bob:hunter2"));
        assert_eq!(event.get_str("url.username"), Some("bob"));
        assert_eq!(event.get_str("url.password"), Some("hunter2"));
        assert_eq!(event.get_str("url.path"), Some("/a"));
        assert_eq!(event.get_str("url.query"), Some("b=1"));
        assert_eq!(event.get_str("url.fragment"), Some("c"));
        assert_eq!(
            event.get_str("url.original"),
            Some("https://bob:hunter2@example.com:8443/a?b=1#c")
        );
    }

    /// An IPv6 authority is full of colons, so only the one after the closing
    /// bracket separates the port.
    #[test]
    fn uri_parts_keeps_an_ipv6_host_whole() {
        let mut event = Event::new(json!({ "src": "http://[2001:db8::1]:8080/x" }));
        assert!(uri_parts(&mut event, "src", "url", false, false).unwrap());

        assert_eq!(event.get_str("url.domain"), Some("[2001:db8::1]"));
        assert_eq!(event.get("url.port"), Some(&json!(8080)));

        let mut event = Event::new(json!({ "src": "http://[2001:db8::1]/x" }));
        assert!(uri_parts(&mut event, "src", "url", false, false).unwrap());
        assert_eq!(event.get_str("url.domain"), Some("[2001:db8::1]"));
        assert_eq!(event.get("url.port"), None);
    }

    /// A registry-based authority has no host and no port, however much of it
    /// reads like one.
    ///
    /// teleport ships a mongodb replica set as `db_uri`, and Elasticsearch
    /// wrote its scheme, path and query and neither `url.domain` nor
    /// `url.port`. Splitting at the last colon called `mongo-1:27017,mongo-2`
    /// a host, which then joined `related.hosts` as well.
    #[test]
    fn uri_parts_reports_no_host_for_a_registry_authority() {
        let mut event = Event::new(json!({
            "src": "mongodb://mongo-1:27017,mongo-2:27018/?replicaSet=rs0",
        }));
        assert!(uri_parts(&mut event, "src", "url", true, false).unwrap());

        assert_eq!(event.get("url.domain"), None);
        assert_eq!(event.get("url.port"), None);
        assert_eq!(event.get_str("url.scheme"), Some("mongodb"));
        assert_eq!(event.get_str("url.path"), Some("/"));
        assert_eq!(event.get_str("url.query"), Some("replicaSet=rs0"));
    }

    /// A port that is not a number fails Java's server parse as a WHOLE, so the
    /// host it sits beside is gone too.
    #[test]
    fn uri_parts_drops_the_host_beside_an_unreadable_port() {
        let mut event = Event::new(json!({ "src": "http://example.com:80-/a" }));
        assert!(uri_parts(&mut event, "src", "url", false, false).unwrap());

        assert_eq!(event.get("url.domain"), None);
        assert_eq!(event.get("url.port"), None);
        assert_eq!(event.get_str("url.path"), Some("/a"));
    }

    /// A hostname Java refuses -- an underscore is in no label -- reports no
    /// host either.
    #[test]
    fn uri_parts_refuses_a_hostname_java_refuses() {
        let mut event = Event::new(json!({ "src": "http://my_host.example.com/a" }));
        assert!(uri_parts(&mut event, "src", "url", false, false).unwrap());
        assert_eq!(event.get("url.domain"), None);

        let mut event = Event::new(json!({ "src": "http://host-.example.com/a" }));
        assert!(uri_parts(&mut event, "src", "url", false, false).unwrap());
        assert_eq!(event.get("url.domain"), None);

        // A qualified name's rightmost label has to start with a letter, and
        // two groups are not an IPv4 address either.
        let mut event = Event::new(json!({ "src": "http://a.1/x" }));
        assert!(uri_parts(&mut event, "src", "url", false, false).unwrap());
        assert_eq!(event.get("url.domain"), None);
    }

    /// The forms Java DOES take as a server host, so the gate above cannot be
    /// read as "drop anything unusual".
    #[test]
    fn uri_parts_keeps_every_host_form_java_accepts() {
        for (input, domain) in [
            ("http://localhost:8080/a", "localhost"),
            ("http://example.com./a", "example.com."),
            ("http://a-b.c-d.example/a", "a-b.c-d.example"),
            ("http://010.1.1.1/a", "010.1.1.1"),
            ("http://1a.example/a", "1a.example"),
        ] {
            let mut event = Event::new(json!({ "src": input }));
            assert!(uri_parts(&mut event, "src", "url", false, false).unwrap());
            assert_eq!(event.get_str("url.domain"), Some(domain), "input: {input}");
        }
    }

    /// Java's `L_PATH` is `pchar` plus `;` and `/` and carries no bracket, so
    /// `java.net.URI` throws on one in the PATH and the processor drops to the
    /// `java.net.URL` fallback -- which decodes nothing and knows no host.
    #[test]
    fn uri_parts_refuses_a_bracket_in_the_path() {
        let mut event = Event::new(json!({ "src": "http://example.com/a[1]?q=x%20y" }));
        assert!(uri_parts(&mut event, "src", "url", false, false).unwrap());
        // The URL fallback decodes nothing, which is how the two paths tell
        // each other apart once the URI parse has refused the text.
        assert_eq!(event.get_str("url.query"), Some("q=x%20y"));

        // The QUERY's `L_URIC` does admit a bracket through `reserved`, so the
        // URI parse still holds there and still decodes.
        let mut queried = Event::new(json!({ "src": "http://example.com/a?f[0]=x%20y" }));
        assert!(uri_parts(&mut queried, "src", "url", false, false).unwrap());
        assert_eq!(queried.get_str("url.query"), Some("f[0]=x y"));
    }

    /// `URI$Parser.parse` demands a scheme name in front of the first colon it
    /// meets before any `/`, `?` or `#`, so a relative reference whose first
    /// path segment carries one throws. `ti_threatq` ships exactly that, and
    /// writing nothing is what leaves the source field standing.
    #[test]
    fn uri_parts_refuses_a_colon_in_the_first_path_segment() {
        let mut event = Event::new(json!({ "src": "89.160.20.156:8080/maf.html" }));
        assert!(!uri_parts(&mut event, "src", "url", false, true).unwrap());
        assert!(!event.has("url"));
        assert!(event.has("src"), "the source survives a failed parse");

        // A colon PAST the first slash is inside a path segment Java has
        // already committed to, so it parses.
        let mut relative = Event::new(json!({ "src": "/a/b:c" }));
        assert!(uri_parts(&mut relative, "src", "url", false, false).unwrap());
        assert_eq!(relative.get_str("url.path"), Some("/a/b:c"));
    }

    /// An OPAQUE URI -- a scheme whose scheme-specific part does not start
    /// with `/` -- has no path, host or query in Java at all, so the processor
    /// writes the scheme and nothing else. `google_workspace` ships a
    /// `blob:chrome-extension://...`.
    #[test]
    fn uri_parts_reports_only_the_scheme_of_an_opaque_uri() {
        let mut event = Event::new(json!({
            "src": "blob:chrome-extension://abcdef/1234-5678"
        }));
        assert!(uri_parts(&mut event, "src", "url", true, false).unwrap());
        assert_eq!(event.get_str("url.scheme"), Some("blob"));
        assert_eq!(
            event.get_str("url.original"),
            Some("blob:chrome-extension://abcdef/1234-5678")
        );
        assert_eq!(event.get("url.path"), None);
        assert_eq!(event.get("url.domain"), None);
        assert_eq!(event.get("url.extension"), None);

        // `mailto:` is opaque too, and its address is not a path.
        let mut mail = Event::new(json!({ "src": "mailto:someone@example.com" }));
        assert!(uri_parts(&mut mail, "src", "url", false, false).unwrap());
        assert_eq!(mail.get_str("url.scheme"), Some("mailto"));
        assert_eq!(mail.get("url.path"), None);
    }

    /// A bracket is legal in an AUTHORITY only as an IPv6 literal. Anywhere
    /// else neither the server parse nor `L_REG_NAME` will take it, so the
    /// whole URI throws.
    #[test]
    fn uri_parts_refuses_a_bracket_in_the_authority() {
        // ti_misp ships defanged indicators, and `hxxp` is no protocol the JDK
        // ships a handler for -- so the URL fallback refuses it too and the
        // processor writes nothing at all.
        let mut event = Event::new(json!({ "src": "hxxp://bad[.]example[.]com/malware/drop" }));
        assert!(!uri_parts(&mut event, "src", "url", false, false).unwrap());
        assert!(!event.has("url"));

        // The IPv6 literal is the form that keeps its brackets.
        let mut six = Event::new(json!({ "src": "http://[2001:db8::1]:80/a" }));
        assert!(uri_parts(&mut six, "src", "url", false, false).unwrap());
        assert_eq!(six.get_str("url.domain"), Some("[2001:db8::1]"));

        // A KNOWN protocol still reaches the `java.net.URL` fallback, which is
        // far more forgiving about the host than `java.net.URI` is.
        let mut fallback = Event::new(json!({ "src": "http://exam[ple.com/a" }));
        assert!(uri_parts(&mut fallback, "src", "url", false, false).unwrap());
        assert_eq!(fallback.get_str("url.domain"), Some("exam[ple.com"));
    }

    /// A bracketed host has to BE an IPv6 literal. `java.net.URI` parses the
    /// address inside the brackets and `java.net.URL` runs it through
    /// `isIPv6LiteralAddress`, so neither reading is left and the processor
    /// writes nothing -- `arista_ngfw`'s web filter logs a bracketed v4 host.
    #[test]
    fn uri_parts_refuses_a_bracketed_host_that_is_no_ipv6_address() {
        let mut event = Event::new(json!({
            "src": "http://[81.2.69.142:80]/vendor/phpunit/src/eval-stdin.php"
        }));
        assert!(!uri_parts(&mut event, "src", "url", false, false).unwrap());
        assert!(!event.has("url"));

        // A zone id after the address is still the same form.
        let mut zoned = Event::new(json!({ "src": "http://[fe80::1%25eth0]/a" }));
        assert!(uri_parts(&mut zoned, "src", "url", false, false).unwrap());
        assert_eq!(zoned.get_str("url.domain"), Some("[fe80::1%25eth0]"));
    }

    /// `java.net.URL` walks whitespace off both ends of the spec before it
    /// parses, so netskope's `https:// ` reports an EMPTY host rather than a
    /// host of one space.
    #[test]
    fn uri_parts_trims_the_spec_the_url_fallback_reads() {
        let mut event = Event::new(json!({ "src": "https:// " }));
        assert!(uri_parts(&mut event, "src", "url", true, false).unwrap());
        assert_eq!(event.get("url.domain"), None);
        assert_eq!(event.get_str("url.scheme"), Some("https"));
        // `original` is the field as it stands, not the trimmed spec.
        assert_eq!(event.get_str("url.original"), Some("https:// "));
    }

    /// `getPath` decodes percent escapes once, the way `getQuery` does, so an
    /// encoded traversal reads as the path it names. `f5_bigip`'s asm alert is
    /// the case in the corpus.
    #[test]
    fn uri_parts_decodes_the_path() {
        let mut event = Event::new(json!({
            "src": "http://example.com/admin/..%2F..%2F..%2Fdirectory/file"
        }));
        assert!(uri_parts(&mut event, "src", "url", false, false).unwrap());
        assert_eq!(
            event.get_str("url.path"),
            Some("/admin/../../../directory/file")
        );
    }

    /// The caller runs its `on_failure` on a false return, so a value that is
    /// not a usable string must say so rather than writing an empty subtree.
    #[test]
    fn uri_parts_reports_what_it_could_not_use() {
        let mut event = Event::new(json!({ "src": "", "num": 7 }));
        assert!(!uri_parts(&mut event, "src", "url", false, false).unwrap());
        assert!(!uri_parts(&mut event, "num", "url", false, false).unwrap());
        assert!(!uri_parts(&mut event, "absent", "url", false, false).unwrap());
        assert!(!event.has("url"));
    }

    /// Elasticsearch's processor ends in `setFieldValue(targetField, uriParts)`,
    /// so whatever sat under the target is gone -- ece renames
    /// `query_parameters` to `url.query` first and Elastic's capture has no
    /// `url.query` at all. fortinet writes `url.domain` AFTER its own
    /// `uri_parts`, not before, so nothing needs the subtree kept.
    #[test]
    fn uri_parts_replaces_the_target_rather_than_adding_to_it() {
        let mut event = Event::new(json!({
            "src": "https://elastic.co/config/",
            "url": { "query": "validate_only=false" },
        }));
        assert!(uri_parts(&mut event, "src", "url", false, false).unwrap());

        assert_eq!(event.get("url.query"), None);
        assert_eq!(event.get_str("url.domain"), Some("elastic.co"));
        assert_eq!(event.get_str("url.path"), Some("/config/"));
    }

    /// The field the parse READ goes with the rest where it sits under the
    /// target, which is how ece's `url.origin` leaves the document.
    #[test]
    fn a_source_under_the_target_goes_with_the_replace() {
        let mut event = Event::new(json!({
            "url": { "origin": "https://89.160.20.112:12443/api/v1/deployments" },
        }));
        assert!(uri_parts(&mut event, "url.origin", "url", true, false).unwrap());

        assert_eq!(event.get("url.origin"), None);
        assert_eq!(event.get_i64("url.port"), Some(12443));
        assert_eq!(event.get_str("url.path"), Some("/api/v1/deployments"));
    }

    /// `cisco_meraki`'s security events parse `url` INTO `url`. A string sitting
    /// on the target has to go first -- writing `url.scheme` into a string
    /// fails on that first leaf and every other part is lost with it, which is
    /// how the event ended up with a scalar `url` and no parts at all.
    #[test]
    fn uri_parts_replaces_a_scalar_sitting_on_the_target() {
        let mut event = Event::new(json!({ "url": "http://www.eicar.org/download/eicar.com.txt" }));
        assert!(uri_parts(&mut event, "url", "url", true, false).unwrap());

        assert_eq!(
            event.get_str("url.original"),
            Some("http://www.eicar.org/download/eicar.com.txt")
        );
        assert_eq!(event.get_str("url.scheme"), Some("http"));
        assert_eq!(event.get_str("url.domain"), Some("www.eicar.org"));
        assert_eq!(event.get_str("url.path"), Some("/download/eicar.com.txt"));
        assert_eq!(event.get_str("url.extension"), Some("txt"));
    }

    // --- is_internal_ip ---

    #[test]
    fn internal_ip_rfc1918_class_a() {
        assert!(is_internal_ip("10.0.0.1"));
        assert!(is_internal_ip("10.255.255.255"));
    }

    #[test]
    fn internal_ip_rfc1918_class_b() {
        assert!(is_internal_ip("172.16.0.1"));
        assert!(is_internal_ip("172.31.255.255"));
        assert!(!is_internal_ip("172.32.0.1"));
    }

    #[test]
    fn internal_ip_rfc1918_class_c() {
        assert!(is_internal_ip("192.168.0.1"));
        assert!(is_internal_ip("192.168.255.255"));
    }

    #[test]
    fn internal_ip_loopback() {
        assert!(is_internal_ip("127.0.0.1"));
        assert!(is_internal_ip("::1"));
    }

    #[test]
    fn internal_ip_link_local() {
        assert!(is_internal_ip("169.254.0.1"));
    }

    #[test]
    fn internal_ip_public() {
        assert!(!is_internal_ip("8.8.8.8"));
        assert!(!is_internal_ip("175.16.199.1"));
        assert!(!is_internal_ip("1.1.1.1"));
    }

    #[test]
    fn internal_ip_invalid() {
        assert!(!is_internal_ip("not-an-ip"));
        assert!(!is_internal_ip(""));
    }

    // --- registered_domain_lookup ---

    #[test]
    fn registered_domain_simple() {
        let r = registered_domain_lookup("www.example.com").unwrap();
        assert_eq!(r.registered_domain.as_deref(), Some("example.com"));
        assert_eq!(r.top_level_domain, "com");
        assert_eq!(r.subdomain.as_deref(), Some("www"));
    }

    #[test]
    fn registered_domain_empty() {
        assert!(registered_domain_lookup("").is_none());
    }

    // --- grok_to_regex ---

    #[test]
    fn grok_simple_ip_field() {
        let regex = grok_to_regex("%{IP:source.ip}");
        assert!(regex.contains("(?P<source_ip>"));
    }

    #[test]
    fn grok_field_map_restores_dots() {
        let (_, map) = grok_to_regex_with_map("%{USER:user.name}");
        assert_eq!(map.get("user_name").unwrap(), "user.name");
    }

    #[test]
    fn grok_no_field() {
        let regex = grok_to_regex("%{NOTSPACE}");
        assert!(regex.contains(r"\S+"));
        assert!(!regex.contains("(?P<"));
    }

    #[test]
    fn grok_multiple_patterns() {
        let regex = grok_to_regex("%{IP:src}:%{POSINT:port}");
        assert!(regex.contains("(?P<src>"));
        assert!(regex.contains("(?P<port>"));
    }

    #[test]
    fn grok_unknown_pattern_fallback() {
        let regex = grok_to_regex("%{UNKNOWN_THING:field}");
        assert!(regex.contains(".+?")); // fallback
    }

    /// `%{HOSTNAME}` needs an alphanumeric to open each label and `%{USERNAME}`
    /// does not, which is what makes traefik's `-` placeholder fail the grok
    /// Elasticsearch also fails it on.
    #[test]
    fn a_hostname_is_stricter_than_a_username() {
        let host = regex::Regex::new(&grok_to_regex("^%{HOSTNAME:h}$")).unwrap();
        assert!(!host.is_match("-"));
        assert!(host.is_match("mail-1.example.com"));
        assert!(host.is_match("example.com."));

        let user = regex::Regex::new(&grok_to_regex("^%{USERNAME:u}$")).unwrap();
        assert!(user.is_match("-"));
        assert!(user.is_match("_svc.account"));
    }

    /// `%{IPV4}` may not start or end part-way through a digit run, even behind
    /// a greedy `%{GREEDYDATA}`.
    #[test]
    fn an_ipv4_cannot_begin_inside_a_digit_run() {
        let re =
            regex::Regex::new(&grok_to_regex("^%{GREEDYDATA:pre}%{IPV4:ip}:%{PORT:p}$")).unwrap();
        let caught = re.captures("[AF_INET]175.16.199.1:34745").unwrap();
        assert_eq!(&caught["ip"], "175.16.199.1");
    }

    // --- parse_user_agent ---

    #[test]
    fn parse_ua_returns_ok() {
        let result = parse_user_agent("Mozilla/5.0 (Windows NT 10.0) Chrome/91.0");
        assert!(result.is_ok());
        let ua = result.unwrap();
        assert_eq!(ua.name.as_deref(), Some("Chrome"));
    }

    #[test]
    fn parse_ua_empty() {
        let result = parse_user_agent("");
        assert!(result.is_ok());
    }

    // `painless_exec`'s own tests live beside it in `dfe_painless::plan`, with
    // the counter lock they take.

    // --- community_id_v1 ---

    #[test]
    fn community_id_tcp() {
        let result = community_id_v1("1.2.3.4", "5.6.7.8", 1234, 80, "tcp");
        assert!(result.is_ok());
        let id = result.unwrap();
        assert!(id.starts_with("1:"));
    }

    #[test]
    fn community_id_invalid_ip() {
        let result = community_id_v1("not-an-ip", "5.6.7.8", 1234, 80, "tcp");
        assert!(result.is_err());
    }

    // --- geoip_lookup ---

    #[test]
    fn geoip_lookup_no_db() {
        // Reaches the process-global cache, so it takes the same lock the
        // enrichment tests do.
        let _guard = crate::enrichment::geoip_global::test_guard();
        // Without MMDB files loaded, should return empty map (not panic)
        let result = geoip_lookup("geoip_city", "8.8.8.8");
        assert!(result.is_ok());
    }

    // --- grok edge cases ---

    #[test]
    fn grok_type_suffix_stripped() {
        // Elastic grok uses %{IP:field:type} -- the :type must be stripped
        let (regex, map) = grok_to_regex_with_map("%{IP:source.ip:ip}");
        assert!(regex.contains("(?P<source_ip>"));
        assert!(!regex.contains(":ip"));
        assert_eq!(map.get("source_ip").unwrap(), "source.ip");
    }

    #[test]
    fn grok_empty_pattern() {
        let regex = grok_to_regex("");
        assert_eq!(regex, "");
    }

    #[test]
    fn grok_literal_only() {
        let regex = grok_to_regex("hello world");
        assert_eq!(regex, "hello world");
    }

    #[test]
    fn grok_consecutive_patterns() {
        let regex = grok_to_regex("%{IP:src}%{POSINT:port}");
        assert!(regex.contains("(?P<src>"));
        assert!(regex.contains("(?P<port>"));
    }

    #[test]
    fn grok_long_type_suffix() {
        let (regex, map) = grok_to_regex_with_map("%{NUMBER:count:long}");
        assert!(regex.contains("(?P<count>"));
        assert!(!regex.contains(":long"));
        assert_eq!(map.get("count").unwrap(), "count");
    }

    // --- Boundary value tests ---

    #[test]
    fn internal_ip_boundary_first_last() {
        assert!(is_internal_ip("10.0.0.0"));
        assert!(is_internal_ip("10.255.255.255"));
        assert!(is_internal_ip("192.168.0.0"));
        assert!(is_internal_ip("192.168.255.255"));
        assert!(!is_internal_ip("0.0.0.0")); // not private
        assert!(!is_internal_ip("255.255.255.255")); // broadcast
    }

    #[test]
    fn community_id_boundary_ips() {
        // Loopback
        let result = community_id_v1("127.0.0.1", "127.0.0.1", 80, 80, "tcp");
        assert!(result.is_ok());
        // IPv6 loopback
        let result = community_id_v1("::1", "::1", 80, 80, "tcp");
        assert!(result.is_ok());
        // Zero port
        let result = community_id_v1("1.2.3.4", "5.6.7.8", 0, 0, "icmp");
        assert!(result.is_ok());
        // Max port
        let result = community_id_v1("1.2.3.4", "5.6.7.8", 65535, 65535, "tcp");
        assert!(result.is_ok());
    }

    #[test]
    fn community_id_unknown_protocol_errors() {
        let result = community_id_v1("1.2.3.4", "5.6.7.8", 80, 80, "unknown_protocol");
        // Unknown protocols are rejected, not defaulted -- correct behaviour
        assert!(result.is_err());
    }

    #[test]
    fn registered_domain_deeply_nested() {
        let r = registered_domain_lookup("deep.sub.example.com").unwrap();
        assert_eq!(r.registered_domain.as_deref(), Some("example.com"));
        assert_eq!(r.subdomain.as_deref(), Some("deep.sub"));
    }

    #[test]
    fn grok_regex_actually_matches() {
        // Verify the compiled regex can actually match input
        let regex_str = grok_to_regex("^%{IP:src}:%{POSINT:port}$");
        let re = regex::Regex::new(&regex_str).expect("regex should compile");
        let caps = re.captures("10.0.0.1:8080").expect("should match");
        assert_eq!(caps.name("src").unwrap().as_str(), "10.0.0.1");
        assert_eq!(caps.name("port").unwrap().as_str(), "8080");
    }

    #[test]
    fn grok_regex_rejects_non_matching() {
        let regex_str = grok_to_regex("^%{IP:src}$");
        let re = regex::Regex::new(&regex_str).expect("regex should compile");
        assert!(re.captures("not-an-ip").is_none());
        assert!(re.captures("").is_none());
    }

    #[test]
    fn parse_ua_returns_other_for_unknown() {
        let result = parse_user_agent("SomeRandomBot/1.0").unwrap();
        assert_eq!(result.name.as_deref(), Some("Other"));
    }

    // --- Mutation resistance test ---
    // If you comment out the type-suffix stripping in grok_to_regex_with_map,
    // this test MUST fail (verifies the test catches the bug)
    #[test]
    fn grok_type_suffix_compiles_as_valid_regex() {
        let (regex, _) = grok_to_regex_with_map("%{IP:source.ip:ip}:%{POSINT:port:long}");
        // This MUST compile -- if type suffix isn't stripped, it won't
        let re = regex::Regex::new(&regex);
        assert!(
            re.is_ok(),
            "grok regex with type suffixes should compile: {:?}",
            re.err()
        );
    }

    // --- gsub_field ---

    /// Verbatim from `pipelines/cisco_ftd/default.yml`, which collapses a run
    /// of backslashes before splitting `DOMAIN\user`. Java reads the `\\` in
    /// the replacement as ONE backslash, so writing both out left the run
    /// intact and the split downstream saw a name it could not cut.
    #[test]
    fn gsub_reads_a_backslash_in_the_replacement_the_way_java_does() {
        let mut event = Event::new(json!({ "user": r"CORP\\\alice" }));
        gsub_field(
            &mut event,
            "user",
            "user",
            crate::grok_cache::regex(r"\\{2,}"),
            r"\\",
        )
        .unwrap();
        assert_eq!(event.get("user"), Some(&json!(r"CORP\alice")));

        // A LIST is rewritten element by element, the same as a string.
        let mut listed = Event::new(json!({ "user": [r"A\\\b", 7] }));
        gsub_field(
            &mut listed,
            "user",
            "user",
            crate::grok_cache::regex(r"\\{2,}"),
            r"\\",
        )
        .unwrap();
        assert_eq!(listed.get("user"), Some(&json!([r"A\b", 7])));
    }

    // --- join_values ---

    /// Elastic's join is `map(Object::toString)`, so a NESTED container
    /// renders through Java's own `Map.toString` -- skipping it dropped an
    /// element the engine wrote.
    #[test]
    fn join_renders_a_nested_container_as_java_text() {
        assert_eq!(
            join_values(&json!(["a", { "k": "v" }, ["x", 1], 2]), ",").as_deref(),
            Some("a,{k=v},[x, 1],2")
        );
        // A null is the one element Elastic does not render, because
        // `Object::toString` throws on it.
        assert_eq!(
            join_values(&json!(["a", null, "b"]), "-").as_deref(),
            Some("a-b")
        );
        // A scalar is not an array, which is where Elastic throws.
        assert_eq!(join_values(&json!("a"), ","), None);
    }

    // --- sort_values ---

    /// Two integers past an `f64`'s 53-bit mantissa compare EQUAL once
    /// widened, so comparing through `as_f64` left distinct ids in their input
    /// order and called it sorted.
    #[test]
    fn sort_orders_integers_an_f64_cannot_tell_apart() {
        let ids = json!([i64::MAX, i64::MAX - 1]);
        assert_eq!(
            sort_values(&ids, false),
            Some(vec![json!(i64::MAX - 1), json!(i64::MAX)])
        );
        // Mixed integers and floats still compare as numbers.
        assert_eq!(
            sort_values(&json!([2.5, 1, 2]), false),
            Some(vec![json!(1), json!(2), json!(2.5)])
        );
    }

    // --- convert_value ---

    /// `Long.parseLong` THROWS on a magnitude `i64` cannot hold, so
    /// saturating to the bound wrote a value the engine never did.
    #[test]
    fn converting_a_number_past_i64_fails_rather_than_saturating() {
        assert!(convert_value(&json!(u64::MAX), "long").is_err());
        assert!(convert_value(&json!(1e300), "long").is_err());
        // The range `i64` does hold is unaffected, and a float still truncates.
        assert_eq!(
            convert_value(&json!(i64::MAX), "long").unwrap(),
            json!(i64::MAX)
        );
        assert_eq!(convert_value(&json!(2.7), "long").unwrap(), json!(2));
    }

    /// Elasticsearch 9.2.2's `convert` answers, from
    /// `_ingest/pipeline/_simulate`. `None` is a row it throws on.
    #[test]
    fn convert_writes_what_elasticsearch_writes() {
        let rows: [(Value, &str, Option<Value>); 4] = [
            (json!("0x-1F"), "long", None),
            (json!("0x+1F"), "long", None),
            (json!(-9.223_372_036_854_776e18), "long", None),
            (
                json!("1.000000059604644775390625000000000001"),
                "float",
                Some(json!(1.000_000_1)),
            ),
        ];
        for (value, kind, elastic) in rows {
            assert_eq!(
                convert_value(&value, kind).ok(),
                elastic,
                "{value} as {kind}"
            );
        }
    }

    // --- url_decode ---

    /// `URLDecoder`'s reading. `%FF` and `%+5` are Elasticsearch 9.2.2's
    /// answers from `_ingest/pipeline/_simulate`, and `None` is a row that
    /// throws.
    #[test]
    fn url_decode_reads_as_url_decoder_does() {
        for (text, elastic) in [
            ("%FF", Some("\u{FFFD}")),
            ("%+5", None),
            ("a+b", Some("a b")),
            ("a%20b", Some("a b")),
            ("%C3%A9", Some("\u{e9}")),
            ("%2B+%2b", Some("+ +")),
            ("100%", None),
            ("%zz", None),
            ("a%2", None),
            ("abc", Some("abc")),
        ] {
            assert_eq!(url_decode(text).as_deref(), elastic, "{text}");
        }
    }

    // --- ip_in_networks ---

    /// Every named range the processor takes, plus a CIDR block and the bare
    /// address Elastic reads as a single-host range.
    #[test]
    fn ip_in_networks_answers_each_named_range() {
        for (ip, network) in [
            ("127.0.0.1", "loopback"),
            ("::1", "loopback"),
            ("0.0.0.0", "unspecified"),
            ("224.0.0.1", "multicast"),
            ("10.1.2.3", "private"),
            ("fd00::1", "private"),
            ("169.254.1.1", "link_local_unicast"),
            ("fe80::1", "link_local_unicast"),
            ("224.0.0.5", "link_local_multicast"),
            ("ff02::1", "link_local_multicast"),
            ("ff01::1", "interface_local_multicast"),
            ("8.8.8.8", "unicast"),
            ("8.8.8.8", "global_unicast"),
            ("8.8.8.8", "public"),
        ] {
            assert!(ip_in_networks(ip, &[network]), "{ip} in {network}");
        }

        for (ip, network) in [
            ("8.8.8.8", "loopback"),
            ("8.8.8.8", "private"),
            ("10.1.2.3", "public"),
            ("127.0.0.1", "public"),
            ("224.0.0.1", "unicast"),
            ("127.0.0.1", "global_unicast"),
            ("224.0.0.1", "interface_local_multicast"),
        ] {
            assert!(!ip_in_networks(ip, &[network]), "{ip} not in {network}");
        }
    }

    /// A CIDR block masks both families, and a bare address is the
    /// single-host range Elastic reads it as.
    #[test]
    fn ip_in_networks_masks_a_cidr_and_matches_a_bare_address() {
        assert!(ip_in_networks("10.1.2.3", &["10.1.0.0/16"]));
        assert!(!ip_in_networks("10.2.2.3", &["10.1.0.0/16"]));
        assert!(ip_in_networks("2001:db8::1", &["2001:db8::/32"]));
        assert!(!ip_in_networks("2001:dba::1", &["2001:db8::/32"]));

        assert!(ip_in_networks("10.1.2.3", &["10.1.2.3"]));
        assert!(!ip_in_networks("10.1.2.4", &["10.1.2.3"]));

        // A `/0` covers its whole family and nothing outside it.
        assert!(ip_in_networks("8.8.8.8", &["0.0.0.0/0"]));
        assert!(!ip_in_networks("::1", &["0.0.0.0/0"]));

        // A value that is not an address, and a block that is not one.
        assert!(!ip_in_networks("not an ip", &["10.1.0.0/16"]));
        assert!(!ip_in_networks("10.1.2.3", &["10.1.0.0/x"]));
    }

    // --- dot_expand ---

    /// A dotted key whose prefix is already a SCALAR cannot become the object
    /// it names, which is where the expander raises rather than overwriting
    /// what is there. A key of more segments than a path may write raises
    /// too, before it builds a tree too deep to serialise or drop.
    #[test]
    fn dot_expand_raises_where_a_segment_is_not_an_object() {
        let deep = format!("{}a", "a.".repeat(crate::event::MAX_PATH_DEPTH));
        let rows: [(&str, Value, &str); 2] = [
            (
                "a scalar prefix",
                json!({ "id": "taken", "id.orig_h": "10.0.0.1" }),
                "id.orig_h",
            ),
            (
                "a key too deep",
                json!({ "kept": 1, deep: 1 }),
                "deeper than",
            ),
        ];
        for (name, document, text) in rows {
            let mut event = Event::new(document);
            let error = dot_expand(&mut event, "", "*").unwrap_err();
            assert!(error.to_string().contains(text), "{name}: {error}");
        }
    }

    /// Only named groups capture. An unnamed group has never produced a value
    /// in Elastic's grok, and each one left capturing costs every state of the
    /// compiled regex a slot.
    #[test]
    fn unnamed_groups_stop_capturing() {
        let rows: &[(&str, &str, &str)] = &[
            ("a plain group", "(a|b)c", "(?:a|b)c"),
            ("nested", "((a)(b))", "(?:(?:a)(?:b))"),
            ("a non-capturing group is left", "(?:a)", "(?:a)"),
            ("a named group is left", "(?P<x>a)", "(?P<x>a)"),
            ("a look-ahead is left", "a(?!b)", "a(?!b)"),
            ("an escaped paren is text", r"\(a\)", r"\(a\)"),
            ("a paren in a class is text", "[(]a", "[(]a"),
            ("a negated class with a paren", "[^(]a(b)", "[^(]a(?:b)"),
            ("a leading ] in a class is text", "[]()]a(b)", "[]()]a(?:b)"),
            (
                "a nested posix class",
                "[[:alpha:](]a(b)",
                "[[:alpha:](]a(?:b)",
            ),
            (
                "an escaped bracket does not open a class",
                r"\[(a)",
                r"\[(?:a)",
            ),
        ];
        for (name, input, want) in rows {
            assert_eq!(super::uncapture(input), *want, "{name}");
        }
    }

    /// `%{IP}` and `%{IPV6}` carry dozens of unnamed groups. After the rewrite
    /// the only capture a grok has is the one it names, while a vendor's own
    /// unnamed group keeps its number.
    #[test]
    fn a_grok_captures_only_what_it_names() {
        for grok in ["%{IP:a}", "%{IPV6:a}", "^%{IPV6:a}|%{IP:a}$"] {
            let (regex, _, _) = super::grok_to_regex_typed(grok);
            let named = regex.matches("(?P<").count();
            let all = regex.matches('(').count()
                - regex.matches("(?").count()
                - regex.matches(r"\(").count();
            assert_eq!(
                all, 0,
                "{grok}: {all} capturing groups left over {named} named"
            );
        }

        let (regex, _, _) = super::grok_to_regex_typed("(x)%{IP:a}");
        assert!(
            regex.starts_with("(?:x)"),
            "a vendor group does not capture: {regex}"
        );
    }

    /// Unnamed groups and unnamed references are grouping, not captures: only
    /// the whole match is left. A pattern that refers back to a numbered group
    /// keeps its numbering.
    #[test]
    fn an_unnamed_group_or_reference_does_not_capture() {
        let rows: &[(&str, &str, usize)] = &[
            (
                "a vendor group and three references",
                "(x)%{NUMBER}/%{WORD}%{IP}",
                1,
            ),
            (
                "a named capture among unnamed groups",
                "(x)%{WORD:w}(y|z)",
                2,
            ),
            ("a back reference keeps the numbering", r"(x)%{WORD:w}\1", 3),
        ];
        for (name, grok, groups) in rows {
            let (regex, _, _) = super::grok_to_regex_typed(grok);
            let compiled = crate::grok_cache::Pattern::compile(&regex, grok);
            assert_eq!(compiled.capture_names().len(), *groups, "{name}: {regex}");
        }
        let (regex, _, _) = super::grok_to_regex_typed("(x)%{NUMBER}/%{WORD}");
        let caps = regex::Regex::new(&regex)
            .expect("compiles")
            .captures("x12/ab")
            .expect("matches");
        assert_eq!(&caps[0], "x12/ab");
    }

    /// Only a `%{IPV6}` branch that opens its alternative, with the same field
    /// spec as an `%{IP}` branch that fills the next one, is redundant.
    #[test]
    fn a_redundant_ipv6_branch_is_dropped_and_nothing_else() {
        let rows: &[(&str, &str, &str)] = &[
            ("the pair", "(?:%{IPV6:a}|%{IP:a})", "(?:%{IP:a})"),
            (
                "an alternative among others",
                "(?:%{IPV6:a}|%{IP:a}|%{WORD:w})",
                "(?:%{IP:a}|%{WORD:w})",
            ),
            ("no field name", "(%{IPV6}|%{IP})", "(%{IP})"),
            ("at the start", "%{IPV6:a}|%{IP:a}", "%{IP:a}"),
            (
                "after a non-capturing group opener",
                "x(?:%{IPV6:a}|%{IP:a})y",
                "x(?:%{IP:a})y",
            ),
            (
                "two pairs",
                "(%{IPV6:a}|%{IP:a})/(%{IPV6:b}|%{IP:b})",
                "(%{IP:a})/(%{IP:b})",
            ),
            (
                "a prefix on the IPV6 branch",
                "x%{IPV6:a}|%{IP:a}",
                "x%{IPV6:a}|%{IP:a}",
            ),
            (
                "a suffix on the IP branch",
                "(%{IPV6:a}|%{IP:a}:%{PORT})",
                "(%{IPV6:a}|%{IP:a}:%{PORT})",
            ),
            (
                "two field names",
                "(%{IPV6:a}|%{IP:b})",
                "(%{IPV6:a}|%{IP:b})",
            ),
            (
                "IPV6 alone",
                "(%{IPV6:a}|%{WORD:a})",
                "(%{IPV6:a}|%{WORD:a})",
            ),
            (
                "the IP branch first",
                "(%{IP:a}|%{IPV6:a})",
                "(%{IP:a}|%{IPV6:a})",
            ),
            (
                "an escaped opener",
                r"\(%{IPV6:a}|%{IP:a})",
                r"\(%{IPV6:a}|%{IP:a})",
            ),
            (
                "a literal colon before",
                "ip:%{IPV6:a}|%{IP:a}",
                "ip:%{IPV6:a}|%{IP:a}",
            ),
        ];
        for (name, input, want) in rows {
            assert_eq!(super::collapse_redundant_ipv6(input), *want, "{name}");
        }
    }

    /// Dropping the branch must not change what matches or what is captured,
    /// checked against the same grok with both branches kept.
    #[test]
    fn dropping_the_redundant_ipv6_branch_keeps_every_match() {
        let paired = "^(?:%{IPV6:addr}|%{IP:addr}|(?P<host>[a-z]+))/%{NUMBER:port}$";
        // The extra group hides the IP branch from the collapse, so this one
        // keeps both branches.
        let lone = "^(?:%{IPV6:addr}|(?:%{IP:addr})|(?P<host>[a-z]+))/%{NUMBER:port}$";
        let compile = |grok: &str| {
            let (regex, map, _) = super::grok_to_regex_typed(grok);
            (regex::Regex::new(&regex).expect("compiles"), map)
        };
        let (paired_re, paired_map) = compile(paired);
        let (lone_re, lone_map) = compile(lone);
        assert!(
            paired_re.as_str().len() < lone_re.as_str().len(),
            "the collapse did not shrink the pattern"
        );

        let address_of =
            |re: &regex::Regex, map: &std::collections::HashMap<String, String>, line: &str| {
                let caps = re.captures(line)?;
                re.capture_names()
                    .flatten()
                    .filter(|n| map.get(*n).is_some_and(|f| f == "addr"))
                    .find_map(|n| caps.name(n))
                    .map(|m| m.as_str().to_owned())
            };
        for line in [
            "198.51.100.102/62845",
            "2001:db8::1/443",
            "fe80::1%eth0/1",
            "::1/80",
            "::ffff:192.0.2.1/9",
            "gateway/22",
            "198.51.100.102",
            "999.1.1.1/1",
        ] {
            assert_eq!(
                address_of(&paired_re, &paired_map, line),
                address_of(&lone_re, &lone_map, line),
                "{line}"
            );
            assert_eq!(paired_re.is_match(line), lone_re.is_match(line), "{line}");
        }
    }
}
