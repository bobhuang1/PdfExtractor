//! The counts the documentation states, read and reported.
//!
//! Two gates share these: `documentation_test` holds the counts the repository's
//! files decide (references, fixtures, corpus documents, crates), and
//! `suite_facts_test` holds the counts only `cargo test -- --list` can state. They
//! are apart because listing the workspace's tests builds every test target in it,
//! and the file counts must stay cheap enough to run alone.
//!
//! A stale count is reported with the file, line and nearest heading, and the
//! line itself, so it can be found without searching for its number. One run
//! reports every stale count, not only the first.

// Each gate uses part of this module and not the rest; the unused half in one
// binary is shared code, not dead code.
#![allow(dead_code)]

/// A count written as digits (`1,046`) or as an English word (`eight`).
///
/// Prose often carries the count inside punctuation — `(37 corpus documents` —
/// so the punctuation around the number is trimmed before it is read.
pub fn count_from(token: &str) -> Option<usize> {
    let token = token.trim_matches(|c: char| !c.is_alphanumeric() && c != ',' && c != '-');

    if let Ok(count) = token.replace(',', "").parse::<usize>() {
        return Some(count);
    }

    match token.split_once('-') {
        Some((tens, units)) => Some(word_value(tens)? + word_value(units)?),
        None => word_value(token),
    }
}

/// The value of one English number word, up to `ninety-nine`.
fn word_value(word: &str) -> Option<usize> {
    Some(match word {
        "zero" => 0,
        "one" => 1,
        "two" => 2,
        "three" => 3,
        "four" => 4,
        "five" => 5,
        "six" => 6,
        "seven" => 7,
        "eight" => 8,
        "nine" => 9,
        "ten" => 10,
        "eleven" => 11,
        "twelve" => 12,
        "thirteen" => 13,
        "fourteen" => 14,
        "fifteen" => 15,
        "sixteen" => 16,
        "seventeen" => 17,
        "eighteen" => 18,
        "nineteen" => 19,
        "twenty" => 20,
        "thirty" => 30,
        "forty" => 40,
        "fifty" => 50,
        "sixty" => 60,
        "seventy" => 70,
        "eighty" => 80,
        "ninety" => 90,
        _ => return None,
    })
}

/// A count read from documentation, with the place that states it.
pub struct DocumentedCount {
    pub value: usize,
    pub source: String,
    pub line: usize,
    pub section: Option<String>,
    pub excerpt: String,
    /// The column of the count within `excerpt`, for the report's caret.
    pub caret: usize,
}

impl DocumentedCount {
    /// The place to point at in a stale-count report.
    pub fn place(&self) -> String {
        let section = self
            .section
            .as_ref()
            .map(|section| format!(" in section {section:?}"))
            .unwrap_or_default();
        format!(
            "{}:{}{section}\n    {}\n    {}^",
            self.source,
            self.line,
            self.excerpt,
            " ".repeat(self.caret)
        )
    }
}

/// The count at `offset`, with its line number, nearest heading and line.
fn documented_count(source: &str, text: &str, offset: usize, value: usize) -> DocumentedCount {
    let line_start = text[..offset].rfind('\n').map_or(0, |index| index + 1);
    let line_end = text[offset..]
        .find('\n')
        .map_or(text.len(), |index| offset + index);
    let line = &text[line_start..line_end];
    let line_number = text[..line_start].matches('\n').count() + 1;
    let (excerpt, caret) = line_excerpt(line, offset - line_start);

    DocumentedCount {
        value,
        source: source.to_string(),
        line: line_number,
        section: section_at(text, offset),
        excerpt,
        caret,
    }
}

/// The nearest Markdown heading above `offset`, without its `#` markers.
fn section_at(text: &str, offset: usize) -> Option<String> {
    text[..offset].lines().rev().find_map(|line| {
        let heading = line
            .trim()
            .strip_prefix('#')?
            .trim_start_matches('#')
            .trim();
        (!heading.is_empty()).then(|| heading.to_string())
    })
}

/// The line holding the count, shortened around `column` when it is very long.
/// The line holding the count and the column of the count within that excerpt.
fn line_excerpt(line: &str, column: usize) -> (String, usize) {
    const LIMIT: usize = 240;

    let trimmed = line.trim();
    let leading = line.len() - line.trim_start().len();
    let column = column.saturating_sub(leading);
    let column = if column <= trimmed.len() && trimmed.is_char_boundary(column) {
        column
    } else {
        trimmed.len()
    };
    let column = trimmed[..column].chars().count();
    if trimmed.chars().count() <= LIMIT {
        return (trimmed.to_string(), column);
    }

    let characters: Vec<char> = trimmed.chars().collect();
    let start = column.saturating_sub(LIMIT / 3);
    let end = (start + LIMIT).min(characters.len());
    let start = end.saturating_sub(LIMIT);

    let mut caret = column.saturating_sub(start);
    let mut excerpt = String::new();
    if start > 0 {
        excerpt.push('…');
        caret += 1;
    }
    excerpt.extend(&characters[start..end]);
    if end < characters.len() {
        excerpt.push('…');
    }
    (excerpt, caret)
}

/// The report for a marker that is absent, naming the section the search
/// reached the end of instead of only the file and marker.
fn missing_marker(source: &str, text: &str, marker: &str) -> String {
    let section = section_at(text, text.len())
        .map(|section| format!(" in section {section:?}"))
        .unwrap_or_default();
    format!("{source} no longer contains marker {marker:?}{section}")
}

/// The count after `prefix` in `text`, or why its marker or count is missing.
pub fn count_after_in(text: &str, prefix: &str, source: &str) -> Result<DocumentedCount, String> {
    let start = text
        .find(prefix)
        .ok_or_else(|| missing_marker(source, text, prefix))?;
    let after = &text[start + prefix.len()..];
    let token = after.split_whitespace().next().unwrap_or_default();
    let value = count_from(token)
        .ok_or_else(|| format!("{source}: {token:?} after marker {prefix:?} is not a count"))?;
    let token_start = start + prefix.len() + after.find(token).unwrap_or(0);
    Ok(documented_count(source, text, token_start, value))
}

/// The count before `marker` in `text`, or why its marker or count is missing.
pub fn count_before_in(text: &str, marker: &str, source: &str) -> Result<DocumentedCount, String> {
    let end = text
        .find(marker)
        .ok_or_else(|| missing_marker(source, text, marker))?;
    let before = &text[..end];
    let token = before.split_whitespace().last().unwrap_or_default();
    let value = count_from(token)
        .ok_or_else(|| format!("{source}: {token:?} before marker {marker:?} is not a count"))?;
    let token_start = before
        .rfind(token)
        .unwrap_or(end.saturating_sub(token.len()));
    Ok(documented_count(source, text, token_start, value))
}

/// The count after `prefix` in the plan, e.g. `the suite holds 1,047 tests`.
/// Only the Unix-only workspace total reads it.
#[cfg_attr(not(unix), allow(dead_code))]
pub fn count_after(plan: &str, prefix: &str) -> Result<DocumentedCount, String> {
    count_after_in(plan, prefix, "plan.md")
}

/// The count before `marker` in the plan, e.g. `128 end-to-end tests`.
pub fn count_before(plan: &str, marker: &str) -> Result<DocumentedCount, String> {
    count_before_in(plan, marker, "plan.md")
}

/// Add a stale test count or a missing-marker problem, so the gate reports all.
pub fn check_count(
    stale: &mut Vec<String>,
    what: &str,
    documented: &Result<DocumentedCount, String>,
    listed: usize,
) {
    let documented = match documented {
        Ok(documented) => documented,
        Err(problem) => {
            stale.push(problem.clone());
            return;
        }
    };
    if documented.value != listed {
        stale.push(format!(
            "{} says {what} is {}, but `cargo test -- --list` lists {listed}.\n  stated at {}",
            documented.source,
            documented.value,
            documented.place()
        ));
    }
}

/// Add a stale reference/baseline count or a missing-marker problem.
pub fn check_repository_count(
    stale: &mut Vec<String>,
    what: &str,
    documented: &Result<DocumentedCount, String>,
    actual: usize,
) {
    let documented = match documented {
        Ok(documented) => documented,
        Err(problem) => {
            stale.push(problem.clone());
            return;
        }
    };
    if documented.value != actual {
        stale.push(format!(
            "{} says {what} is {}, but the repository has {actual}.\n  stated at {}",
            documented.source,
            documented.value,
            documented.place()
        ));
    }
}
