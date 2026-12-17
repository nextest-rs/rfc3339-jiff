// Copyright (c) The nextest Contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Tests that `accepted-timestamps.md` describes reality.

use chrono::DateTime;
use jiff::Timestamp;
use rfc3339_jiff::Rfc3339Timestamp;

const TABLE_MARKDOWN: &str = include_str!("../../../rfc3339-jiff/doc/accepted-timestamps.md");

const EXPECTED_HEADER: [&str; 5] = [
    "timestamp",
    "accepted by [RFC 3339]",
    "accepted by `rfc3339-jiff`",
    "accepted by [`chrono`]",
    "accepted by [`jiff::Timestamp`]",
];

#[derive(Debug)]
struct TableRow<'a> {
    line_number: usize,
    input: &'a str,
    rfc3339_jiff: bool,
    chrono: bool,
    jiff_timestamp: bool,
}

fn parse_table(markdown: &str) -> Vec<TableRow<'_>> {
    // Line numbers are 1-based to match typical editor conventions.
    let mut lines = markdown
        .lines()
        .enumerate()
        .map(|(index, line)| (index + 1, line))
        .filter(|(_, line)| line.starts_with('|'));

    let (header_line_number, header_line) = lines.next().expect("markdown file has a table");
    assert_eq!(
        split_cells(header_line),
        EXPECTED_HEADER,
        "line {header_line_number}: table header matches the columns this test checks"
    );

    let (separator_line_number, separator_line) = lines.next().expect("table has a separator line");
    assert!(
        split_cells(separator_line)
            .iter()
            .all(|cell| !cell.is_empty() && cell.chars().all(|c| c == '-')),
        "line {separator_line_number}: second table line is the header separator"
    );

    let rows: Vec<_> = lines
        .map(|(line_number, line)| {
            let cells = split_cells(line);
            let [timestamp, rfc3339, rfc3339_jiff, chrono, jiff_timestamp] = cells[..] else {
                panic!(
                    "line {line_number}: row has {} cells, matching the header",
                    EXPECTED_HEADER.len()
                );
            };
            parse_mark(rfc3339, line_number);
            TableRow {
                line_number,
                input: parse_timestamp_cell(timestamp, line_number),
                rfc3339_jiff: parse_mark(rfc3339_jiff, line_number),
                chrono: parse_mark(chrono, line_number),
                jiff_timestamp: parse_mark(jiff_timestamp, line_number),
            }
        })
        .collect();
    assert!(!rows.is_empty(), "table has at least one row");
    rows
}

fn split_cells(line: &str) -> Vec<&str> {
    line.strip_prefix('|')
        .and_then(|line| line.strip_suffix('|'))
        .unwrap_or_else(|| panic!("table line starts and ends with `|`: {line:?}"))
        .split('|')
        .map(str::trim)
        .collect()
}

fn parse_mark(cell: &str, line_number: usize) -> bool {
    match cell {
        "✅" => true,
        "❌" => false,
        other => panic!("line {line_number}: cell is ✅ or ❌, but found {other:?}"),
    }
}

fn parse_timestamp_cell(cell: &str, line_number: usize) -> &str {
    let (input, rest) = cell
        .strip_prefix('`')
        .and_then(|cell| cell.split_once('`'))
        .unwrap_or_else(|| {
            panic!("line {line_number}: timestamp cell is wrapped in backticks: {cell:?}")
        });
    let is_footnote = rest.starts_with("[^") && rest.ends_with(']');
    assert!(
        rest.is_empty() || is_footnote,
        "line {line_number}: timestamp cell has only a footnote after the backticks: {cell:?}"
    );
    input
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Parser {
    Rfc3339Jiff,
    Chrono,
    JiffTimestamp,
}

impl Parser {
    const ALL: [Parser; 3] = [Parser::Rfc3339Jiff, Parser::Chrono, Parser::JiffTimestamp];

    fn name(self) -> &'static str {
        match self {
            Parser::Rfc3339Jiff => "rfc3339-jiff",
            Parser::Chrono => "chrono",
            Parser::JiffTimestamp => "jiff::Timestamp",
        }
    }

    fn accepts(self, input: &str) -> bool {
        match self {
            Parser::Rfc3339Jiff => input.parse::<Rfc3339Timestamp>().is_ok(),
            Parser::Chrono => DateTime::parse_from_rfc3339(input).is_ok(),
            Parser::JiffTimestamp => input.parse::<Timestamp>().is_ok(),
        }
    }

    fn expected(self, row: &TableRow<'_>) -> bool {
        match self {
            Parser::Rfc3339Jiff => row.rfc3339_jiff,
            Parser::Chrono => row.chrono,
            Parser::JiffTimestamp => row.jiff_timestamp,
        }
    }
}

#[test]
fn doc_table_matches_parsers() {
    let rows = parse_table(TABLE_MARKDOWN);

    let mut mismatches = Vec::new();
    for row in &rows {
        for parser in Parser::ALL {
            let expected = parser.expected(row);
            let actual = parser.accepts(row.input);
            if expected != actual {
                mismatches.push(format!(
                    "line {}: {} {} {:?}, but the table says it {}",
                    row.line_number,
                    parser.name(),
                    if actual { "accepts" } else { "rejects" },
                    row.input,
                    if expected { "accepts it" } else { "rejects it" },
                ));
            }
        }
    }

    assert!(
        mismatches.is_empty(),
        "doc/accepted-timestamps.md disagrees with the parsers:\n{}",
        mismatches.join("\n")
    );
}
