use std::collections;

use regex::Regex;
use sequence_trie::SequenceTrie;

use super::alphabet::Alphabet;
use super::natural;
use super::raw_span::RawSpan;
use super::regexes::{CustomPattern, EXCLUDE_REGEXES, NamedPattern, PATTERN_REGEXES};
use super::span::{HintKind, Span};

/// Holds parsed lines, matched spans with hints, and a lookup trie for
/// fast hint resolution.
pub struct Model<'a> {
    pub lines: &'a [&'a str],
    pub reverse: bool,
    pub natural_hints: bool,
    pub spans: Vec<Span<'a>>,
    pub lookup_trie: SequenceTrie<char, usize>,
}

impl<'a> Model<'a> {
    /// Build a model using generated-hint mode, the default assignment strategy.
    pub fn new(
        lines: &'a [&'a str],
        alphabet: &'a Alphabet,
        use_all_patterns: bool,
        named_patterns: &'a [NamedPattern],
        custom_patterns: &'a [CustomPattern],
        reverse: bool,
        unique_hint: bool,
    ) -> Model<'a> {
        Self::new_impl(
            lines,
            alphabet,
            use_all_patterns,
            named_patterns,
            custom_patterns,
            reverse,
            unique_hint,
            false,
        )
    }

    /// Build a model with an explicit choice between generated and natural hints.
    #[allow(clippy::too_many_arguments)]
    pub fn new_with_hint_mode(
        lines: &'a [&'a str],
        alphabet: &'a Alphabet,
        use_all_patterns: bool,
        named_patterns: &'a [NamedPattern],
        custom_patterns: &'a [CustomPattern],
        reverse: bool,
        unique_hint: bool,
        natural_hints: bool,
    ) -> Model<'a> {
        Self::new_impl(
            lines,
            alphabet,
            use_all_patterns,
            named_patterns,
            custom_patterns,
            reverse,
            unique_hint,
            natural_hints,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn new_impl(
        lines: &'a [&'a str],
        alphabet: &'a Alphabet,
        use_all_patterns: bool,
        named_patterns: &'a [NamedPattern],
        custom_patterns: &'a [CustomPattern],
        reverse: bool,
        unique_hint: bool,
        natural_hints: bool,
    ) -> Model<'a> {
        let raw_spans = find_raw_spans(lines, named_patterns, custom_patterns, use_all_patterns);

        let spans = if natural_hints {
            let assignments =
                natural::associate_hints(lines, &raw_spans, alphabet, unique_hint, reverse);
            raw_spans
                .iter()
                .zip(assignments)
                .map(|(raw_span, assignment)| Span {
                    x: raw_span.x,
                    y: raw_span.y,
                    pattern: raw_span.pattern,
                    text: raw_span.text,
                    hint: assignment.hint,
                    hint_kind: assignment.kind,
                })
                .collect()
        } else {
            let mut ordered_spans = raw_spans;
            if reverse {
                ordered_spans.reverse();
            }
            let mut spans = associate_generated_hints(&ordered_spans, alphabet, unique_hint);
            if reverse {
                spans.reverse();
            }
            spans
        };

        let lookup_trie = build_lookup_trie(&spans);

        Model {
            lines,
            reverse,
            natural_hints,
            spans,
            lookup_trie,
        }
    }
}

/// Internal function that searches the model's lines for pattern matches.
/// Returns a vector of `RawSpan` (text, location, pattern id) without
/// an associated hint. The hint is attached to `Span`, not to `RawSpan`.
///
/// # Notes
///
/// Custom regexes have priority over other regexes.
///
/// If no named patterns were specified, it will search for all available
/// patterns from the `PATTERNS` catalog.
fn find_raw_spans<'a>(
    lines: &'a [&'a str],
    named_patterns: &'a [NamedPattern],
    custom_patterns: &'a [CustomPattern],
    use_all_patterns: bool,
) -> Vec<RawSpan<'a>> {
    // Collect references to all regexes: static + patterns compiled during CLI parsing.
    let mut all_regexes: Vec<(&str, &Regex)> = Vec::new();
    all_regexes.extend(EXCLUDE_REGEXES.iter().map(|(n, r)| (*n, r)));
    all_regexes.extend(
        custom_patterns
            .iter()
            .map(|pattern| ("custom", pattern.as_regex())),
    );
    if use_all_patterns {
        all_regexes.extend(PATTERN_REGEXES.iter().map(|(n, r)| (*n, r)));
    } else {
        all_regexes.extend(
            named_patterns
                .iter()
                .map(|NamedPattern(name, regex)| (name.as_str(), regex)),
        );
    }

    let mut raw_spans = Vec::new();

    for (index, line) in lines.iter().enumerate() {
        // Chunk is the remainder of the line to be searched for matches.
        // This advances iteratively, until no matches can be found.
        let mut chunk: &str = line;
        let mut offset: i32 = 0;

        // Use all avail regexes to match the chunk and select the match
        // occuring the earliest on the chunk. Save its matched text and
        // position in a `RawSpan` struct.
        loop {
            // For each available regex, find the first non-empty match and
            // retain its captures. All indices are relative to the chunk.
            let chunk_matches = all_regexes
                .iter()
                .filter_map(|(pat_name, reg)| {
                    reg.captures_iter(chunk)
                        .find(|captures| {
                            captures
                                .get(0)
                                .is_some_and(|reg_match| !reg_match.is_empty())
                        })
                        .map(|captures| (pat_name, captures))
                })
                .collect::<Vec<_>>();

            if chunk_matches.is_empty() {
                break;
            }

            // First match on the chunk.
            let (pat_name, captures) = chunk_matches
                .iter()
                .min_by_key(|(_, captures)| {
                    captures
                        .get(0)
                        .expect("Regex captures always include group zero.")
                        .start()
                })
                .unwrap();
            let reg_match = captures
                .get(0)
                .expect("Regex captures always include group zero.");

            // Never hint or break ansi color sequences.
            if **pat_name != "ansi_colors" {
                let capture = captures
                    .get(1)
                    .filter(|capture| !capture.as_str().is_empty());
                debug_assert!(
                    **pat_name == "custom" || capture.is_some(),
                    "built-in pattern {pat_name} must provide a non-empty capture group"
                );

                // A custom pattern can have an optional or empty first capture.
                // Skip matches that do not yield text to select.
                if let Some(capture) = capture {
                    raw_spans.push(RawSpan {
                        x: offset + capture.start() as i32,
                        y: index as i32,
                        pattern: pat_name,
                        text: capture.as_str(),
                    });
                }
            }

            chunk = chunk
                .get(reg_match.end()..)
                .expect("The chunk must be larger than the regex match.");
            offset += reg_match.end() as i32;
        }
    }

    raw_spans
}

/// Associate a hint to each `RawSpan`, returning a vector of `Span`.
///
/// If `unique` is `true`, all duplicate spans will have the same hint.
/// For copying text spans, this seems easier and more natural.
/// If `unique` is `false`, duplicate spans will have their own hint.
fn associate_generated_hints<'a>(
    raw_spans: &[RawSpan<'a>],
    alphabet: &'a Alphabet,
    unique: bool,
) -> Vec<Span<'a>> {
    let hints = alphabet.make_hints(raw_spans.len());
    let mut hints_iter = hints.iter();

    let mut result: Vec<Span<'a>> = vec![];

    if unique {
        // Map (text, hint)
        let mut known: collections::HashMap<&str, &str> = collections::HashMap::new();

        for raw_span in raw_spans {
            let hint: &str = known.entry(raw_span.text).or_insert_with(|| {
                hints_iter
                    .next()
                    .expect("We should have as many hints as necessary, even invisible ones.")
            });

            result.push(Span {
                x: raw_span.x,
                y: raw_span.y,
                pattern: raw_span.pattern,
                text: raw_span.text,
                hint: hint.to_string(),
                hint_kind: HintKind::Generated,
            });
        }
    } else {
        for raw_span in raw_spans {
            let hint = hints_iter
                .next()
                .expect("We should have as many hints as necessary, even invisible ones.");

            result.push(Span {
                x: raw_span.x,
                y: raw_span.y,
                pattern: raw_span.pattern,
                text: raw_span.text,
                hint: hint.to_string(),
                hint_kind: HintKind::Generated,
            });
        }
    }

    result
}

/// Builds a `SequenceTrie` that helps determine if a sequence of keys
/// entered by the user corresponds to a match. This kind of lookup
/// directly returns a reference to the corresponding `Span` if any.
fn build_lookup_trie<'a>(spans: &'a [Span<'a>]) -> SequenceTrie<char, usize> {
    let mut trie = SequenceTrie::new();

    for (index, span) in spans.iter().enumerate() {
        if span.hint_kind == HintKind::Absent {
            continue;
        }
        let hint_chars = span.hint.chars().collect::<Vec<char>>();

        // no need to insert twice the same hint
        if trie.get(&hint_chars).is_none() {
            trie.insert_owned(hint_chars, index);
        }
    }

    trie
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(hint: &str, kind: HintKind) -> Span<'static> {
        Span {
            x: 0,
            y: 0,
            pattern: "custom",
            text: "text",
            hint: hint.to_string(),
            hint_kind: kind,
        }
    }

    #[test]
    fn lookup_trie_skips_absent_hints_and_keeps_first_shared_representative() {
        let spans = vec![
            span("a", HintKind::Generated),
            span("", HintKind::Absent),
            span("a", HintKind::Generated),
            span("8", HintKind::Natural),
        ];
        let trie = build_lookup_trie(&spans);

        assert_eq!(trie.get(&vec!['a']), Some(&0));
        assert_eq!(trie.get(&vec!['8']), Some(&3));
        assert_eq!(trie.get(&vec![]), None);
    }
}
