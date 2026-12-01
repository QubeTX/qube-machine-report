//! Account settings shared by the full-screen and plain-terminal interfaces.

mod screen;

use std::io::{self, Write};
use tr300::{
    install,
    preferences::{ReportPreference, StartupMode},
    AppError, CollectMode, Config, Result,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Settings,
    Manual,
    Enrollment,
    Startup,
    Uninstall,
}

impl Page {
    fn title(self) -> &'static str {
        match self {
            Self::Settings => "Terminal settings",
            Self::Manual => "Default report",
            Self::Enrollment => "Manage auto-run",
            Self::Startup => "Auto-run report mode",
            Self::Uninstall => "Uninstall options",
        }
    }
}

#[derive(Clone, Copy)]
enum Action {
    Open(Page),
    Manual(CollectMode),
    Startup(StartupMode),
    Enable,
    Disable,
    ShowReport,
    CompleteUninstall,
    Back,
    Quit,
}

struct Item {
    label: &'static str,
    value: &'static str,
    hint: &'static str,
    action: Action,
}

impl Item {
    fn new(label: &'static str, value: &'static str, hint: &'static str, action: Action) -> Self {
        Self {
            label,
            value,
            hint,
            action,
        }
    }
}

struct Menu {
    page: Page,
    selected: usize,
    home_row: usize,
    manual: CollectMode,
    startup: StartupMode,
    disabled: bool,
    notice: String,
}

impl Menu {
    fn manual_label(&self) -> &'static str {
        if self.manual == CollectMode::Full {
            "Full"
        } else {
            "Fast"
        }
    }

    fn load() -> Result<Self> {
        Ok(Self {
            page: Page::Settings,
            selected: 0,
            home_row: 0,
            manual: ReportPreference::Default.mode()?,
            startup: StartupMode::load()?,
            disabled: install::startup_disabled()?,
            notice: String::new(),
        })
    }

    fn items(&self, page: Page) -> Vec<Item> {
        use Action::*;
        let entry = Item::new;
        let current = |active| if active { "Current" } else { "" };
        match page {
            Page::Settings => vec![
                entry(
                    "Default report",
                    self.manual_label(),
                    "What you see when you run tr300 or report.",
                    Open(Page::Manual),
                ),
                entry(
                    "Manage auto-run",
                    if self.disabled { "Disabled" } else { "Allowed" },
                    "Set up or turn off reports when a terminal opens.",
                    Open(Page::Enrollment),
                ),
                entry(
                    "Auto-run report mode",
                    self.startup.label(),
                    "Choose what an interactive terminal or SSH login shows.",
                    Open(Page::Startup),
                ),
                entry(
                    "Show a full report",
                    "",
                    "Close settings and print every report row.",
                    ShowReport,
                ),
                entry(
                    "Uninstall options",
                    "",
                    "Remove startup integration or review complete removal.",
                    Open(Page::Uninstall),
                ),
            ],
            Page::Manual => vec![
                entry(
                    "Full",
                    current(self.manual == CollectMode::Full),
                    "Print the complete report.",
                    Manual(CollectMode::Full),
                ),
                entry(
                    "Fast",
                    current(self.manual == CollectMode::Fast),
                    "Fit a quick report to the terminal.",
                    Manual(CollectMode::Fast),
                ),
            ],
            Page::Enrollment => vec![
                entry(
                    "Enable or repair",
                    "",
                    "Set up startup reports for this account.",
                    Enable,
                ),
                entry(
                    "Disable auto-run",
                    "",
                    "Keep both commands and stop automatic startup reports.",
                    Disable,
                ),
            ],
            Page::Startup => vec![
                entry(
                    "Fast",
                    current(matches!(self.startup, StartupMode::Fast)),
                    "Fit a quick report to the screen.",
                    Startup(StartupMode::Fast),
                ),
                entry(
                    "Full",
                    current(matches!(self.startup, StartupMode::Full)),
                    "Print every row, even in a short window.",
                    Startup(StartupMode::Full),
                ),
                entry(
                    "Auto",
                    current(matches!(self.startup, StartupMode::Auto)),
                    "Full in recognized local graphical terminals. Fast over SSH or elsewhere.",
                    Startup(StartupMode::Auto),
                ),
            ],
            Page::Uninstall => vec![
                entry("Keep installed", "", "Return to settings.", Back),
                entry(
                    "Remove auto-run only",
                    "",
                    "Keep both commands and remove startup integration.",
                    Disable,
                ),
                entry(
                    "Complete uninstall",
                    "",
                    "Review what will be removed and confirm at a separate prompt.",
                    CompleteUninstall,
                ),
            ],
        }
    }

    fn home(&mut self) {
        self.page = Page::Settings;
        self.selected = self.home_row;
    }

    fn cycle(&mut self, action: Action, forward: bool, count: usize) -> Option<Action> {
        let adjacent = |index: usize, len: usize| {
            if forward {
                (index + 1) % len
            } else {
                (index + len - 1) % len
            }
        };
        if self.page != Page::Settings {
            self.selected = adjacent(self.selected, count);
            self.notice.clear();
            return None;
        }
        match action {
            Action::Open(page @ (Page::Manual | Page::Startup)) => {
                let choices = self.items(page);
                let current = choices.iter().position(|item| item.value == "Current")?;
                self.home_row = self.selected;
                Some(choices[adjacent(current, choices.len())].action)
            }
            Action::Open(Page::Enrollment) => {
                // Editing shell integration requires an explicit selection.
                self.home_row = self.selected;
                self.page = Page::Enrollment;
                self.selected = usize::from(!self.disabled);
                self.notice.clear();
                None
            }
            _ => None,
        }
    }

    // File changes go through the same per-account operations as the CLI.
    // Hand actions that print to the shell back to the caller after screen restoration.
    fn choose(&mut self, action: Action) -> Result<Option<Action>> {
        match action {
            Action::Open(page) => {
                self.home_row = self.selected;
                self.page = page;
                self.selected = self
                    .items(page)
                    .iter()
                    .position(|i| i.value == "Current")
                    .unwrap_or(0);
                self.notice.clear();
            }
            Action::Back if self.page != Page::Settings => {
                self.home();
                self.notice.clear();
            }
            Action::Manual(mode) => {
                ReportPreference::Default.set_mode(mode)?;
                self.manual = mode;
                self.home();
                self.notice = format!("Default report set to {}.", self.manual_label());
            }
            Action::Startup(mode) => {
                mode.save()?;
                self.startup = mode;
                self.home();
                self.notice = format!("Startup report set to {}.", mode.label());
            }
            other => return Ok(Some(other)),
        }
        Ok(None)
    }

    fn plain(&mut self) -> Result<Action> {
        loop {
            let items = self.items(self.page);
            println!("\nTR-300 / {}", self.page.title());
            for (i, item) in items.iter().enumerate() {
                println!("  {}. {} {}", i + 1, item.label, item.value);
            }
            println!(
                "  0. {}",
                if self.page == Page::Settings {
                    "Exit"
                } else {
                    "Back"
                }
            );
            if !self.notice.is_empty() {
                println!("{}", self.notice);
            }
            print!("Choose a number: ");
            io::stdout().flush()?;
            let mut line = String::new();
            if io::stdin().read_line(&mut line)? == 0 {
                return Ok(Action::Quit);
            }
            let choice = match line.trim() {
                "" | "0" => Action::Back,
                s => match s.parse::<usize>().ok().and_then(|n| n.checked_sub(1)) {
                    Some(i) if i < items.len() => {
                        self.selected = i;
                        items[i].action
                    }
                    _ => {
                        self.notice = "Choose one of the listed numbers.".into();
                        continue;
                    }
                },
            };
            match self.choose(choice) {
                Ok(Some(action)) => return Ok(action),
                Ok(None) => {}
                Err(err) => self.notice = err.to_string(),
            }
        }
    }
}

pub(super) fn run(config: &Config) -> Result<()> {
    if !super::startup::is_interactive() {
        return Err(AppError::display(
            "Open TR-300 configuration in an interactive terminal",
        ));
    }
    let mut menu = Menu::load()?;
    loop {
        let action = if std::env::var_os("TERM").is_some_and(|term| term == "dumb") {
            menu.plain()?
        } else {
            screen::run(
                &mut menu,
                config.use_colors && std::env::var_os("NO_COLOR").is_none(),
            )?
        };
        let (result, message) = match action {
            Action::Enable => (
                super::run_install(),
                "Startup reports enabled for this account.",
            ),
            Action::Disable => (
                super::disable_startup(),
                "Startup reports disabled for this account.",
            ),
            Action::ShowReport => return super::run_report(config, CollectMode::Full, false),
            Action::CompleteUninstall => {
                return super::run_uninstall_option(install::UninstallOption::Complete)
            }
            _ => return Ok(()),
        };
        // Disabling can persist the opt-out before profile cleanup reports an error.
        menu.disabled = install::startup_disabled()?;
        menu.home();
        menu.notice = result.map_or_else(|err| err.to_string(), |()| message.to_owned());
    }
}
