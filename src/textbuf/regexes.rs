//! This module defines the regex patterns.
//!
//! All patterns must have one capture group. The first group is used.

use std::{str::FromStr, sync::LazyLock};

use regex::Regex;

use crate::{Error, Result};

pub(super) const EXCLUDE_PATTERNS: [(&str, &str); 1] =
    [("ansi_colors", r"[[:cntrl:]]\[([0-9]{1,2};)?([0-9]{1,2})?m")];

/// Pre-compiled exclude regexes, built once on first access.
pub(super) static EXCLUDE_REGEXES: LazyLock<Vec<(&str, Regex)>> = LazyLock::new(|| {
    EXCLUDE_PATTERNS
        .iter()
        .map(|&(name, pattern)| (name, Regex::new(pattern).unwrap()))
        .collect()
});

/// Pre-compiled pattern regexes, built once on first access.
pub(super) static PATTERN_REGEXES: LazyLock<Vec<(&str, Regex)>> = LazyLock::new(|| {
    PATTERNS
        .iter()
        .map(|&(name, pattern)| (name, Regex::new(pattern).unwrap()))
        .collect()
});

/// Holds all the regex patterns that are currently supported.
///
/// The email address was obtained at https://www.regular-expressions.info/email.html.
/// Some others were obtained from Ferran Basora, the rest is by me.
pub(super) const PATTERNS: [(&str, &str); 21] = [
    ("markdown-url", r"\[[^]]*\]\(([^)]+)\)"),
    (
        "url",
        r#"((https?://|git@|git://|ssh://|s3://|gs://|ftp://|file:///)[^ '"`\(\)\[\]\{\}>]+)"#,
    ),
    (
        "email",
        r"\b([A-Za-z0-9._%+-]+(?:\[bot\])?@[A-Za-z0-9.-]+\.[A-Za-z]{2,})\b",
    ),
    ("diff-a", r"--- a/([^ ]+)"),
    ("diff-b", r"\+\+\+ b/([^ ]+)"),
    ("docker", r"sha256:([0-9a-f]{64})"),
    ("path", r"(([.\w\-@~]+)?(/[.\w\-@]+)+)"),
    ("hexcolor", r"(#[0-9a-fA-F]{6})"),
    (
        "uuid",
        r"([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})",
    ),
    (
        "version",
        r"(v?\d{1,4}\.\d{1,4}(\.\d{1,4})?(-(alpha|beta|rc)(\.\d)?)?)[^.0-9s]",
    ),
    ("ipfs", r"(Qm[0-9a-zA-Z]{44})"),
    ("sha", r"([0-9a-fA-F]{7,40})"),
    ("ipv4", r"(\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3})"),
    ("ipv6", r"([a-fA-F0-9:\[\]]+:+[a-fA-F0-9:\[\]]+[%\w\d]+)"),
    ("pointer-address", r"(0x[0-9a-fA-F]+)"),
    (
        "datetime",
        r"(\d{4}-?\d{2}-?\d{2}([ T]\d{2}:\d{2}:\d{2}(\.\d{3,9})?)?)",
    ),
    ("quoted-single", r#"'([^']+)'"#),
    ("quoted-double", r#""([^"]+)""#),
    ("quoted-backtick", r#"`([^`]+)`"#),
    ("digits", r"([0-9]{4,})"),
    (
        "command-line-args",
        r#"(?:--[a-z][0-9a-z\-_]+|-[a-z])(?: |=)([^-\s\n]\S+)"#,
    ),
];

/// Validated custom regex pattern.
#[derive(Debug, Clone)]
pub struct CustomPattern(Regex);

impl CustomPattern {
    pub(crate) fn as_regex(&self) -> &Regex {
        &self.0
    }
}

impl FromStr for CustomPattern {
    type Err = Error;

    /// Parse a custom regex that contains a capture group.
    fn from_str(src: &str) -> Result<Self> {
        let regex = Regex::new(src).map_err(Error::InvalidCustomRegex)?;

        if regex.captures_len() < 2 {
            return Err(Error::CustomRegexMissingCaptureGroup);
        }

        Ok(Self(regex))
    }
}

/// Type-safe named pattern and its compiled regex.
#[derive(Debug, Clone)]
pub struct NamedPattern(pub String, pub Regex);

/// Parse a name string into `NamedPattern`, used during CLI parsing.
pub(crate) fn parse_pattern_name(src: &str) -> Result<NamedPattern> {
    match PATTERNS.iter().find(|&(name, _pattern)| name == &src) {
        Some((name, pattern)) => Ok(NamedPattern(
            name.to_string(),
            Regex::new(pattern).expect("Built-in regexes must compile."),
        )),
        None => Err(Error::UnknownPatternName),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_known_pattern_name() {
        let named = parse_pattern_name("url").unwrap();
        assert_eq!(named.0, "url");
        assert_eq!(named.1.as_str(), PATTERNS[1].1);
    }

    #[test]
    fn parse_unknown_pattern_name() {
        assert!(parse_pattern_name("nonexistent").is_err());
    }

    #[test]
    fn all_pattern_names_are_parseable() {
        for &(name, _) in &PATTERNS {
            let result = parse_pattern_name(name);
            assert!(result.is_ok(), "pattern name '{name}' failed to parse");
        }
    }

    #[test]
    fn all_patterns_compile_as_regex() {
        // Force LazyLock initialization — panics if any pattern is invalid
        let _ = &*EXCLUDE_REGEXES;
        let _ = &*PATTERN_REGEXES;
    }

    #[test]
    fn custom_pattern_rejects_invalid_regex() {
        assert!(matches!(
            CustomPattern::from_str("("),
            Err(Error::InvalidCustomRegex(_))
        ));
    }

    #[test]
    fn custom_pattern_requires_capture_group() {
        assert!(matches!(
            CustomPattern::from_str("foo"),
            Err(Error::CustomRegexMissingCaptureGroup)
        ));
    }
}
