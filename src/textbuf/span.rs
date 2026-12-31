/// Identifies how a span's hint was assigned. `Absent` is used only when the
/// opt-in natural-hint allocator cannot give every unit a distinct hint.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HintKind {
    Generated,
    Natural,
    Absent,
}

/// Represents some span of text, its location on screen, the pattern that
/// created it, and the associated hint.
#[derive(Debug)]
pub struct Span<'a> {
    pub x: i32,
    pub y: i32,
    pub pattern: &'a str,
    pub text: &'a str,
    pub hint: String,
    pub hint_kind: HintKind,
}
