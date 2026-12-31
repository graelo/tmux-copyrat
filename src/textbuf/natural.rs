use std::collections::{HashMap, HashSet};

use unicode_segmentation::UnicodeSegmentation;

use super::alphabet::{Alphabet, parse_alphabet};
use super::raw_span::RawSpan;
use super::span::HintKind;

/// A hint assigned to one hint unit. Empty generated hints are never produced
/// by this allocator; `Absent` represents capacity overflow explicitly.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct AssignedHint {
    pub hint: String,
    pub kind: HintKind,
}

impl AssignedHint {
    fn absent() -> Self {
        Self {
            hint: String::new(),
            kind: HintKind::Absent,
        }
    }

    fn generated(hint: String) -> Self {
        Self {
            hint,
            kind: HintKind::Generated,
        }
    }

    fn natural(hint: char) -> Self {
        Self {
            hint: hint.to_string(),
            kind: HintKind::Natural,
        }
    }
}

#[derive(Debug)]
struct Unit<'a> {
    text: &'a str,
    members: Vec<usize>,
    candidate: Option<char>,
}

#[derive(Debug)]
struct Plan {
    letters: Vec<char>,
    retained: Vec<bool>,
    covers_all: bool,
}

/// Assign hints in document order. Fallback hints are allocated in traversal
/// order, while natural-hint revocation always uses document order.
pub(super) fn associate_hints<'a>(
    lines: &[&str],
    raw_spans: &[RawSpan<'a>],
    alphabet: &Alphabet,
    unique: bool,
    reverse: bool,
) -> Vec<AssignedHint> {
    let (mut units, span_units) = build_units(raw_spans, unique);
    find_candidates(lines, raw_spans, &mut units);

    let mut lead_counts: HashMap<char, usize> = HashMap::new();
    for unit in &units {
        if let Some(lead) = unit.candidate {
            *lead_counts.entry(lead).or_default() += 1;
        }
    }

    let initial_naturals: Vec<bool> = units
        .iter()
        .map(|unit| {
            unit.candidate
                .is_some_and(|lead| lead_counts.get(&lead) == Some(&1))
        })
        .collect();

    let configured_letters = alphabet.letters();
    let configured_plan = make_plan(&units, &initial_naturals, configured_letters);
    let longest_letters = parse_alphabet("longest")
        .expect("the longest alphabet is built in")
        .letters();

    let plan = if configured_plan.covers_all || configured_plan.letters == longest_letters {
        configured_plan
    } else {
        // Re-evaluate the original candidates: revocations needed for a small
        // alphabet must not leak into the larger alphabet.
        make_plan(&units, &initial_naturals, longest_letters)
    };

    assign(plan, units, span_units, raw_spans.len(), reverse)
}

fn build_units<'a>(raw_spans: &[RawSpan<'a>], unique: bool) -> (Vec<Unit<'a>>, Vec<usize>) {
    let mut units: Vec<Unit<'a>> = Vec::new();
    let mut span_units = Vec::with_capacity(raw_spans.len());
    let mut by_text: HashMap<&'a str, usize> = HashMap::new();

    for (span_index, raw_span) in raw_spans.iter().enumerate() {
        let unit_index = if unique {
            if let Some(&index) = by_text.get(raw_span.text) {
                index
            } else {
                let index = units.len();
                units.push(Unit {
                    text: raw_span.text,
                    members: Vec::new(),
                    candidate: None,
                });
                by_text.insert(raw_span.text, index);
                index
            }
        } else {
            let index = units.len();
            units.push(Unit {
                text: raw_span.text,
                members: Vec::new(),
                candidate: None,
            });
            index
        };

        units[unit_index].members.push(span_index);
        span_units.push(unit_index);
    }

    (units, span_units)
}

fn find_candidates<'a>(lines: &[&str], raw_spans: &[RawSpan<'a>], units: &mut [Unit<'a>]) {
    for unit in units {
        let Some(lead) = unit.text.chars().next() else {
            continue;
        };
        if !is_eligible_key(lead) {
            continue;
        }

        // With shared hints, every occurrence must be safe to render. Looking
        // at the surrounding line also catches a combining character just
        // outside the capture but attached to its first glyph.
        if unit
            .members
            .iter()
            .all(|&span_index| has_standalone_lead(lines, &raw_spans[span_index], lead))
        {
            unit.candidate = Some(lead);
        }
    }
}

fn is_eligible_key(ch: char) -> bool {
    ch.is_ascii_graphic() && !ch.is_ascii_uppercase() && ch != 'n' && ch != 'y'
}

fn has_standalone_lead(lines: &[&str], raw_span: &RawSpan<'_>, lead: char) -> bool {
    let Ok(y) = usize::try_from(raw_span.y) else {
        return false;
    };
    let Ok(x) = usize::try_from(raw_span.x) else {
        return false;
    };
    let Some(line) = lines.get(y) else {
        return false;
    };
    let Some(suffix) = line.get(x..) else {
        return false;
    };
    if !suffix.starts_with(raw_span.text) {
        return false;
    }

    // Segment the full line so a cluster that starts before the capture (for
    // example a Prepend character) also disqualifies the leading key.
    UnicodeSegmentation::grapheme_indices(*line, true)
        .find(|(start, _)| *start == x)
        .is_some_and(|(_, cluster)| cluster.len() == 1 && cluster.as_bytes()[0] == lead as u8)
}

/// Choose the minimum revocations for one alphabet. Units are in document
/// order, so reversing the candidate indices implements latest-first revocation.
fn make_plan(units: &[Unit<'_>], initial: &[bool], letters: Vec<char>) -> Plan {
    let m = letters.len();
    let mut retained = initial.to_vec();
    let mut retained_total = retained.iter().filter(|&&keep| keep).count();
    let mut retained_inside = units
        .iter()
        .zip(&retained)
        .filter(|(unit, keep)| **keep && unit.candidate.is_some_and(|lead| letters.contains(&lead)))
        .count();

    let revocation_order: Vec<usize> = units
        .iter()
        .zip(initial)
        .enumerate()
        .filter(|(_, (unit, keep))| {
            **keep && unit.candidate.is_some_and(|lead| letters.contains(&lead))
        })
        .map(|(index, _)| index)
        .rev()
        .collect();
    let mut next_revocation = 0;

    loop {
        let available = m - retained_inside;
        let fallback_count = units.len() - retained_total;
        let fits = fallback_count <= available * m;

        if fits || m <= 1 || next_revocation == revocation_order.len() {
            break;
        }

        let unit_index = revocation_order[next_revocation];
        next_revocation += 1;
        retained[unit_index] = false;
        retained_total -= 1;
        retained_inside -= 1;
    }

    let available = m - retained_inside;
    let fallback_count = units.len() - retained_total;
    let covers_all = fallback_count <= available * m;

    Plan {
        letters,
        retained,
        covers_all,
    }
}

fn assign(
    plan: Plan,
    units: Vec<Unit<'_>>,
    span_units: Vec<usize>,
    span_count: usize,
    reverse: bool,
) -> Vec<AssignedHint> {
    let Plan {
        letters,
        retained,
        covers_all: _,
    } = plan;
    let mut unit_assignments = vec![AssignedHint::absent(); units.len()];
    let mut natural_keys = HashSet::new();

    for (index, unit) in units.iter().enumerate() {
        if retained[index] {
            let lead = unit.candidate.expect("retained units have a candidate");
            natural_keys.insert(lead);
            unit_assignments[index] = AssignedHint::natural(lead);
        }
    }

    let fallback_units = fallback_unit_order(&span_units, &retained, span_count, reverse);
    let available = letters
        .iter()
        .filter(|lead| !natural_keys.contains(lead))
        .count();
    let assignable = fallback_units.len().min(available * letters.len());
    let hints = generated_hints(&letters, &natural_keys, assignable);

    for (unit_index, hint) in fallback_units.into_iter().zip(hints) {
        unit_assignments[unit_index] = AssignedHint::generated(hint);
    }

    span_units
        .into_iter()
        .map(|unit_index| unit_assignments[unit_index].clone())
        .collect()
}

fn fallback_unit_order(
    span_units: &[usize],
    retained: &[bool],
    span_count: usize,
    reverse: bool,
) -> Vec<usize> {
    let mut seen = vec![false; retained.len()];
    let mut ordered = Vec::new();

    for position in 0..span_count {
        let span_index = if reverse {
            span_count - 1 - position
        } else {
            position
        };
        let unit_index = span_units[span_index];
        if !retained[unit_index] && !seen[unit_index] {
            seen[unit_index] = true;
            ordered.push(unit_index);
        }
    }

    ordered
}

/// Construct exactly `count` prefix-free generated hints, maximizing singles.
fn generated_hints(letters: &[char], natural_keys: &HashSet<char>, count: usize) -> Vec<String> {
    let leads: Vec<char> = letters
        .iter()
        .copied()
        .filter(|lead| !natural_keys.contains(lead))
        .collect();
    let a = leads.len();
    let m = letters.len();
    let count = count.min(a * m);

    if count == 0 {
        return Vec::new();
    }

    let single_count = if m > 1 {
        count.min(a).min((a * m - count) / (m - 1))
    } else {
        count.min(a)
    };

    let mut hints: Vec<String> = leads[..single_count]
        .iter()
        .map(|lead| lead.to_string())
        .collect();
    let mut remaining = count - single_count;

    for &lead in &leads[single_count..] {
        for &suffix in letters {
            if remaining == 0 {
                break;
            }
            hints.push(format!("{lead}{suffix}"));
            remaining -= 1;
        }
        if remaining == 0 {
            break;
        }
    }

    debug_assert_eq!(hints.len(), count);
    hints
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw_span<'a>(text: &'a str, x: i32, y: i32) -> RawSpan<'a> {
        RawSpan {
            x,
            y,
            pattern: "custom",
            text,
        }
    }

    fn line_spans<'a>(lines: &[&'a str]) -> Vec<RawSpan<'a>> {
        lines
            .iter()
            .enumerate()
            .map(|(y, text)| raw_span(text, 0, y as i32))
            .collect()
    }

    #[test]
    fn issue_digits_use_natural_hints_when_unique() {
        let lines = [
            "8231c43", "0ddeeee", "9710c60", "74305e5", "60c9419", "420bd88", "3fd37d8", "6776ab1",
            "603a689", "96667f1",
        ];
        let raw_spans = line_spans(&lines);
        let assignments = associate_hints(
            &lines,
            &raw_spans,
            &Alphabet("abcd".to_string()),
            false,
            false,
        );

        let actual: Vec<(&str, HintKind)> = assignments
            .iter()
            .map(|assignment| (assignment.hint.as_str(), assignment.kind))
            .collect();
        assert_eq!(
            actual,
            [
                ("8", HintKind::Natural),
                ("0", HintKind::Natural),
                ("a", HintKind::Generated),
                ("7", HintKind::Natural),
                ("b", HintKind::Generated),
                ("4", HintKind::Natural),
                ("3", HintKind::Natural),
                ("c", HintKind::Generated),
                ("da", HintKind::Generated),
                ("db", HintKind::Generated),
            ]
        );
    }

    #[test]
    fn every_member_of_a_collision_gets_a_generated_hint() {
        let lines = ["apple", "apricot"];
        let raw_spans = line_spans(&lines);
        let assignments = associate_hints(
            &lines,
            &raw_spans,
            &Alphabet("abcd".to_string()),
            false,
            false,
        );

        assert_eq!(assignments[0].hint, "a");
        assert_eq!(assignments[1].hint, "b");
        assert!(
            assignments
                .iter()
                .all(|assignment| assignment.kind == HintKind::Generated)
        );
    }

    #[test]
    fn reserved_uppercase_and_non_ascii_leads_are_ineligible() {
        let lines = ["Alpha", "north", "yellow", "élan"];
        let raw_spans = line_spans(&lines);
        let assignments = associate_hints(
            &lines,
            &raw_spans,
            &Alphabet("abcd".to_string()),
            false,
            false,
        );

        assert!(
            assignments
                .iter()
                .all(|assignment| assignment.kind == HintKind::Generated)
        );
    }

    #[test]
    fn combining_mark_outside_capture_disqualifies_natural_hint() {
        let lines = ["a\u{301}", "b"];
        let raw_spans = vec![raw_span("a", 0, 0), raw_span("b", 0, 1)];
        let assignments = associate_hints(
            &lines,
            &raw_spans,
            &Alphabet("abcd".to_string()),
            false,
            false,
        );

        assert_eq!(assignments[0].kind, HintKind::Generated);
        assert_eq!(assignments[0].hint, "a");
        assert_eq!(assignments[1].kind, HintKind::Natural);
        assert_eq!(assignments[1].hint, "b");
    }

    #[test]
    fn prepend_character_before_capture_disqualifies_natural_hint() {
        let lines = ["\u{600}8", "9"];
        let raw_spans = vec![
            raw_span("8", "\u{600}".len() as i32, 0),
            raw_span("9", 0, 1),
        ];
        let assignments = associate_hints(
            &lines,
            &raw_spans,
            &Alphabet("abcd".to_string()),
            false,
            false,
        );

        assert_eq!(assignments[0].kind, HintKind::Generated);
        assert_eq!(assignments[0].hint, "a");
        assert_eq!(assignments[1].kind, HintKind::Natural);
        assert_eq!(assignments[1].hint, "9");
    }

    #[test]
    fn shared_unit_requires_every_occurrence_to_be_standalone() {
        let lines = ["a", "a\u{301}"];
        let raw_spans = vec![raw_span("a", 0, 0), raw_span("a", 0, 1)];
        let assignments = associate_hints(
            &lines,
            &raw_spans,
            &Alphabet("abcd".to_string()),
            true,
            false,
        );

        assert_eq!(assignments[0], assignments[1]);
        assert_eq!(assignments[0].kind, HintKind::Generated);
        assert_eq!(assignments[0].hint, "a");
    }

    #[test]
    fn capacity_pressure_revokes_only_the_latest_natural() {
        let owned_lines = vec![
            "alpha".to_string(),
            "bravo".to_string(),
            "X0".to_string(),
            "X1".to_string(),
            "X2".to_string(),
            "X3".to_string(),
            "X4".to_string(),
            "X5".to_string(),
            "X6".to_string(),
            "X7".to_string(),
            "X8".to_string(),
        ];
        let lines: Vec<&str> = owned_lines.iter().map(String::as_str).collect();
        let raw_spans = line_spans(&lines);
        let assignments = associate_hints(
            &lines,
            &raw_spans,
            &Alphabet("abcd".to_string()),
            false,
            false,
        );

        assert_eq!(assignments[0].kind, HintKind::Natural);
        assert_eq!(assignments[0].hint, "a");
        assert_eq!(assignments[1].kind, HintKind::Generated);
        assert_eq!(assignments[1].hint, "ba");
        assert_eq!(
            assignments
                .iter()
                .filter(|assignment| assignment.kind == HintKind::Natural)
                .count(),
            1
        );
        assert!(
            assignments
                .iter()
                .all(|assignment| assignment.kind != HintKind::Absent)
        );
        assert!(
            assignments
                .iter()
                .all(|assignment| assignment.hint.chars().all(|ch| "abcd".contains(ch)))
        );
    }

    #[test]
    fn longest_re_evaluates_the_original_natural_candidates() {
        let lines = ["alpha", "X0", "X1"];
        let raw_spans = line_spans(&lines);
        let assignments =
            associate_hints(&lines, &raw_spans, &Alphabet("a".to_string()), false, false);

        assert_eq!(assignments[0].kind, HintKind::Natural);
        assert_eq!(assignments[0].hint, "a");
        assert_eq!(assignments[1].hint, "o");
        assert_eq!(assignments[2].hint, "e");
    }

    #[test]
    fn fallback_hints_follow_reverse_traversal_but_spans_stay_in_document_order() {
        let lines = ["X0", "X1", "X2"];
        let raw_spans = line_spans(&lines);
        let assignments =
            associate_hints(&lines, &raw_spans, &Alphabet("ab".to_string()), false, true);

        let hints: Vec<&str> = assignments
            .iter()
            .map(|assignment| assignment.hint.as_str())
            .collect();
        assert_eq!(hints, ["bb", "ba", "a"]);
    }

    #[test]
    fn shared_units_are_allocated_once_in_traversal_order() {
        let lines = ["X0", "same", "X1", "same"];
        let raw_spans = line_spans(&lines);
        let assignments =
            associate_hints(&lines, &raw_spans, &Alphabet("ab".to_string()), true, true);

        assert_eq!(assignments[0].hint, "b");
        assert_eq!(assignments[1].kind, HintKind::Natural);
        assert_eq!(assignments[1].hint, "s");
        assert_eq!(assignments[2].hint, "a");
        assert_eq!(assignments[1], assignments[3]);
    }

    #[test]
    fn overflow_is_absent_not_an_empty_or_duplicate_hint() {
        let lines = [""];
        let raw_spans: Vec<RawSpan<'_>> = (0..2402).map(|_| raw_span("X", 0, 0)).collect();
        let assignments =
            associate_hints(&lines, &raw_spans, &Alphabet("a".to_string()), false, false);

        assert_eq!(assignments.len(), 2402);
        assert_eq!(assignments[2401].kind, HintKind::Absent);
        assert!(assignments[2401].hint.is_empty());
        let hints: HashSet<&str> = assignments[..2401]
            .iter()
            .map(|assignment| assignment.hint.as_str())
            .collect();
        assert_eq!(hints.len(), 2401);
        assert!(!hints.contains(""));
    }

    #[test]
    fn generated_hints_are_prefix_free_and_maximize_singles() {
        let alphabet = ['a', 'b', 'c', 'd'];

        for m in 1..=alphabet.len() {
            let letters = &alphabet[..m];
            for mask in 0..(1 << m) {
                let natural_keys: HashSet<char> = letters
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| mask & (1 << index) != 0)
                    .map(|(_, &ch)| ch)
                    .collect();
                let available = m - natural_keys.len();

                for count in 0..=(available * m) {
                    let hints = generated_hints(letters, &natural_keys, count);
                    assert_eq!(hints.len(), count);
                    assert_eq!(hints.iter().collect::<HashSet<_>>().len(), count);

                    let singles = hints.iter().filter(|hint| hint.len() == 1).count();
                    assert!(singles <= count.min(available));
                    assert!(count - singles <= (available - singles) * m);
                    if singles < count.min(available) {
                        assert!(count - singles - 1 > (available - singles - 1) * m);
                    }

                    let all_hints: Vec<String> = natural_keys
                        .iter()
                        .map(|ch| ch.to_string())
                        .chain(hints.iter().cloned())
                        .collect();
                    for (index, hint) in all_hints.iter().enumerate() {
                        for other in &all_hints[index + 1..] {
                            assert!(!other.starts_with(hint), "{hint} prefixes {other}");
                            assert!(!hint.starts_with(other), "{other} prefixes {hint}");
                        }
                    }
                }
            }
        }
    }
}
