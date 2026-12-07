// CLI argument definitions for TR-300
//
// Extracted to a separate module so both `main.rs` and `build.rs`
// can access the `Cli` struct (via `include!` in build.rs).

use clap::{Parser, ValueEnum};

const HELP_GUIDE: &str = "Examples:
  tr300                 Show the default report (initially Full)
  tr300 fast            Fit a quick report to this terminal
  tr300 gpu             Show activity, memory, and sensors per graphics adapter
  tr300 gpu --json      Print the GPU snapshot as JSON
  tr300 -f --json       Print fast collection as JSON
  tr300 --report        Save a full Markdown report in Downloads
  tr300 --config        Set the default and manage auto-run
  tr300 --startup       Preview the configured startup report
  tr300 update          Update through the current installation channel
  tr300 uninstall       Open the uninstall menu
  man tr300             Read the Unix manual page

Upgrading from 4.x:
  -f now selects Fast. The --full option was removed. With Fast configured
  as the default, choose Show a full report in the configuration menu.";

/// Positional action commands.
///
/// These mirror the action flags so users can run `tr300 update` or
/// `tr300 config` without a double-dash flag.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Action {
    Update,
    Install,
    /// Open terminal settings (Left/Right arrow keys cycle report modes, Enter selects, Esc goes back).
    Config,
    /// Run a fast report that fits the current interactive terminal.
    Fast,
    /// Show a snapshot of the graphics adapters and their available sensors.
    Gpu,
    /// Show the full command reference and examples.
    Help,
    /// Open the uninstall menu for profile-only or Complete removal.
    Uninstall,
    /// Cross-method install cleanup. HIDDEN — invoked by the Windows installers
    /// (and the silent self-update path) to consolidate to a single install:
    /// remove a shadowing older `cargo install` copy and/or the other Windows
    /// edition. Safe anywhere: never deletes the running install, cargo/rustup,
    /// the `.cargo\bin` PATH entry, or anything outside the `tr300` allowlist.
    /// Advisory calls exit 0 on partial cleanup; current installers add hidden
    /// `--strict` and require complete convergence. Parses as `migrate-cleanup`.
    #[value(hide = true)]
    MigrateCleanup,
    /// Delete the renamed live-image backup after a Windows update. HIDDEN —
    /// spawned only by the newly installed binary after the updater verifies
    /// the replacement at the original path.
    #[value(hide = true)]
    UpdateCleanup,
    /// Perform an elevated, same-channel Global Windows update after the
    /// non-elevated parent has resolved and pinned the release. HIDDEN — the
    /// parent invokes this through ShellExecuteExW with the `runas` verb.
    #[value(hide = true)]
    UpdateWorker,
    /// Refresh the installing user's startup integration after a managed install.
    #[value(hide = true)]
    ConfigureStartupUser,
    /// Global Windows installer actions run within the original account.
    #[value(hide = true)]
    ConfigureStartupAccount,
    #[value(hide = true)]
    RemoveStartupAccount,
    #[value(hide = true)]
    ConfigureStartupMachine,
    #[value(hide = true)]
    CheckStartupMachine,
    #[value(hide = true)]
    RemoveStartupMachine,
}

/// TR-300: Cross-platform system information report
#[non_exhaustive]
#[derive(Debug, Parser)]
#[command(name = "tr300", bin_name = "tr300")]
#[command(
    author,
    version,
    about = "TR-300 Machine Report - Cross-platform system information"
)]
#[command(
    long_about = "TR-300 displays comprehensive system information including OS, network, CPU, \n\
    memory, disk usage, and session details in a formatted table.\n\n\
    The companion 'report' command is a full alias for 'tr300', including all reporting, \
    installation, update, and uninstall options.",
    // Older updaters expect --full to appear in long help.
    after_long_help = HELP_GUIDE
)]
pub struct Cli {
    /// Optional command: fast, gpu, config, update, install, uninstall, or help
    #[arg(value_enum, conflicts_with_all = ["update", "install", "uninstall"])]
    pub action: Option<Action>,

    /// Use ASCII characters instead of Unicode box-drawing
    #[arg(long)]
    pub ascii: bool,

    /// Output in JSON format instead of table
    #[arg(long)]
    pub json: bool,

    /// Configure shell-profile auto-run
    #[arg(long, conflicts_with_all = ["update", "uninstall", "action"])]
    pub install: bool,

    /// Open uninstall menu (profile-only or Complete removal)
    #[arg(long, conflicts_with_all = ["update", "install", "action"])]
    pub uninstall: bool,

    /// Open terminal settings (Left/Right arrow keys cycle report modes, Enter selects, Esc goes back)
    #[arg(long, conflicts_with_all = ["action", "install", "update", "uninstall", "fast", "json", "save_report", "startup", "startup_hook"])]
    pub config: bool,

    /// Check for updates and install the latest version
    #[arg(long, conflicts_with_all = ["install", "uninstall", "action"])]
    pub update: bool,

    /// Custom title for the report header
    #[arg(short = 't', long)]
    pub title: Option<String>,

    /// Disable colored output
    #[arg(long)]
    pub no_color: bool,

    /// Run a fast report that fits the current interactive terminal
    #[arg(short, long)]
    pub fast: bool,

    /// Preview the configured startup report in this interactive terminal
    #[arg(long, conflicts_with_all = ["fast", "json", "save_report", "install", "update", "uninstall", "action"])]
    pub startup: bool,

    // Installer hook variant distinguishes a displayed report from a skipped one.
    #[arg(long, hide = true, conflicts_with_all = ["startup", "fast", "json", "save_report", "install", "update", "uninstall", "action"])]
    pub startup_hook: bool,

    /// Suppress the "Run with sudo / Administrator for more details" footer hint
    #[arg(long)]
    pub no_elevation_hint: bool,

    /// Save this full table report as Markdown in Downloads
    #[arg(
        short = 'r',
        long = "report",
        visible_short_alias = 's',
        visible_alias = "save",
        conflicts_with_all = [
            "fast",
            "json",
            "no_save",
            "update",
            "install",
            "uninstall",
            "action"
        ]
    )]
    pub save_report: bool,

    /// Deprecated compatibility no-op; reports are no longer saved by default
    #[arg(long, hide = true)]
    pub no_save: bool,

    // ── Cross-method consolidation options (used only with the hidden
    //    `migrate-cleanup` action; all hidden from help). `--json` reuses the
    //    existing output flag above. Mirrors ND-300's `migrate-cleanup` flags. ──
    /// Remove a shadowing older `cargo install` copy in `.cargo\bin`.
    #[arg(long = "cargo-copy", hide = true)]
    pub cargo_copy: bool,

    /// Remove the OTHER Windows edition (Global perMachine <-> Corporate perUser).
    #[arg(long = "other-edition", hide = true)]
    pub other_edition: bool,

    /// Suppress human output (installer invokes this non-interactively).
    #[arg(long = "quiet", hide = true)]
    pub quiet: bool,

    /// Detect and report what WOULD be removed without deleting anything.
    #[arg(long = "dry-run", hide = true)]
    pub dry_run: bool,

    /// Require every requested cleanup target to converge; installer-internal.
    #[arg(long = "strict", hide = true)]
    pub strict_cleanup: bool,

    /// The invoking user's profile dir, so a perMachine installer can resolve
    /// that user's `.cargo` / `%LocalAppData%` when running as a different user.
    #[arg(long = "user-profile", value_name = "PATH", hide = true)]
    pub user_profile: Option<String>,

    /// The invoking user's CARGO_HOME (takes precedence over `--user-profile`
    /// for locating the cargo-bin directory).
    #[arg(long = "cargo-home", value_name = "PATH", hide = true)]
    pub cargo_home: Option<String>,

    /// Verify native destination companion ownership before installer mutation.
    #[arg(long = "native-destination", value_name = "TR300_PATH", hide = true,
        requires_all = ["strict_cleanup", "dry_run"])]
    pub native_destination: Option<std::path::PathBuf>,

    /// Exact sibling backup created by the Windows live-image handoff.
    #[arg(long = "update-backup", value_name = "PATH", hide = true)]
    pub update_backup: Option<std::path::PathBuf>,

    /// Exact Global Windows strategy selected by the non-elevated parent.
    #[arg(long = "update-strategy", value_name = "STRATEGY", hide = true)]
    pub update_strategy: Option<String>,

    /// Exact immutable release version selected by the non-elevated parent.
    #[arg(long = "update-version", value_name = "VERSION", hide = true)]
    pub update_version: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn parses_positional_update_action() {
        let cli = Cli::try_parse_from(["tr300", "update"]).expect("update action should parse");
        assert_eq!(cli.action, Some(Action::Update));
    }

    #[test]
    fn parses_legacy_update_flag() {
        let cli = Cli::try_parse_from(["tr300", "--update"]).expect("--update should parse");
        assert!(cli.update);
        assert_eq!(cli.action, None);
    }

    #[test]
    fn parses_json_before_positional_update_action() {
        let cli =
            Cli::try_parse_from(["tr300", "--json", "update"]).expect("--json update should parse");
        assert!(cli.json);
        assert_eq!(cli.action, Some(Action::Update));
    }

    #[test]
    fn parses_json_after_positional_update_action() {
        let cli =
            Cli::try_parse_from(["tr300", "update", "--json"]).expect("update --json should parse");
        assert!(cli.json);
        assert_eq!(cli.action, Some(Action::Update));
    }

    #[test]
    fn parses_install_and_uninstall_actions() {
        let install =
            Cli::try_parse_from(["tr300", "install"]).expect("install action should parse");
        let uninstall =
            Cli::try_parse_from(["tr300", "uninstall"]).expect("uninstall action should parse");
        assert_eq!(install.action, Some(Action::Install));
        assert_eq!(uninstall.action, Some(Action::Uninstall));
    }

    #[test]
    fn parses_hidden_windows_update_cleanup_action() {
        let cli = Cli::try_parse_from([
            "tr300",
            "update-cleanup",
            "--update-backup",
            r"C:\Users\example\.cargo\bin\.tr300-update-backup-123-456.exe",
        ])
        .expect("internal update cleanup action should parse");
        assert_eq!(cli.action, Some(Action::UpdateCleanup));
        assert_eq!(
            cli.update_backup.as_deref(),
            Some(std::path::Path::new(
                r"C:\Users\example\.cargo\bin\.tr300-update-backup-123-456.exe"
            ))
        );
    }

    #[test]
    fn parses_hidden_windows_update_worker_action() {
        let cli = Cli::try_parse_from([
            "tr300",
            "update-worker",
            "--update-strategy",
            "msi_global",
            "--update-version",
            "4.1.3",
            "--update-backup",
            r"C:\Program Files\tr300\bin\.tr300-update-backup-123-456.exe",
        ])
        .expect("internal update worker action should parse");
        assert_eq!(cli.action, Some(Action::UpdateWorker));
        assert_eq!(cli.update_strategy.as_deref(), Some("msi_global"));
        assert_eq!(cli.update_version.as_deref(), Some("4.1.3"));
    }

    #[test]
    fn rejects_positional_and_flag_action_conflict() {
        let err = Cli::try_parse_from(["tr300", "update", "--install"]).unwrap_err();
        assert_eq!(err.kind(), clap::error::ErrorKind::ArgumentConflict);
    }

    #[test]
    fn parses_all_manual_save_aliases() {
        for flag in ["-r", "--report", "-s", "--save"] {
            let cli = Cli::try_parse_from(["tr300", flag])
                .unwrap_or_else(|error| panic!("{flag} should request a saved report: {error}"));
            assert!(cli.save_report, "{flag} did not set save_report");
        }
    }

    #[test]
    fn rejects_manual_save_for_non_full_table_modes() {
        for incompatible in ["--fast", "--json"] {
            let error = Cli::try_parse_from(["tr300", "--save", incompatible])
                .expect_err("manual Markdown save should require a full table report");
            assert_eq!(error.kind(), clap::error::ErrorKind::ArgumentConflict);
        }
    }

    #[test]
    fn retains_no_save_as_a_hidden_compatibility_no_op() {
        let cli = Cli::try_parse_from(["tr300", "--no-save"])
            .expect("older scripts using --no-save should keep working");
        assert!(cli.no_save);
        assert!(!cli.save_report);
    }
}
