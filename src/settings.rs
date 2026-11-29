//! Interactive account settings for the CLI.

use std::io::{self, Write};
use tr300::{install, preferences::ReportPreference, AppError, CollectMode, Config, Result};

pub(super) fn run(config: &Config) -> Result<()> {
    if !super::startup::is_interactive() {
        return Err(AppError::display(
            "Open TR-300 configuration in an interactive terminal",
        ));
    }

    loop {
        let default = ReportPreference::Default.mode()?;
        let startup = ReportPreference::Startup.mode()?;
        let auto_run = if install::startup_disabled()? {
            "Disabled"
        } else {
            "Allowed where configured"
        };

        println!("\nTR-300 Configuration\n");
        println!("  1. Switch default report mode ({})", mode_name(default));
        println!("  2. Manage auto-run ({auto_run})");
        println!("  3. Switch auto-run report mode ({})", mode_name(startup));
        println!("  4. Show a full report");
        println!("  5. Uninstall options");
        println!("  0. Exit\n");

        let result = match choice("Choose [0-5]: ")?.trim() {
            "1" => ReportPreference::Default.set_mode(other_mode(default)),
            "2" => manage_auto_run(),
            "3" => ReportPreference::Startup.set_mode(other_mode(startup)),
            "4" => return super::run_report(config, CollectMode::Full, false),
            "5" => return super::run_uninstall(),
            "0" | "" => return Ok(()),
            _ => {
                println!("Enter a number from 0 to 5.");
                continue;
            }
        };
        if let Err(error) = result {
            eprintln!("{error}");
        }
    }
}

fn manage_auto_run() -> Result<()> {
    println!("\nAuto-run\n");
    println!("  1. Enable or repair for this account");
    println!("  2. Disable for this account");
    println!("  0. Back\n");
    loop {
        match choice("Choose [0-2]: ")?.trim() {
            "1" => return super::run_install(),
            "2" => return super::disable_startup(),
            "0" | "" => return Ok(()),
            _ => println!("Enter a number from 0 to 2."),
        }
    }
}

fn choice(prompt: &str) -> Result<String> {
    print!("{prompt}");
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input)
}

fn mode_name(mode: CollectMode) -> &'static str {
    if mode == CollectMode::Fast {
        "Fast"
    } else {
        "Full"
    }
}

fn other_mode(mode: CollectMode) -> CollectMode {
    if mode == CollectMode::Fast {
        CollectMode::Full
    } else {
        CollectMode::Fast
    }
}
