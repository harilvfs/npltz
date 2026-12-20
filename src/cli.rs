use clap::builder::styling::{AnsiColor, Style};
use clap::{ArgAction, Parser, Subcommand};

pub fn styles() -> clap::builder::Styles {
    clap::builder::Styles::styled()
        .header(Style::new().fg_color(Some(AnsiColor::Green.into())).bold())
        .usage(Style::new().fg_color(Some(AnsiColor::Green.into())).bold())
        .literal(Style::new().fg_color(Some(AnsiColor::Cyan.into())))
        .placeholder(Style::new().fg_color(Some(AnsiColor::Cyan.into())))
}

#[derive(Parser)]
#[command(
    name = "npltz",
    about = "Free and open-source Nepali (Bikram Sambat) calendar for your terminal. Browse BS dates with AD support, fully offline.",
    styles = styles()
)]
pub struct Cli {
    #[arg(
        short = 'v',
        visible_short_alias = 'V',
        long = "version",
        action = ArgAction::SetTrue,
        help = "Print version information"
    )]
    pub version: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,

    #[arg(
        long,
        global = true,
        help = "Set default theme (catppuccin-mocha, dracula, everforest, gruvbox, light, nord, plain-dark, rose-pine, warm-reading, or default to reset)"
    )]
    pub set_theme: Option<String>,

    #[arg(long, global = true, help = "Disable colored output (NO_COLOR)")]
    pub no_color: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    #[command(about = "Show today's Nepali and English date")]
    Show {
        #[arg(long, help = "Convert an AD date to BS and display both (YYYY-MM-DD)")]
        date: Option<String>,

        #[arg(long, help = "Convert a BS date to AD and display both (YYYY-MM-DD)")]
        bs: Option<String>,

        #[arg(long, help = "Output as JSON")]
        json: bool,

        #[arg(
            long,
            value_name = "N",
            help = "Print the next N BS dates with their AD equivalents"
        )]
        upcoming: Option<u32>,

        #[arg(long, help = "Print one compact line (for prompts, widgets and notifications)")]
        oneline: bool,
    },
    #[command(about = "Convert an AD date to Bikram Sambat (YYYY-MM-DD)")]
    Convert { date: String },
    #[command(about = "Convert a Bikram Sambat date to AD (YYYY-MM-DD)")]
    ConvertBs { date: String },
    #[command(about = "Generate shell completions (bash, zsh, fish)")]
    Completions { shell: clap_complete::Shell },
    #[command(about = "Install completions and man page to system paths")]
    Setup {
        #[arg(long, help = "Show what would be installed without making changes")]
        dry_run: bool,

        #[arg(
            long,
            help = "Also install the Termux extras: session-menu shortcut, one-line task and extra keys"
        )]
        termux: bool,

        #[arg(
            long,
            requires = "termux",
            help = "Termux: post today's date as a notification at boot (needs termux-api)"
        )]
        boot: bool,

        #[arg(
            long,
            requires = "termux",
            help = "Termux: schedule a daily notification via termux-job-scheduler (needs termux-api)"
        )]
        daily: bool,
    },
    #[command(about = "Check for updates")]
    CheckUpdate,
    #[command(about = "Update npltz to the latest version")]
    Update,
    #[command(about = "Show the current BS week")]
    Week,
    #[command(about = "Print a BS month as plain ASCII (no TUI)", visible_alias = "cal")]
    Month {
        #[arg(value_name = "YYYY-MM", help = "BS month to print (default: current)")]
        month: Option<String>,

        #[arg(long = "month", value_name = "YYYY-MM", help = "Same as the positional argument")]
        month_flag: Option<String>,

        #[arg(long, help = "Also print the matching AD day under each week")]
        ad: bool,
    },
    #[command(about = "Export BS dates to an iCalendar (.ics) file")]
    Export {
        #[arg(long, value_name = "YYYY-MM", help = "Start month (default: current BS month)")]
        month: Option<String>,

        #[arg(long, value_name = "N", help = "Number of months to export (default: 1)")]
        count: Option<u32>,

        #[arg(short, long, value_name = "FILE", help = "Output file path")]
        output: Option<String>,
    },
    #[command(about = "Uninstall npltz and its files")]
    Uninstall {
        /// preview what would be removed without deleting files
        #[arg(long)]
        dry_run:     bool,
        /// skip the confirmation prompt
        #[arg(long, short = 'y')]
        yes:         bool,
        /// keep the npltz config directory
        #[arg(long)]
        keep_config: bool,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_no_args() {
        let cli = Cli::try_parse_from(["npltz"]).unwrap();
        assert!(cli.command.is_none());
        assert_eq!(cli.set_theme, None);
    }

    #[test]
    fn test_cli_show() {
        let cli = Cli::try_parse_from(["npltz", "show"]).unwrap();
        match cli.command.unwrap() {
            Commands::Show { date, bs, json, upcoming, oneline } => {
                assert!(date.is_none());
                assert!(bs.is_none());
                assert!(!json);
                assert!(upcoming.is_none());
                assert!(!oneline);
            }
            _ => panic!("Expected Show command"),
        }
    }

    #[test]
    fn test_cli_show_json() {
        let cli = Cli::try_parse_from(["npltz", "show", "--json"]).unwrap();
        match cli.command.unwrap() {
            Commands::Show { json, .. } => assert!(json),
            _ => panic!("Expected Show command"),
        }
    }

    #[test]
    fn test_cli_show_date() {
        let cli = Cli::try_parse_from(["npltz", "show", "--date", "2024-04-13"]).unwrap();
        match cli.command.unwrap() {
            Commands::Show { date, bs, .. } => {
                assert_eq!(date.unwrap(), "2024-04-13");
                assert!(bs.is_none());
            }
            _ => panic!("Expected Show command"),
        }
    }

    #[test]
    fn test_cli_show_bs() {
        let cli = Cli::try_parse_from(["npltz", "show", "--bs", "2081-01-01"]).unwrap();
        match cli.command.unwrap() {
            Commands::Show { bs, .. } => assert_eq!(bs.unwrap(), "2081-01-01"),
            _ => panic!("Expected Show command"),
        }
    }

    #[test]
    fn test_cli_convert() {
        let cli = Cli::try_parse_from(["npltz", "convert", "2024-04-13"]).unwrap();
        match cli.command.unwrap() {
            Commands::Convert { date } => assert_eq!(date, "2024-04-13"),
            _ => panic!("Expected Convert command"),
        }
    }

    #[test]
    fn test_cli_convert_bs() {
        let cli = Cli::try_parse_from(["npltz", "convert-bs", "2081-01-01"]).unwrap();
        match cli.command.unwrap() {
            Commands::ConvertBs { date } => assert_eq!(date, "2081-01-01"),
            _ => panic!("Expected ConvertBs command"),
        }
    }

    #[test]
    fn test_cli_set_theme() {
        let cli = Cli::try_parse_from(["npltz", "--set-theme", "dracula"]).unwrap();
        assert_eq!(cli.set_theme.unwrap(), "dracula");
    }

    #[test]
    fn test_cli_show_oneline() {
        let cli = Cli::try_parse_from(["npltz", "show", "--oneline"]).unwrap();
        match cli.command.unwrap() {
            Commands::Show { oneline, .. } => assert!(oneline),
            _ => panic!("Expected Show command"),
        }
    }

    #[test]
    fn test_cli_setup_termux_flags() {
        let cli = Cli::try_parse_from(["npltz", "setup", "--termux", "--boot", "--daily"]).unwrap();
        match cli.command.unwrap() {
            Commands::Setup { dry_run, termux, boot, daily } => {
                assert!(!dry_run);
                assert!(termux);
                assert!(boot);
                assert!(daily);
            }
            _ => panic!("Expected Setup command"),
        }
    }

    #[test]
    fn test_cli_setup_boot_requires_termux() {
        assert!(Cli::try_parse_from(["npltz", "setup", "--boot"]).is_err());
        assert!(Cli::try_parse_from(["npltz", "setup", "--daily"]).is_err());
    }

    #[test]
    fn test_cli_month_defaults() {
        let cli = Cli::try_parse_from(["npltz", "month"]).unwrap();
        match cli.command.unwrap() {
            Commands::Month { month, month_flag, ad } => {
                assert!(month.is_none());
                assert!(month_flag.is_none());
                assert!(!ad);
            }
            _ => panic!("Expected Month command"),
        }
    }

    #[test]
    fn test_cli_month_positional() {
        let cli = Cli::try_parse_from(["npltz", "month", "2081-03"]).unwrap();
        match cli.command.unwrap() {
            Commands::Month { month, month_flag, ad } => {
                assert_eq!(month.unwrap(), "2081-03");
                assert!(month_flag.is_none());
                assert!(!ad);
            }
            _ => panic!("Expected Month command"),
        }
    }

    #[test]
    fn test_cli_month_alias_and_flags() {
        let cli = Cli::try_parse_from(["npltz", "cal", "--month", "2081-03", "--ad"]).unwrap();
        match cli.command.unwrap() {
            Commands::Month { month, month_flag, ad } => {
                assert!(month.is_none());
                assert_eq!(month_flag.unwrap(), "2081-03");
                assert!(ad);
            }
            _ => panic!("Expected Month command"),
        }
    }

    #[test]
    fn test_cli_no_color_flag() {
        let cli = Cli::try_parse_from(["npltz", "--no-color", "show"]).unwrap();
        assert!(cli.no_color);
    }

    #[test]
    fn test_cli_invalid_command_fails() {
        let result = Cli::try_parse_from(["npltz", "unknown"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_cli_set_theme_invalid_still_parses() {
        let cli = Cli::try_parse_from(["npltz", "--set-theme", "invalid"]).unwrap();
        assert_eq!(cli.set_theme.unwrap(), "invalid");
    }
}
