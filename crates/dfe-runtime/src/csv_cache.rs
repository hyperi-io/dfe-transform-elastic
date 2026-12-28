// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! CSV processors, one reader per call site on grippo's CSV parser.
//!
//! A line is read as the csv crate reads its first record: blank lines before
//! it are skipped, it ends at a line end outside quotes, a quote opens a field
//! only at the field's start, text after a closing quote joins the field and
//! a quote left open runs to the end. Elasticsearch's own whitespace rules are
//! the caller's, through `csv_close_quote_gap` and `trim`.

use dfe_core::bounds::MAX_LIST_ITEMS;
use scalo::grippo::format::csv::{Csv, CsvConfig, Quoting};
use scalo::grippo::parse::{FieldSink, FieldValue, SinkMark};

/// The CSV reader for a delimiter and quote, built the first time its call
/// site runs.
#[macro_export]
macro_rules! cached_csv {
    ($delimiter:literal, $quote:literal $(,)?) => {{
        static SITE: ::std::sync::OnceLock<$crate::csv_cache::CompiledCsv> =
            ::std::sync::OnceLock::new();
        SITE.get_or_init(|| $crate::csv_cache::CompiledCsv::new($delimiter, $quote))
    }};
}

/// A CSV reader in its compiled form.
pub struct CompiledCsv {
    /// `None` for a delimiter and quote grippo refuses, which read no record.
    csv: Option<Csv>,
}

/// One record's values, in column order.
pub struct CsvRecord(Vec<String>);

impl CsvRecord {
    /// The value in column `index`, counting from 0.
    #[must_use]
    pub fn get(&self, index: usize) -> Option<&str> {
        self.0.get(index).map(String::as_str)
    }
}

impl CompiledCsv {
    /// A reader splitting on `delimiter` with `quote` around a field.
    #[must_use]
    pub fn new(delimiter: char, quote: char) -> Self {
        let mut config = CsvConfig::default();
        config.delimiter = delimiter;
        config.quote = quote;
        config.quoting = Quoting::Lenient;
        let csv = Csv::from_config(&config)
            .inspect_err(|error| {
                tracing::error!(
                    %delimiter,
                    %quote,
                    error = %error,
                    "csv reader does not build; this processor will read nothing"
                );
            })
            .ok();
        Self { csv }
    }

    /// The first record of `line`, with no values when it holds none.
    #[must_use]
    pub fn first_record(&self, line: &str) -> CsvRecord {
        let Some(csv) = &self.csv else {
            return CsvRecord(Vec::new());
        };
        let mut columns = Columns(Vec::new());
        if csv.first_record(line.as_bytes(), &mut columns).is_err() {
            return CsvRecord(Vec::new());
        }
        CsvRecord(columns.0)
    }
}

/// The columns grippo reads, the first [`MAX_LIST_ITEMS`] of them kept.
struct Columns(Vec<String>);

impl<'a> FieldSink<'a> for Columns {
    fn field(&mut self, _name: &str, value: FieldValue<'a>) {
        if self.0.len() < MAX_LIST_ITEMS {
            let text = String::from_utf8_lossy(&value.bytes).into_owned();
            self.0.push(text);
        }
    }

    // A CSV reader names a column by its number, under no prefix.
    fn push_prefix(&mut self, _prefix: &str) {}

    fn pop_prefix(&mut self) {}

    fn mark(&self) -> SinkMark {
        SinkMark(self.0.len())
    }

    fn rollback(&mut self, mark: SinkMark) {
        self.0.truncate(mark.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(delimiter: char, quote: char, line: &str) -> Vec<String> {
        CompiledCsv::new(delimiter, quote).first_record(line).0
    }

    /// What the csv crate's `ReaderBuilder` read from each line, with headers
    /// off and the delimiter and quote set, its first record only.
    #[test]
    fn reads_the_first_record_as_the_csv_crate_did() {
        let rows: &[(char, char, &str, &[&str])] = &[
            (',', '"', "a,b,c", &["a", "b", "c"]),
            (',', '"', "a,,c,", &["a", "", "c", ""]),
            (',', '"', "\"a,b\",c", &["a,b", "c"]),
            (',', '"', "\"say \"\"hi\"\"\",x", &["say \"hi\"", "x"]),
            (',', '"', "a,b\nc,d", &["a", "b"]),
            (',', '"', "\n\r\na,b", &["a", "b"]),
            (',', '"', "\"a\nb\",c\nd", &["a\nb", "c"]),
            (',', '"', "a,\"b\"c,d", &["a", "bc", "d"]),
            (',', '"', "a,b\"c\",d", &["a", "b\"c\"", "d"]),
            (',', '"', "a,\"open", &["a", "open"]),
            (',', '"', "a, \"b\"", &["a", " \"b\""]),
            (',', '"', "\u{feff}a,b", &["a", "b"]),
            (',', '"', "", &[]),
            (',', '"', "\r\n", &[]),
            ('\t', '"', "a\tb c\t", &["a", "b c", ""]),
            (' ', '"', "a  b", &["a", "", "b"]),
            ('|', '\'', "'a|b'|c", &["a|b", "c"]),
        ];
        for (delimiter, quote, line, want) in rows {
            assert_eq!(values(*delimiter, *quote, line), *want, "{line:?}");
        }
    }

    #[test]
    fn a_reader_grippo_refuses_reads_nothing() {
        assert_eq!(values(',', ',', "a,b"), Vec::<String>::new());
    }
}
