// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! The free functions the transform modules call.
//!
//! One flat namespace, re-exported through [`crate::prelude`], so a transform
//! reads as a sequence of processor calls. They wrap the enrichment modules,
//! or stub what needs configuration this build may not have (`GeoIP`
//! databases, a Painless interpreter).

use std::net::IpAddr;
use std::sync::Arc;

use dfe_core::bounds::{OBJECT_BYTES, charge};
use scalo::grippo::convert::{self, Width, java};
use scalo::grippo::domain::{self, Case, SuffixKind};
use scalo::grippo::ip::IpSet;
use scalo::grippo::uri::{self, extension, percent};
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

/// Parse a User-Agent string into structured components, shared with the cache.
pub fn parse_user_agent(ua: &str) -> Result<Arc<user_agent::UserAgentResult>> {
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
    dfe_core::json::parse(text).map_err(|e| format!("failed to parse JSON: {e}"))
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
/// Returns an error if the event refuses a write,
/// [`crate::TransformError::PathTooDeep`] for a key of more segments than a
/// path may write, or [`crate::TransformError::TooLarge`] where the objects
/// the keys describe go over the record's budget.
pub fn dot_expand(event: &mut crate::Event, path: &str, field: &str) -> crate::Result<()> {
    let members = if path.is_empty() {
        event.as_value().as_object()
    } else {
        event.get(path).and_then(Value::as_object)
    };
    let Some(members) = members else {
        return Ok(());
    };
    let dotted = |key: &str| key.contains('.') && (field == "*" || key == field);
    // The rebuild copies the whole container, which most documents don't need.
    if !members.keys().any(|key| dotted(key)) {
        return Ok(());
    }
    let rebuilt = Value::Object(expanded(members, dotted)?);
    if path.is_empty() {
        *event.as_value_mut() = rebuilt;
        return Ok(());
    }
    event.set(path, rebuilt)
}

/// `members` with every `dotted` key as the nested objects it describes.
///
/// Rebuilt whole rather than removed and re-set key by key: a dotted key and
/// the nested path that replaces it are spelled the same, so the two operations
/// would race over one name.
fn expanded(
    members: &Map<String, Value>,
    dotted: impl Fn(&str) -> bool,
) -> crate::Result<Map<String, Value>> {
    let mut rebuilt = Map::new();
    for (key, value) in members {
        if dotted(key) {
            dfe_core::event::check_path_depth(key)?;
            let mut node = &mut rebuilt;
            let mut segments = key.split('.').peekable();
            while let Some(segment) = segments.next() {
                if segments.peek().is_none() {
                    node.insert(segment.to_string(), value.clone());
                    break;
                }
                if !node.contains_key(segment) {
                    charge(OBJECT_BYTES)?;
                }
                node = node
                    .entry(segment.to_string())
                    .or_insert_with(|| Value::Object(Map::new()))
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
    Ok(rebuilt)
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
        "integer" | "long" => match value {
            Value::String(s) => java::parse_int(s)
                .map(Value::from)
                .map_err(|_| cannot("integer")),
            Value::Number(n) => {
                if let Some(whole) = n.as_i64() {
                    return Ok(Value::from(whole));
                }
                // `Long.parseLong` THROWS on a fraction and on a magnitude
                // `i64` cannot hold, -2^63 included. It throws on `2.0` as
                // well, which is a whole number and converts here.
                n.as_f64()
                    .filter(|real| real.fract() == 0.0)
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
                Value::String(s) => java::parse_float(s, width)
                    .map(java_real)
                    .map_err(|_| cannot("float")),
                Value::Number(n) => {
                    Ok(java_real(convert::narrow(n.as_f64().unwrap_or(0.0), width)))
                }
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
            Value::String(s) => java::parse_bool(s)
                .map(Value::from)
                .map_err(|_| cannot("boolean")),
            _ => Err(cannot("boolean")),
        },
        "ip" => value
            .as_str()
            .and_then(|s| java::parse_ip(s).ok())
            .map(|ip| Value::from(ip.text))
            .ok_or_else(|| cannot("IP")),
        other => Err(format!("unknown convert type '{other}'")),
    }
}

/// `real` as Elasticsearch writes it to JSON: `NaN` and the infinities, which
/// JSON has no number for, are the strings `NaN`, `Infinity` and `-Infinity`.
fn java_real(real: f64) -> Value {
    serde_json::Number::from_f64(real)
        .map_or_else(|| Value::from(java::format_double(real)), Value::Number)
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
            // Elasticsearch writes the two halves the other way round.
            let digest = murmur3::murmur3_x64_128_of_slice(&payload, 0).rotate_left(64);
            encode_digest(&digest.to_be_bytes())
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
        return body.find("-->").map_or(text.len(), |at| after + 3 + at + 3);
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
        .map_or(text.len(), |(idx, _)| from + idx)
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
        .map_or(rest.len(), |(idx, _)| idx);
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
/// grippo's [`IpSet`] reads the range names, addresses and CIDRs as
/// Elasticsearch does, IPv4 and its IPv4-mapped IPv6 form as one address.
/// Each worker builds a list's set the first time it sees the list. An entry
/// that is none of those holds nothing, and text that is not an address is in
/// no list.
#[must_use]
pub fn ip_in_networks(ip: &str, networks: &[&str]) -> bool {
    let Ok(address) = ip.parse::<IpAddr>() else {
        return false;
    };
    if networks.iter().map(|entry| entry.len()).sum::<usize>() > IP_SET_BYTES {
        return build_ip_set(networks).is_some_and(|set| set.contains(address));
    }
    IP_SETS.with_borrow_mut(|sets| sets.get(networks).is_some_and(|set| set.contains(address)))
}

/// Lists a worker keeps built. A pipeline names its list as a literal or reads
/// it from one config field, so a few are live at once.
const IP_SETS_HELD: usize = 32;

/// The text of the longest list a worker keeps built.
const IP_SET_BYTES: usize = 64 * 1024;

/// Bytes of an entry that reach a log line.
const ENTRY_LOG_MAX: usize = 120;

thread_local! {
    static IP_SETS: std::cell::RefCell<IpSets> = const { std::cell::RefCell::new(IpSets(Vec::new())) };
}

/// The sets a worker has built, by their entries, the latest used first.
struct IpSets(Vec<(Box<[Box<str>]>, Option<IpSet>)>);

impl IpSets {
    /// The set `networks` holds, `None` where no entry builds.
    fn get(&mut self, networks: &[&str]) -> Option<&IpSet> {
        let held = self.0.iter().position(|(entries, _)| {
            entries
                .iter()
                .map(AsRef::as_ref)
                .eq(networks.iter().copied())
        });
        if let Some(at) = held {
            self.0[..=at].rotate_right(1);
        } else {
            self.0.truncate(IP_SETS_HELD - 1);
            let entries = networks.iter().map(|&entry| Box::from(entry)).collect();
            self.0.insert(0, (entries, build_ip_set(networks)));
        }
        self.0.first().and_then(|(_, set)| set.as_ref())
    }
}

/// The set of the entries in `networks` that build, each one alone.
fn build_ip_set(networks: &[&str]) -> Option<IpSet> {
    let (kept, refused): (Vec<&str>, Vec<&str>) = networks
        .iter()
        .partition(|&entry| IpSet::new([entry]).is_ok());
    if let Some(entry) = refused.first() {
        let entry = &entry[..entry.floor_char_boundary(ENTRY_LOG_MAX)];
        let refused = refused.len();
        tracing::warn!(entry, refused, "network_direction entries hold no address");
    }
    IpSet::new(kept).ok()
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

/// Remove a PowerShell event's `texts`, once the pipeline has read their fields out.
///
/// Windows writes the text in the host's language and the pipeline looks for English, so where
/// `label` was not found nothing was read. The text is then all the event says, and it stays as
/// it was sent.
///
/// # Errors
///
/// Propagates a failure to put a text back.
pub fn remove_read_texts(event: &mut Event, label: &str, texts: &[&str]) -> Result<()> {
    let sent = texts.first().is_some_and(|text| event.has_value(text));
    let unread = sent && !event.has_value(label);
    for path in texts {
        let Some(text) = event.remove(path).filter(|_| unread) else {
            continue;
        };
        // The pipeline split it into lines on the way.
        let whole = join_values(&text, "\n").map(Value::from);
        event.set(path, whole.unwrap_or(text))?;
    }
    Ok(())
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

/// Elastic's `split` processor: `field`'s text cut by `split` into `target`.
///
/// Java drops the empty pieces a trailing separator leaves unless
/// `keep_trailing`, and gives a text its separator never matched back whole, so
/// an empty text is one empty piece.
///
/// # Errors
///
/// Propagates a failure to split or to set the target.
pub fn split_field(
    event: &mut Event,
    field: &str,
    target: &str,
    keep_trailing: bool,
    split: impl FnOnce(&str) -> Result<Vec<String>>,
) -> Result<()> {
    let Some(text) = event.get_string(field) else {
        return Ok(());
    };
    let mut parts: Vec<Value> = split(&text)?.into_iter().map(Into::into).collect();
    if !keep_trailing && parts.len() > 1 {
        let kept = parts.iter().rposition(|part| part != "");
        parts.truncate(kept.map_or(0, |last| last + 1));
    }
    event.set(target, parts)
}

/// Cut `text` at each `separator` that has every quote after it closed, as
/// `(,(?=(?:[^'"]|'[^']*'|"[^"]*")*$))` does for a comma, in one pass.
///
/// # Errors
///
/// Past [`MAX_LIST_ITEMS`](dfe_core::bounds::MAX_LIST_ITEMS) pieces.
pub fn split_unquoted(text: &str, separator: char) -> Result<Vec<&str>> {
    // Whether the quotes close from here on, and from past the next of each.
    let mut closed = true;
    let (mut past_single, mut past_double) = (false, false);
    let mut end = text.len();
    let cuts = text.char_indices().rev().filter_map(|(at, c)| {
        match c {
            '\'' => std::mem::swap(&mut closed, &mut past_single),
            '"' => std::mem::swap(&mut closed, &mut past_double),
            _ => {}
        }
        (c == separator && closed).then(|| {
            let piece = &text[at + c.len_utf8()..end];
            end = at;
            piece
        })
    });
    let mut pieces = dfe_core::bounds::bounded_list(cuts)?;
    pieces.push(&text[..end]);
    pieces.reverse();
    Ok(pieces)
}

/// Split `field` into ECS `url.*` components under `target`.
///
/// Elastic's `uri_parts` processor. Returns whether anything was written, so
/// the caller can run its `on_failure` block: a value that is not a string, an
/// empty one, or one neither `java.net.URI` nor `java.net.URL` will parse,
/// writes nothing. grippo's `uri::java` holds the two Java readings.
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
    let Some(uri) = uri::java::parts(&original) else {
        return Ok(false);
    };
    let text = |part: &str| Value::String(part.to_owned());
    let mut parts = serde_json::Map::new();

    if let Some(scheme) = uri.scheme {
        parts.insert("scheme".into(), text(scheme));
    }
    if let Some(user_info) = uri.user_info {
        parts.insert("user_info".into(), text(user_info));
        if let Some(username) = uri.username() {
            parts.insert("username".into(), text(username));
        }
        if let Some(password) = uri.password() {
            parts.insert("password".into(), text(password));
        }
    }
    if let Some(host) = uri.host {
        parts.insert("domain".into(), text(host));
    }
    if let Some(port) = uri.port {
        parts.insert("port".into(), Value::Number(port.into()));
    }
    if let Some(path) = uri.decoded_path() {
        // The extension comes off the decoded path, as Elasticsearch takes it from `getPath`.
        let url_extension = extension(&path).map(text);
        parts.insert("path".into(), Value::String(path.into_owned()));
        if let Some(url_extension) = url_extension {
            parts.insert("extension".into(), url_extension);
        }
    }
    if let Some(query) = uri.decoded_query() {
        parts.insert("query".into(), Value::String(query.into_owned()));
    }
    if let Some(fragment) = uri.fragment {
        // `URI.getFragment` decodes and `URL.getRef` doesn't.
        let decoded = match uri.reading {
            uri::java::Reading::Url => None,
            _ => percent::decode(fragment, percent::Mode::URI).ok(),
        };
        parts.insert(
            "fragment".into(),
            text(decoded.as_deref().unwrap_or(fragment)),
        );
    }
    if keep_original {
        parts.insert("original".into(), Value::String(original));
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
    use dfe_core::bounds::{MAX_LIST_ITEMS, bounded_list};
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

        // Elasticsearch 9.2.2's answers, from `_ingest/pipeline/_simulate`.
        for (src, path, query, fragment) in [
            ("/a%FF", "/a\u{FFFD}", None, None),
            ("//h/%C3%A9?q=%FF", "/\u{e9}", Some("q=\u{FFFD}"), None),
            (
                "/a%2Fb?x=%C3%A9#f%20g",
                "/a/b",
                Some("x=\u{e9}"),
                Some("f g"),
            ),
            // The space makes it a URL, not a URI, and that reading decodes nothing.
            ("http://h/a b#f%20g", "/a b", None, Some("f%20g")),
        ] {
            let mut event = Event::new(json!({ "src": src }));
            assert!(uri_parts(&mut event, "src", "url", false, false).unwrap());
            assert_eq!(event.get_str("url.path"), Some(path), "{src}");
            assert_eq!(event.get_str("url.query"), query, "{src}");
            assert_eq!(event.get_str("url.fragment"), fragment, "{src}");
        }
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

    // --- Boundary value tests ---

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
    fn parse_ua_returns_other_for_unknown() {
        let result = parse_user_agent("a value that names no client").unwrap();
        assert_eq!(result.name.as_deref(), Some("Other"));
    }

    // --- split_field ---

    #[test]
    fn split_keeps_the_pieces_java_keeps_and_has_a_limit() {
        for (text, keep_trailing, want) in [
            ("a,,b,,", false, json!(["a", "", "b"])),
            ("a,,b,,", true, json!(["a", "", "b", "", ""])),
            ("", false, json!([""])),
            (",", false, json!([])),
        ] {
            let mut event = Event::new(json!({ "in": text }));
            split_field(&mut event, "in", "out", keep_trailing, |s| {
                bounded_list(s.split(',').map(String::from))
            })
            .unwrap();
            assert_eq!(event.get("out"), Some(&want), "{text:?}");
        }

        let long = ",".repeat(MAX_LIST_ITEMS);
        let mut event = Event::new(json!({ "in": long }));
        let literal = split_field(&mut event, "in", "in", false, |s| {
            bounded_list(s.split(',').map(String::from))
        });
        let pattern = split_field(&mut event, "in", "in", false, |s| {
            crate::grok_cache::regex("[,;]").split(s)
        });
        assert!(literal.is_err() && pattern.is_err());
        assert_eq!(event.get_str("in"), Some(long.as_str()));
    }

    /// Every text of up to seven of these characters, against the pattern.
    #[test]
    fn split_unquoted_cuts_where_its_pattern_does() {
        let pattern = crate::grok_cache::regex(r#"(,(?=(?:[^'"]|'[^']*'|"[^"]*")*$))"#);
        let mut texts = vec![String::new()];
        for start in (0..7).map(|length| 4_usize.pow(length)) {
            for at in texts.len() - start..texts.len() {
                texts.extend([',', '\'', '"', 'x'].map(|c| format!("{}{c}", texts[at])));
            }
        }
        for text in texts {
            let want = pattern.split(&text).unwrap();
            assert_eq!(split_unquoted(&text, ',').unwrap(), want, "{text}");
        }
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
        // The range `i64` does hold is unaffected.
        assert_eq!(
            convert_value(&json!(i64::MAX), "long").unwrap(),
            json!(i64::MAX)
        );
    }

    /// Elasticsearch 9.2.2's `convert` answers, from
    /// `_ingest/pipeline/_simulate`. `None` is a row it throws on.
    #[test]
    fn convert_writes_what_elasticsearch_writes() {
        let rows = [
            (json!("0x-1F"), "long", None),
            (json!("0x+1F"), "long", None),
            (json!("+0x1F"), "long", None),
            (json!("0X1F"), "long", None),
            (json!("-0x1F"), "long", Some(json!(-31))),
            (json!("0x1F"), "long", Some(json!(31))),
            (json!("+5"), "long", Some(json!(5))),
            (json!("010"), "long", Some(json!(10))),
            (json!("443 "), "long", None),
            (json!(" 443"), "long", None),
            (json!("1.5"), "long", None),
            (json!(1.9), "long", None),
            (json!("9223372036854775808"), "long", None),
            (json!("1.5f"), "double", Some(json!(1.5))),
            (json!("0019410D"), "double", Some(json!(19410.0))),
            (json!(" 0.1 "), "float", Some(json!(0.1))),
            (json!(".5"), "double", Some(json!(0.5))),
            (json!("inf"), "double", None),
            (json!("infinity"), "double", None),
            (json!("nan"), "double", None),
            (json!("NaN"), "double", Some(json!("NaN"))),
            (json!("-Infinity"), "float", Some(json!("-Infinity"))),
            (json!("1e400"), "double", Some(json!("Infinity"))),
            (json!(1e40), "float", Some(json!("Infinity"))),
            (json!("10.0.0.1"), "ip", Some(json!("10.0.0.1"))),
            (json!(" 10.0.0.1"), "ip", None),
            (json!("10.0.0.1 "), "ip", None),
            (json!("010.0.0.1"), "ip", None),
            (json!("fe80::1%eth0"), "ip", Some(json!("fe80::1%eth0"))),
            (json!("FE80::1"), "ip", Some(json!("FE80::1"))),
            (json!("TRUE"), "boolean", Some(json!(true))),
            (json!(" true"), "boolean", None),
            (json!("true "), "boolean", None),
            (json!("yes"), "boolean", None),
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

    /// Elasticsearch throws on a JSON `2.0`, whose digits lose nothing as a
    /// `long`, so it converts here.
    #[test]
    fn a_whole_json_double_converts_to_a_long() {
        assert_eq!(convert_value(&json!(2.0), "long").unwrap(), json!(2));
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

    /// Each list answers with its own set however the calls interleave, and
    /// an entry that builds no set leaves the rest of its list in force.
    #[test]
    fn ip_in_networks_keeps_each_list_apart() {
        for _ in 0..2 {
            assert!(ip_in_networks("10.1.2.3", &["private"]));
            assert!(!ip_in_networks("10.1.2.3", &["loopback"]));
            assert!(ip_in_networks("10.1.2.3", &["10.1.0.0/x", "10.1.0.0/16"]));
            assert!(!ip_in_networks("10.2.2.3", &["10.1.0.0/x", "10.1.0.0/16"]));
            assert!(!ip_in_networks("10.1.2.3", &["10.1.0.0/x"]));
            assert!(!ip_in_networks("not an ip", &["private"]));
        }
        for n in 0..=IP_SETS_HELD {
            let cidr = format!("10.{n}.0.0/16");
            assert!(ip_in_networks(&format!("10.{n}.0.1"), &[cidr.as_str()]));
        }
        assert!(ip_in_networks("10.1.2.3", &["private"]));
    }

    /// The named sets as Elasticsearch 9.2.2's `network_direction` reads them,
    /// from `_ingest/pipeline/_simulate`: which of them hold each address.
    #[test]
    fn named_networks_hold_what_elasticsearch_holds() {
        const NAMES: [&str; 7] = [
            "private",
            "loopback",
            "global_unicast",
            "link_local_unicast",
            "multicast",
            "unspecified",
            "public",
        ];
        for (ip, holding) in [
            ("8.8.8.8", &["global_unicast", "public"][..]),
            ("10.1.1.1", &["private", "global_unicast"]),
            ("::ffff:10.0.0.1", &["private", "global_unicast"]),
            ("fd00::1", &["private", "global_unicast"]),
            ("fc00::1", &["global_unicast", "public"]),
            ("127.0.0.1", &["loopback"]),
            ("::1", &["loopback"]),
            ("169.254.1.1", &["link_local_unicast"]),
            ("fe80::1", &["link_local_unicast"]),
            ("224.0.0.1", &["multicast"]),
            ("0.0.0.0", &["unspecified"]),
            ("255.255.255.255", &[]),
            // Elasticsearch reads no address out of these, so no set holds them.
            (" 10.0.0.1", &[]),
            ("10.0.0.1 ", &[]),
        ] {
            let held: Vec<&str> = NAMES
                .into_iter()
                .filter(|name| ip_in_networks(ip, &[name]))
                .collect();
            assert_eq!(held, holding, "{ip}");
        }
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
}
