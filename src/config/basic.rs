use std::{fmt::Display, str::FromStr};

use clap::{ArgAction, Parser, ValueEnum};

use crate::{
    Error, Result,
    config::extended::OutputDestination,
    textbuf::{CustomPattern, alphabet, regexes},
    ui,
};

/// Main configuration, parsed from command line.
#[derive(Parser, Debug)]
#[clap(author, about, version)]
pub struct Config {
    /// Alphabet to draw hints from.
    ///
    /// Possible values are "{A}", "{A}-homerow", "{A}-left-hand",
    /// "{A}-right-hand", where "{A}" is one of "qwerty", "azerty", "qwertz"
    /// "dvorak", "colemak".
    ///
    /// # Examples
    ///
    /// "qwerty", "dvorak-homerow", "azerty-right-hand".
    #[arg(
        short = 'k',
        long,
        default_value = "dvorak",
        value_parser(alphabet::parse_alphabet)
    )]
    pub alphabet: alphabet::Alphabet,

    /// Use all available regex patterns.
    #[arg(short = 'A', long = "all-patterns")]
    pub use_all_patterns: bool,

    /// Pattern names to use ("email", ... see doc).
    #[arg(
        short = 'x',
        long = "pattern-name",
        value_parser(regexes::parse_pattern_name)
    )]
    pub named_patterns: Vec<regexes::NamedPattern>,

    /// Additional regex patterns ("(foo.*)bar", etc). The first capture
    /// group's text is selectable.
    #[arg(short = 'X', long, value_parser(CustomPattern::from_str))]
    pub custom_patterns: Vec<CustomPattern>,

    /// Assign hints starting from the bottom of the screen.
    #[arg(short, long, action = ArgAction::SetTrue)]
    pub reverse: bool,

    /// Keep the same hint for identical spans.
    #[arg(short, long, action = ArgAction::SetTrue)]
    pub unique_hint: bool,

    /// Use a unique leading character from the match as its hint when possible.
    #[arg(long, action = ArgAction::SetTrue)]
    pub natural_hints: bool,

    /// Move focus back to first/last span.
    #[arg(short = 'w', long, action = ArgAction::SetTrue)]
    pub focus_wrap_around: bool,

    #[command(flatten)]
    pub colors: ui::colors::UiColors,

    /// Align hint with its span.
    #[arg(long, value_enum, default_value_t = ui::HintAlignment::Leading)]
    pub hint_alignment: ui::HintAlignment,

    /// Optional hint styling.
    ///
    /// Underline or surround the hint for increased visibility.
    /// If not provided, only the hint colors will be used.
    #[arg(short = 's', long = "hint-style", rename_all = "lowercase", value_enum)]
    pub hint_style_arg: Option<HintStyleArg>,

    /// Chars surrounding each hint, used with `Surround` style.
    #[clap(
        long,
        // default_value_t = HintSurroundingsArg{open: '{', close: '}'},
        default_value = "{}",
        value_parser(try_parse_chars)
    )]
    pub hint_surroundings: HintSurroundingsArg,

    /// Default output destination for copied text.
    ///
    /// Can be toggled at runtime with the space key.
    #[arg(value_enum, long, rename_all = "kebab-case", default_value = "tmux")]
    pub default_output: OutputDestination,

    /// Enable multi-select mode: type hints to toggle spans, confirm with Enter.
    #[arg(short = 'm', long, action = ArgAction::SetTrue)]
    pub multi_select: bool,

    /// Separator for joining selected texts in multi-select mode.
    #[arg(short = 'S', long, default_value = " ")]
    pub separator: String,
}

/// Type introduced due to parsing limitation,
/// as we cannot directly parse tuples into ui::HintStyle.
#[derive(Debug, Clone, ValueEnum)]
pub enum HintStyleArg {
    Bold,
    Italic,
    Underline,
    Surround,
}

#[derive(Debug, Clone)]
pub struct HintSurroundingsArg {
    pub open: char,
    pub close: char,
}

impl Display for HintSurroundingsArg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.open, self.close)
    }
}

/// Try to parse a `&str` into a tuple of `char`s.
pub(crate) fn try_parse_chars(src: &str) -> Result<HintSurroundingsArg> {
    if src.chars().count() != 2 {
        return Err(Error::ExpectedSurroundingPair);
    }

    let mut chars = src.chars();
    Ok(HintSurroundingsArg {
        open: chars.next().unwrap(),
        close: chars.next().unwrap(),
    })
}

impl Config {
    pub fn hint_style(&self) -> Option<ui::HintStyle> {
        match &self.hint_style_arg {
            None => None,
            Some(style) => match style {
                HintStyleArg::Bold => Some(ui::HintStyle::Bold),
                HintStyleArg::Italic => Some(ui::HintStyle::Italic),
                HintStyleArg::Underline => Some(ui::HintStyle::Underline),
                HintStyleArg::Surround => {
                    let HintSurroundingsArg { open, close } = self.hint_surroundings;
                    Some(ui::HintStyle::Surround(open, close))
                }
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn natural_hints_are_opt_in() {
        let default = Config::try_parse_from(["copyrat"]).unwrap();
        assert!(!default.natural_hints);

        let enabled = Config::try_parse_from(["copyrat", "--natural-hints"]).unwrap();
        assert!(enabled.natural_hints);
    }

    #[test]
    fn try_parse_chars_valid() {
        let result = try_parse_chars("{}").unwrap();
        assert_eq!(result.open, '{');
        assert_eq!(result.close, '}');
    }

    #[test]
    fn try_parse_chars_brackets() {
        let result = try_parse_chars("[]").unwrap();
        assert_eq!(result.open, '[');
        assert_eq!(result.close, ']');
    }

    #[test]
    fn try_parse_chars_unicode() {
        let result = try_parse_chars("«»").unwrap();
        assert_eq!(result.open, '«');
        assert_eq!(result.close, '»');
    }

    #[test]
    fn try_parse_chars_single_char_rejected() {
        assert!(try_parse_chars("x").is_err());
    }

    #[test]
    fn try_parse_chars_three_chars_rejected() {
        assert!(try_parse_chars("abc").is_err());
    }

    #[test]
    fn try_parse_chars_empty_rejected() {
        assert!(try_parse_chars("").is_err());
    }
}
