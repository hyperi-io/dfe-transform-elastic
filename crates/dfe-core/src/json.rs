// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! The JSON decode for records and for the JSON a vendor puts in a field.
//!
//! Every key is data, one depth limit covers the whole document, and what its
//! values take in memory comes out of the record's budget.

use std::fmt;

use serde::de::{DeserializeSeed, Deserializer, Error, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Number, Value};

use crate::bounds::{self, TEXT_BYTES, list_growth, object_growth, over_budget};

/// Parse one JSON document.
///
/// # Errors
///
/// `serde_json`'s own error, which includes nesting past its depth limit, or
/// one for a document over the [`Budget`](crate::bounds::Budget) in force.
/// A document that isn't read spends none of it.
pub fn parse(text: &str) -> serde_json::Result<Value> {
    let mut left = bounds::left();
    let mut deserializer = serde_json::Deserializer::from_str(text);
    let value = Plain { left: &mut left }.deserialize(&mut deserializer)?;
    deserializer.end()?;
    bounds::settle(left);
    Ok(value)
}

/// One value, charged to the bytes the document may still take.
struct Plain<'a> {
    left: &'a mut usize,
}

impl Plain<'_> {
    /// The same budget for a value inside this one.
    fn inner(&mut self) -> Plain<'_> {
        Plain { left: self.left }
    }

    /// Take `bytes` off the budget, before they are allocated.
    fn charge<E: Error>(&mut self, bytes: usize) -> Result<(), E> {
        *self.left = self
            .left
            .checked_sub(bytes)
            .ok_or_else(|| E::custom(over_budget()))?;
        Ok(())
    }
}

impl<'de> DeserializeSeed<'de> for Plain<'_> {
    type Value = Value;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Plain<'_> {
    type Value = Value;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("any valid JSON value")
    }

    fn visit_bool<E>(self, value: bool) -> Result<Value, E> {
        Ok(Value::Bool(value))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Value, E> {
        Ok(Value::Number(value.into()))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Value, E> {
        Ok(Value::Number(value.into()))
    }

    fn visit_f64<E>(self, value: f64) -> Result<Value, E> {
        Ok(Number::from_f64(value).map_or(Value::Null, Value::Number))
    }

    fn visit_str<E: Error>(mut self, value: &str) -> Result<Value, E> {
        self.charge(value.len().max(TEXT_BYTES))?;
        Ok(Value::String(value.to_owned()))
    }

    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_seq<A: SeqAccess<'de>>(mut self, mut items: A) -> Result<Value, A::Error> {
        let mut list = Vec::new();
        while let Some(item) = items.next_element_seed(self.inner())? {
            self.charge(list_growth(list.len()))?;
            list.push(item);
        }
        Ok(Value::Array(list))
    }

    fn visit_map<A: MapAccess<'de>>(mut self, mut entries: A) -> Result<Value, A::Error> {
        let mut map = Map::new();
        while let Some(key) = entries.next_key::<String>()? {
            self.charge(object_growth(map.len()) + key.len().max(TEXT_BYTES))?;
            map.insert(key, entries.next_value_seed(self.inner())?);
        }
        Ok(Value::Object(map))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use serde_json::Value;

    use super::parse;
    use crate::bounds::{Budget, MAX_RECORD_BYTES};

    #[test]
    fn a_document_reads_as_serde_json_reads_it() {
        for text in [
            r#"{"b":1,"a":{"c":[true,null,-2,1.5,1e300]},"b":"later"}"#,
            r#""\u00e9 \n text""#,
            "18446744073709551615",
            "123456789012345678901234567890",
            "[]",
            " {} ",
        ] {
            assert_eq!(
                parse(text).unwrap(),
                serde_json::from_str::<Value>(text).unwrap(),
                "{text}"
            );
        }
        for text in ["", "{", "[1,]", "{} {}", "1e999", r#"{"a" 1}"#] {
            assert_eq!(
                parse(text).unwrap_err().to_string(),
                serde_json::from_str::<Value>(text).unwrap_err().to_string(),
                "{text}"
            );
        }
    }

    /// Two documents of a record share its budget, and each has one of its own
    /// where no record is in hand. One that isn't read spends nothing.
    #[test]
    fn a_document_over_the_records_budget_is_refused() {
        // A list this long takes over half of the budget.
        let held = MAX_RECORD_BYTES / size_of::<Value>() / 2;
        let list = format!("[{}0]", "0,".repeat(held));
        assert!(parse(&list).is_ok());
        assert!(parse(&list).is_ok());

        let _budget = Budget::start();
        assert!(parse(&list[..list.len() - 1]).is_err());
        assert!(parse(&list).is_ok());
        let error = parse(&list).unwrap_err();
        assert!(error.is_data(), "{error}");
        assert!(error.to_string().contains("bytes of memory"), "{error}");
        assert!(parse(r#"{"a":[1]}"#).is_ok());
    }
}
