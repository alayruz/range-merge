use std::fmt;
use std::io::{self, BufRead};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub start: i64,
    pub end: i64,
}

#[derive(Debug)]
pub enum MergeError {
    Io(io::Error),
    Parse { line: usize, message: String },
}

impl fmt::Display for MergeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "i/o error: {error}"),
            Self::Parse { line, message } => write!(f, "line {line}: {message}"),
        }
    }
}

impl std::error::Error for MergeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Parse { .. } => None,
        }
    }
}

impl From<io::Error> for MergeError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

pub fn parse_line(line: &str) -> Result<Option<Range>, String> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return Ok(None);
    }
    let (start_text, end_text) = split_bounds(trimmed)
        .ok_or_else(|| format!("expected START..END or START-END, got {trimmed:?}"))?;
    let start = parse_bound(start_text, "start")?;
    let end = parse_bound(end_text, "end")?;
    if start > end {
        return Err(format!("start {start} is greater than end {end}"));
    }
    Ok(Some(Range { start, end }))
}

fn split_bounds(text: &str) -> Option<(&str, &str)> {
    if let Some((start, end)) = text.split_once("..") {
        return Some((start.trim(), end.trim()));
    }
    text.split_once('-')
        .map(|(start, end)| (start.trim(), end.trim()))
}

fn parse_bound(text: &str, label: &str) -> Result<i64, String> {
    if text.is_empty() {
        return Err(format!("missing {label} bound"));
    }
    text.parse::<i64>()
        .map_err(|_| format!("invalid {label} bound {text:?}"))
}

pub fn read_ranges<R: BufRead>(reader: R) -> Result<Vec<Range>, MergeError> {
    let mut ranges = Vec::new();
    for (index, line) in reader.lines().enumerate() {
        let line = line?;
        let line_number = index + 1;
        match parse_line(&line) {
            Ok(Some(range)) => ranges.push(range),
            Ok(None) => {}
            Err(message) => return Err(MergeError::Parse { line: line_number, message }),
        }
    }
    Ok(ranges)
}

pub fn merge_ranges(mut ranges: Vec<Range>) -> Vec<Range> {
    if ranges.is_empty() {
        return ranges;
    }
    ranges.sort_by_key(|range| (range.start, range.end));
    let mut merged = Vec::with_capacity(ranges.len());
    let mut current = ranges[0];
    for range in ranges.into_iter().skip(1) {
        if range.start <= current.end {
            if range.end > current.end {
                current.end = range.end;
            }
        } else {
            merged.push(current);
            current = range;
        }
    }
    merged.push(current);
    merged
}

pub fn render_ranges(ranges: &[Range]) -> String {
    let mut output = String::new();
    for range in ranges {
        output.push_str(&format!("{}..{}\n", range.start, range.end));
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn parses_both_separators() {
        assert_eq!(parse_line("1..5"), Ok(Some(Range { start: 1, end: 5 })));
        assert_eq!(parse_line("10-20"), Ok(Some(Range { start: 10, end: 20 })));
    }

    #[test]
    fn skips_blank_and_comment_lines() {
        assert_eq!(parse_line("   "), Ok(None));
        assert_eq!(parse_line("# a comment"), Ok(None));
    }

    #[test]
    fn rejects_inverted_ranges() {
        assert!(parse_line("9..2").is_err());
    }

    #[test]
    fn merges_overlaps_and_keeps_gaps() {
        let ranges = vec![
            Range { start: 1, end: 4 },
            Range { start: 3, end: 7 },
            Range { start: 12, end: 15 },
            Range { start: 14, end: 20 },
        ];
        assert_eq!(
            merge_ranges(ranges),
            vec![
                Range { start: 1, end: 7 },
                Range { start: 12, end: 20 },
            ]
        );
    }

    #[test]
    fn keeps_adjacent_ranges_separate() {
        let ranges = vec![Range { start: 1, end: 2 }, Range { start: 3, end: 4 }];
        let expected = vec![Range { start: 1, end: 2 }, Range { start: 3, end: 4 }];
        assert_eq!(merge_ranges(ranges), expected);
    }

    #[test]
    fn reads_ranges_with_line_numbers() {
        let input = "1..3\n# note\n8..9\n";
        let ranges = read_ranges(Cursor::new(input)).unwrap();
        assert_eq!(ranges.len(), 2);
    }

    #[test]
    fn reports_parse_line_number() {
        let input = "1..3\nbad\n";
        match read_ranges(Cursor::new(input)) {
            Err(MergeError::Parse { line, .. }) => assert_eq!(line, 2),
            other => panic!("unexpected result: {other:?}"),
        }
    }

    #[test]
    fn renders_normalized_output() {
        let ranges = vec![Range { start: -2, end: 4 }, Range { start: 10, end: 11 }];
        assert_eq!(render_ranges(&ranges), "-2..4\n10..11\n");
    }
}
