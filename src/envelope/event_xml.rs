// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! A Windows event's XML, read into the body hyperi-agent sends for the same event.
//!
//! Sysmon for Linux writes the same document, with its own spelling of one attribute.

use std::borrow::Cow;

use dfe_runtime::{OBJECT_BYTES, TransformError, charge};
use quick_xml::events::{BytesStart, Event as Xml};
use quick_xml::{Reader, XmlVersion, escape};
use serde_json::{Map, Value};

/// The deepest element read. The schema's own are at 4, and `UserData` can nest any of its own.
const DEEPEST: usize = 32;

/// The most attributes read on one element. The schema's own have at most 4.
const MOST_ATTRIBUTES: usize = 256;

/// One element, with the text directly inside it.
#[derive(Default)]
struct Element {
    name: String,
    attributes: Vec<(String, String)>,
    text: String,
    children: Vec<Self>,
}

impl Element {
    fn new(tag: &BytesStart<'_>) -> dfe_runtime::Result<Self> {
        let mut attributes = Vec::new();
        for attribute in tag.attributes() {
            if attributes.len() == MOST_ATTRIBUTES {
                return Err(unreadable(format!("over {MOST_ATTRIBUTES} attributes")));
            }
            let attribute = attribute.map_err(|error| unreadable(error.to_string()))?;
            let value = attribute
                .normalized_value(XmlVersion::Implicit1_0)
                .map_err(|error| unreadable(error.to_string()))?;
            attributes.push((attribute.key.as_ref().to_owned(), value.into_owned()));
        }
        Ok(Self {
            name: tag.local_name().as_ref().to_owned(),
            attributes,
            ..Self::default()
        })
    }

    fn attribute(&self, name: &str) -> Option<&str> {
        let mut found = self.attributes.iter().filter(|(key, _)| key == name);
        found.next().map(|(_, value)| value.as_str())
    }

    /// The element as `UserData` is sent: attributes under `@`, and text alone where it has
    /// nothing else.
    fn into_value(self) -> Value {
        if self.attributes.is_empty() && self.children.is_empty() {
            return Value::String(self.text);
        }
        let mut out = Map::new();
        for (name, value) in self.attributes {
            out.insert(format!("@{name}"), Value::String(value));
        }
        if !self.text.trim().is_empty() {
            out.insert("#text".into(), Value::String(self.text));
        }
        for child in self.children {
            let name = child.name.clone();
            let value = child.into_value();
            match out.get_mut(&name) {
                None => {
                    out.insert(name, value);
                }
                Some(Value::Array(values)) => values.push(value),
                Some(first) => *first = Value::Array(vec![first.take(), value]),
            }
        }
        Value::Object(out)
    }
}

fn unreadable(message: impl Into<String>) -> TransformError {
    TransformError::ParseError {
        path: "event XML".into(),
        message: message.into(),
    }
}

/// The document's one `Event`.
fn root(xml: &str) -> dfe_runtime::Result<Element> {
    let failed = |error: quick_xml::Error| unreadable(error.to_string());
    let mut reader = Reader::from_str(xml);
    let mut open: Vec<Element> = Vec::new();
    loop {
        let closed = match reader.read_event().map_err(failed)? {
            Xml::Start(tag) => {
                if open.len() == DEEPEST {
                    return Err(unreadable(format!("deeper than {DEEPEST} elements")));
                }
                open.push(Element::new(&tag)?);
                None
            }
            Xml::Empty(tag) => Some(Element::new(&tag)?),
            Xml::End(_) => open.pop(),
            Xml::Text(text) => {
                add_text(&mut open, &text.xml10_content());
                None
            }
            Xml::CData(text) => {
                add_text(&mut open, &text.xml10_content());
                None
            }
            Xml::GeneralRef(entity) => {
                let text = match entity.resolve_char_ref().map_err(failed)? {
                    Some(character) => Cow::Owned(character.to_string()),
                    None => escape::resolve_xml_entity(&entity)
                        .map(Cow::Borrowed)
                        .ok_or_else(|| unreadable("an entity XML does not define"))?,
                };
                add_text(&mut open, &text);
                None
            }
            Xml::Eof => return Err(unreadable("cut short")),
            Xml::Decl(_) | Xml::PI(_) | Xml::DocType(_) | Xml::Comment(_) => None,
        };
        if let Some(element) = closed {
            charge((1 + element.attributes.len()) * (size_of::<Element>() + OBJECT_BYTES))?;
            match open.last_mut() {
                Some(parent) => parent.children.push(element),
                None if element.name == "Event" => {
                    return if has_another(&mut reader) {
                        Err(unreadable("more than one Event"))
                    } else {
                        Ok(element)
                    };
                }
                None => return Err(unreadable("not an Event")),
            }
        }
    }
}

/// Whether another element follows. Other text there is passed over, as a log line can end in some.
fn has_another(reader: &mut Reader<&[u8]>) -> bool {
    loop {
        match reader.read_event() {
            Ok(Xml::Start(_) | Xml::Empty(_)) => return true,
            Ok(Xml::Eof) | Err(_) => return false,
            Ok(_) => {}
        }
    }
}

fn add_text(open: &mut [Element], text: &str) {
    if let Some(element) = open.last_mut() {
        element.text.push_str(text);
    }
}

/// The body of the event `xml` holds: `system`, `event_data`, `data`, `user_data` and `message`, as
/// hyperi-agent names them.
///
/// # Errors
///
/// Where `xml` was cut short or is no event's.
pub(super) fn body(xml: &str) -> dfe_runtime::Result<Map<String, Value>> {
    let mut out = Map::new();
    let mut system = Map::new();
    for section in root(xml)?.children {
        match section.name.as_str() {
            "System" => put_system(&mut system, &section),
            "EventData" => put_event_data(&mut out, section),
            "UserData" => {
                out.insert("user_data".into(), section.into_value());
            }
            // What the host that raised the event called each number, in its own language.
            "RenderingInfo" => {
                for text in section.children {
                    let name = match text.name.as_str() {
                        "Message" => {
                            out.insert("message".into(), Value::String(text.text));
                            continue;
                        }
                        "Level" => "level_text",
                        "Task" => "task_text",
                        "Opcode" => "opcode_text",
                        _ => continue,
                    };
                    if !text.text.is_empty() {
                        system.insert(name.into(), Value::String(text.text));
                    }
                }
            }
            _ => {
                out.insert(section.name.clone(), section.into_value());
            }
        }
    }
    out.insert("system".into(), Value::Object(system));
    Ok(out)
}

/// Where `System` holds each field: its element, the attribute or `None` for the text, and the
/// body's name for it.
///
/// Sysmon for Linux writes `UserId` for `UserID`, and there it is the daemon's own uid.
const SYSTEM: [(&str, Option<&str>, &str); 18] = [
    ("Provider", Some("Name"), "provider"),
    ("Provider", Some("Guid"), "provider_guid"),
    ("EventID", None, "event_id"),
    ("EventID", Some("Qualifiers"), "qualifiers"),
    ("Version", None, "version"),
    ("Level", None, "level"),
    ("Task", None, "task"),
    ("Opcode", None, "opcode"),
    ("Keywords", None, "keywords"),
    ("TimeCreated", Some("SystemTime"), "time_created"),
    ("EventRecordID", None, "record_id"),
    ("Correlation", Some("ActivityID"), "activity_id"),
    (
        "Correlation",
        Some("RelatedActivityID"),
        "related_activity_id",
    ),
    ("Execution", Some("ProcessID"), "process_id"),
    ("Execution", Some("ThreadID"), "thread_id"),
    ("Channel", None, "channel"),
    ("Computer", None, "computer"),
    ("Security", Some("UserID"), "user_id"),
];

/// The fields a body holds as text, whatever they spell.
const TEXT: [&str; 3] = ["provider", "channel", "computer"];

fn put_system(system: &mut Map<String, Value>, section: &Element) {
    for (name, attribute, to) in SYSTEM {
        let element = section.children.iter().find(|child| child.name == name);
        let value = element.and_then(|element| match attribute {
            Some(attribute) => element.attribute(attribute),
            None => Some(element.text.as_str()),
        });
        let Some(value) = value.filter(|value| !value.is_empty()) else {
            continue;
        };
        let value = match value.parse::<u64>() {
            Ok(number) if !TEXT.contains(&to) => Value::from(number),
            _ => Value::from(value),
        };
        system.insert(to.into(), value);
    }
}

fn put_event_data(out: &mut Map<String, Value>, section: Element) {
    let values = section.children.into_iter().map(|element| {
        let name = element.attribute("Name").unwrap_or(&element.name);
        (name.to_owned(), element.text)
    });
    put_values(out, values);
}

/// The values by name, and by place for each with none.
///
/// Of two with one name the first that says anything is kept, as Winlogbeat keeps it, and the
/// other is counted.
pub(super) fn put_values(
    out: &mut Map<String, Value>,
    values: impl Iterator<Item = (String, String)>,
) {
    let mut named = Map::new();
    let mut unnamed = Vec::new();
    let mut repeats = 0;
    for (at, (name, text)) in values.enumerate() {
        if name.is_empty() || name == "Data" {
            unnamed.resize(at, Value::Null);
            unnamed.push(Value::String(text));
            continue;
        }
        match named.get_mut(&name) {
            None => {
                named.insert(name, Value::String(text));
            }
            Some(Value::String(kept)) if kept.is_empty() => *kept = text,
            Some(_) => repeats += u64::from(!text.is_empty()),
        }
    }
    if repeats > 0 {
        metrics::counter!("event_data_repeats_total").increment(repeats);
    }
    if !named.is_empty() {
        out.insert("event_data".into(), Value::Object(named));
    }
    if !unnamed.is_empty() {
        out.insert("data".into(), Value::Array(unnamed));
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use dfe_runtime::Budget;
    use serde_json::json;

    use super::*;

    #[test]
    fn an_event_reads_as_the_body_an_agent_sends() {
        let system = r#"<System><Provider Name="Eventlog" Guid="{0a1b}"/><EventID Qualifiers="0">7036</EventID><Version>0</Version><Level>4</Level><Keywords>0x80000000000000</Keywords><TimeCreated SystemTime="2026-01-02T03:04:05.5Z"/><EventRecordID>9</EventRecordID><Correlation/><Execution ProcessID="4" ThreadID="8"/><Channel>System</Channel><Computer>1234</Computer><Security UserID="S-1-5-18"/></System>"#;
        let head = json!({
            "provider": "Eventlog", "provider_guid": "{0a1b}", "qualifiers": 0, "event_id": 7036,
            "version": 0, "level": 4, "keywords": "0x80000000000000",
            "time_created": "2026-01-02T03:04:05.5Z", "record_id": 9, "process_id": 4,
            "thread_id": 8, "channel": "System", "computer": "1234",
            "user_id": "S-1-5-18",
        });
        let mut rendered = head.clone();
        rendered["level_text"] = json!("Information");
        rendered["task_text"] = json!("Service State Event");
        for (sections, want) in [
            (
                r#"<EventData><Data Name="a">x &amp; &lt;y&gt; &#233;</Data><Data Name="b"/><Data Name="c"><![CDATA[<&>]]></Data></EventData>"#,
                json!({"system": head, "event_data": {"a": "x & <y> é", "b": "", "c": "<&>"}}),
            ),
            (
                "<EventData><Data>one</Data><Data>two</Data><Binary>0A0B</Binary></EventData>",
                json!({"system": head, "data": ["one", "two"], "event_data": {"Binary": "0A0B"}}),
            ),
            (
                r#"<EventData><Data Name="a"/><Data>two</Data><Data Name="a">x</Data><Data Name="a">y</Data><Data Name="Data">five</Data></EventData>"#,
                json!({
                    "system": head, "event_data": {"a": "x"},
                    "data": [null, "two", null, null, "five"],
                }),
            ),
            (
                r#"<UserData><LogFileCleared xmlns="urn:x"><Who>me</Who><Who>you</Who></LogFileCleared></UserData>"#,
                json!({"system": head, "user_data":
                    {"LogFileCleared": {"@xmlns": "urn:x", "Who": ["me", "you"]}}}),
            ),
            (
                r#"<RenderingInfo Culture="en-US"><Message>It ran.</Message><Level>Information</Level><Task>Service State Event</Task><Opcode></Opcode></RenderingInfo>"#,
                json!({"system": rendered, "message": "It ran."}),
            ),
        ] {
            let xml = format!(
                "<?xml version=\"1.0\"?><Event xmlns=\"urn:e\">{system}{sections}</Event> tail"
            );
            assert_eq!(Value::Object(body(&xml).unwrap()), want, "{sections}");
        }
    }

    #[test]
    fn an_event_keeps_to_its_records_budget() {
        let event = |elements: usize| {
            let data = "<a/>".repeat(elements);
            format!("<Event><UserData>{data}</UserData></Event>")
        };
        for (elements, fits) in [(100, true), (100_000, false)] {
            let _budget = Budget::start();
            let read = body(&event(elements));
            assert_eq!(read.is_ok(), fits, "{elements}");
            assert_eq!(Budget::kept().is_ok(), fits, "{elements}");
        }
    }

    #[test]
    fn text_that_is_no_whole_event_says_why() {
        let deep = "<Event>".repeat(DEEPEST + 1);
        let wide: Vec<_> = (0..=MOST_ATTRIBUTES).map(|n| format!(" a{n}=''")).collect();
        let wide = format!("<Event{}/>", wide.concat());
        for (xml, why) in [
            (wide.as_str(), "over 256 attributes"),
            ("<Event/><Event/>", "more than one Event"),
            (
                "<Event></Event> <Event><System/></Event>",
                "more than one Event",
            ),
            ("<Event><System><EventID>1</EventID>", "cut short"),
            ("<Event><EventData><Data Name=\"a", "syntax error"),
            ("<Event><System></EventData></Event>", "ill-formed"),
            ("<Event>&nbsp;</Event>", "an entity XML does not define"),
            ("<html></html>", "not an Event"),
            ("", "cut short"),
            (deep.as_str(), "deeper than 32 elements"),
        ] {
            let error = body(xml).expect_err(xml).to_string();
            assert!(error.contains(why), "{xml}: {error}");
        }
    }
}
