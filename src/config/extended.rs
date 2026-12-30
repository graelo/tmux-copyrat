use std::collections::HashMap;
use std::fmt;

use clap::{Args, Parser, ValueEnum};

use super::basic;
use crate::{Error, Result, textbuf::alphabet, tmux, ui};

#[derive(Parser, Debug)]
#[clap(author, about, version)]
pub enum MainConfig {
    /// Run tmux-copyrat.
    Run {
        #[command(flatten)]
        config_ext: ConfigExt,
    },
    /// Print the tmux plugin config file for initial configuration.
    Init,
}

/// Extended configuration for handling Tmux-specific configuration (options
/// and outputs). This is only used by `tmux-copyrat` and parsed from command
/// line.
#[derive(Args, Debug)]
pub struct ConfigExt {
    /// Don't read options from Tmux.
    ///
    /// By default, options formatted like `copyrat-*` are read from tmux.
    /// However, you should consider reading them from the config file (the
    /// default option) as this saves both a command call (about 10ms) and a
    /// Regex compilation.
    #[arg(short = 'n', long)]
    pub ignore_tmux_options: bool,

    /// Name of the copyrat temporary Tmux window.
    ///
    /// Copyrat is launched in a temporary window of that name. The only pane
    /// in this temp window gets swapped with the current active one for
    /// in-place searching, then swapped back and killed after we exit.
    #[arg(short = 'W', long, default_value = "[copyrat]")]
    pub window_name: String,

    /// Capture visible area or entire pane history.
    #[arg(
        value_enum,
        long,
        rename_all = "kebab-case",
        default_value = "visible-area"
    )]
    pub capture_region: CaptureRegion,

    /// Name of the copy-to-clipboard executable.
    ///
    /// If during execution, the output destination is set to be clipboard,
    /// then copyrat will pipe the selected text to this executable.
    /// On macOS, this is `pbcopy`, on Linux, this is `xclip`.
    #[arg(long, default_value = "pbcopy")]
    pub clipboard_exe: String,

    // Include fields from the basic config
    #[command(flatten)]
    pub basic_config: basic::Config,
}

fn apply_natural_hints_option(
    config: &mut basic::Config,
    from_cli: bool,
    value: &str,
) -> Result<()> {
    if !from_cli {
        config.natural_hints = value.parse::<bool>()?;
    }
    Ok(())
}

impl ConfigExt {
    /// Finalize the ConfigExt by merging the tmux options.
    pub fn build(mut self) -> Result<ConfigExt> {
        if !self.ignore_tmux_options {
            let tmux_options: HashMap<String, String> = tmux::get_options("@copyrat-")?;

            // Override default values with those coming from tmux. An explicit
            // CLI natural-hints flag takes precedence over a false tmux value.
            let inner = &mut self.basic_config;
            let natural_hints_from_cli = inner.natural_hints;

            for (name, value) in &tmux_options {
                log::debug!("Processing tmux option: {name} = {value}");
                match name.as_ref() {
                    // Note: @copyrat-capture-region is intentionally not read here.
                    // The capture region is determined by which keyswitch is used
                    // (prefix+t for visible-area, prefix+T for entire-history).
                    "@copyrat-alphabet" => {
                        inner.alphabet = alphabet::parse_alphabet(value)?;
                    }
                    "@copyrat-reverse" => {
                        inner.reverse = value.parse::<bool>()?;
                    }
                    "@copyrat-unique-hint" => {
                        inner.unique_hint = value.parse::<bool>()?;
                    }
                    "@copyrat-natural-hints" => {
                        apply_natural_hints_option(inner, natural_hints_from_cli, value)?;
                    }
                    "@copyrat-focus-wrap-around" => {
                        inner.focus_wrap_around = value.parse::<bool>()?
                    }

                    "@copyrat-text-fg" => inner.colors.text_fg = ui::colors::parse_color(value)?,
                    "@copyrat-text-bg" => inner.colors.text_bg = ui::colors::parse_color(value)?,
                    "@copyrat-span-fg" => inner.colors.span_fg = ui::colors::parse_color(value)?,
                    "@copyrat-span-bg" => inner.colors.span_bg = ui::colors::parse_color(value)?,
                    "@copyrat-focused-fg" => {
                        inner.colors.focused_fg = ui::colors::parse_color(value)?
                    }
                    "@copyrat-focused-bg" => {
                        inner.colors.focused_bg = ui::colors::parse_color(value)?
                    }
                    "@copyrat-hint-fg" => inner.colors.hint_fg = ui::colors::parse_color(value)?,
                    "@copyrat-hint-bg" => inner.colors.hint_bg = ui::colors::parse_color(value)?,

                    "@copyrat-hint-alignment" => {
                        let case_insensitive = true;
                        inner.hint_alignment = ui::HintAlignment::from_str(value, case_insensitive)
                            .map_err(Error::ExpectedEnumVariant)?
                    }
                    "@copyrat-hint-style" => {
                        let case_insensitive = true;
                        inner.hint_style_arg = Some(
                            basic::HintStyleArg::from_str(value, case_insensitive)
                                .map_err(Error::ExpectedEnumVariant)?,
                        )
                    }
                    "@copyrat-hint-surroundings" => {
                        inner.hint_surroundings = basic::try_parse_chars(value)?;
                    }
                    "@copyrat-default-output" => {
                        let case_insensitive = true;
                        inner.default_output = OutputDestination::from_str(value, case_insensitive)
                            .map_err(Error::ExpectedEnumVariant)?
                    }

                    "@copyrat-multi-select" => {
                        inner.multi_select = value.parse::<bool>()?;
                    }
                    "@copyrat-separator" => {
                        inner.separator = value.clone();
                    }
                    "@copyrat-selected-fg" => {
                        inner.colors.selected_fg = ui::colors::parse_color(value)?
                    }
                    "@copyrat-selected-bg" => {
                        inner.colors.selected_bg = ui::colors::parse_color(value)?
                    }

                    // Ignore unknown options.
                    _ => (),
                }
            }
        }

        Ok(self)
    }
}

/// Specifies which region of the terminal buffer to capture.
#[derive(Debug, Clone, ValueEnum, Parser)]
pub enum CaptureRegion {
    /// The entire history.
    // This will end up sending `-S - -E -` to `tmux capture-pane`.
    EntireHistory,
    /// The visible area.
    VisibleArea,
    ///// Region from start line to end line
    /////
    ///// This works as defined in tmux's docs (order does not matter).
    //Region(i32, i32),
}

/// Describes the type of buffer the selected should be copied to: either a
/// tmux buffer or the system clipboard.
#[derive(Clone, Debug, ValueEnum)]
pub enum OutputDestination {
    /// The selection will be copied to the tmux buffer.
    Tmux,
    /// The selection will be copied to the system clipboard.
    Clipboard,
}

impl OutputDestination {
    /// Toggle between Tmux buffer and system Clipboard destinations.
    pub fn toggle(&mut self) {
        match *self {
            Self::Tmux => *self = Self::Clipboard,
            Self::Clipboard => *self = Self::Tmux,
        }
    }
}

impl fmt::Display for OutputDestination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tmux => write!(f, "tmux buffer"),
            Self::Clipboard => write!(f, "clipboard"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn natural_hints_cli_flag_beats_false_tmux_option() {
        let mut config = basic::Config::try_parse_from(["copyrat", "--natural-hints"]).unwrap();

        apply_natural_hints_option(&mut config, true, "false").unwrap();
        assert!(config.natural_hints);
    }

    #[test]
    fn natural_hints_tmux_option_applies_without_cli_flag() {
        let mut config = basic::Config::try_parse_from(["copyrat"]).unwrap();

        apply_natural_hints_option(&mut config, false, "true").unwrap();
        assert!(config.natural_hints);
    }

    #[test]
    fn test_output_destination_toggle() {
        let mut dest = OutputDestination::Tmux;
        dest.toggle();
        assert!(matches!(dest, OutputDestination::Clipboard));
        dest.toggle();
        assert!(matches!(dest, OutputDestination::Tmux));
    }

    #[test]
    fn test_output_destination_display() {
        assert_eq!(OutputDestination::Tmux.to_string(), "tmux buffer");
        assert_eq!(OutputDestination::Clipboard.to_string(), "clipboard");
    }
}
