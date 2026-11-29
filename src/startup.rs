//! Startup reporting for interactive terminals. Startup preferences and shell
//! nesting checks apply to automatic hooks.

use std::io::{self, IsTerminal, Write};
use tr300::{install, preferences::StartupMode, report, CollectMode, Config, Result, SystemInfo};

pub(super) fn is_interactive() -> bool {
    io::stdin().is_terminal() && io::stdout().is_terminal()
}

pub(super) fn configured_mode() -> CollectMode {
    StartupMode::load()
        .unwrap_or(StartupMode::Fast)
        .fixed_mode()
        .unwrap_or_else(|| {
            #[cfg(target_os = "linux")]
            let linux_pty = Some(
                std::fs::read_link("/proc/self/fd/0")
                    .is_ok_and(|path| path.starts_with("/dev/pts")),
            );
            #[cfg(not(target_os = "linux"))]
            let linux_pty = None;
            automatic_mode(|name| std::env::var(name).ok(), linux_pty)
        })
}

fn automatic_mode(env: impl Fn(&str) -> Option<String>, linux_pty: Option<bool>) -> CollectMode {
    let present = |name: &str| env(name).is_some_and(|value| !value.trim().is_empty());
    // An SSH session can inherit desktop signals or have a forwarded X display.
    if ["SSH_CONNECTION", "SSH_CLIENT", "SSH_TTY"]
        .into_iter()
        .any(present)
        || linux_pty == Some(false)
        || env("TERM").is_some_and(|value| matches!(value.as_str(), "linux" | "dumb"))
    {
        return CollectMode::Fast;
    }

    let graphical_terminal = present("WT_SESSION")
        || ["TERM_PROGRAM", "LC_TERMINAL", "__CFBundleIdentifier"]
            .into_iter()
            .any(|name| {
                env(name).is_some_and(|value| {
                    matches!(
                        value.as_str(),
                        "Apple_Terminal"
                            | "com.apple.Terminal"
                            | "iTerm.app"
                            | "iTerm2"
                            | "com.googlecode.iterm2"
                            | "vscode"
                            | "com.microsoft.VSCode"
                            | "WarpTerminal"
                            | "dev.warp.Warp-Stable"
                            | "WezTerm"
                            | "com.github.wez.wezterm"
                            | "ghostty"
                            | "com.mitchellh.ghostty"
                    )
                })
            })
        || (linux_pty == Some(true)
            && (present("WAYLAND_DISPLAY")
                || env("DISPLAY").is_some_and(|value| local_display(&value))));
    if graphical_terminal {
        CollectMode::Full
    } else {
        CollectMode::Fast
    }
}

fn local_display(value: &str) -> bool {
    [":", "unix:", "unix/:"]
        .into_iter()
        .find_map(|prefix| value.strip_prefix(prefix))
        .and_then(|value| value.split('.').next())
        .is_some_and(|number| number.parse::<u16>().is_ok())
}

pub(super) fn run(
    config: &Config,
    hook: bool,
    select_mode: impl FnOnce() -> CollectMode,
) -> Result<bool> {
    if hook && install::startup_disabled().unwrap_or(true) {
        return Ok(false);
    }
    #[cfg(windows)]
    if hook && (windows::already_displayed() || !windows::interactive_parent()) {
        return Ok(false);
    }
    #[cfg(not(windows))]
    let _ = hook;
    let mode = select_mode();
    let info = SystemInfo::collect_with_mode(mode)?;
    #[cfg(windows)]
    let info = {
        let mut info = info;
        if mode == CollectMode::Fast {
            tr300::collectors::platform::windows::supplement_startup(&mut info);
        }
        info
    };
    let output = if mode == CollectMode::Fast {
        report::generate_startup(&info, config, viewport())
    } else {
        report::generate(&info, config)
    };
    if output.is_empty() {
        return Ok(false);
    }
    let mut stdout = io::stdout().lock();
    stdout.write_all(output.as_bytes())?;
    stdout.flush()?;
    #[cfg(windows)]
    if hook {
        windows::mark_displayed();
    }
    Ok(true)
}

fn viewport() -> Option<(u16, u16)> {
    // size() uses the visible console rectangle on Windows. On Unix its
    // error path spawns tput, so use the direct terminal ioctl wrapper there.
    #[cfg(windows)]
    let size = crossterm::terminal::size().ok()?;
    #[cfg(unix)]
    let size = {
        let window = crossterm::terminal::window_size().ok()?;
        (window.columns, window.rows)
    };
    (size.0 > 0 && size.1 > 0).then_some(size)
}

#[cfg(windows)]
mod windows {
    use std::ffi::OsString;
    use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
    use winapi::um::wincon::{AddConsoleAliasW, GetConsoleAliasW};

    // Console aliases are attached to the console (including ConPTY). A
    // private executable namespace keeps this marker out of CMD's aliases.
    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(Some(0)).collect()
    }

    pub(super) fn already_displayed() -> bool {
        let mut result = [0u16; 8];
        // SAFETY: all Win32 strings are NUL terminated and the supplied
        // capacity is in bytes. The API writes only into the result buffer.
        unsafe {
            GetConsoleAliasW(
                wide("shown").as_mut_ptr(),
                result.as_mut_ptr(),
                std::mem::size_of_val(&result) as u32,
                wide("QubeTX.TR300.Startup").as_mut_ptr(),
            ) != 0
        }
    }

    pub(super) fn mark_displayed() {
        // SAFETY: AddConsoleAliasW reads these three NUL-terminated strings
        // for the duration of the call.
        unsafe {
            AddConsoleAliasW(
                wide("shown").as_mut_ptr(),
                wide("1").as_mut_ptr(),
                wide("QubeTX.TR300.Startup").as_mut_ptr(),
            );
        }
    }

    pub(super) fn interactive_parent() -> bool {
        let own_pid = Pid::from_u32(std::process::id());
        let mut processes = System::new();
        processes.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[own_pid]),
            false,
            ProcessRefreshKind::new(),
        );
        let Some(parent) = processes.process(own_pid).and_then(|p| p.parent()) else {
            return false;
        };
        processes.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[parent]),
            false,
            ProcessRefreshKind::new().with_cmd(UpdateKind::Always),
        );
        processes
            .process(parent)
            .is_some_and(|p| interactive_arguments(&p.name().to_string_lossy(), p.cmd()))
    }

    fn interactive_arguments(name: &str, args: &[OsString]) -> bool {
        if args.is_empty() {
            return false;
        }
        let mut options = args
            .iter()
            .skip(1)
            .map(|s| s.to_string_lossy().to_ascii_lowercase());
        if name.eq_ignore_ascii_case("cmd.exe") {
            for arg in options {
                // CMD also accepts joined switches such as /d/ccommand.
                for option in arg.strip_prefix('/').unwrap_or("").split('/') {
                    if option.starts_with('c') {
                        return false;
                    }
                    if option.starts_with('k') {
                        return true;
                    }
                }
            }
            return true;
        }
        if !(name.eq_ignore_ascii_case("pwsh.exe") || name.eq_ignore_ascii_case("powershell.exe")) {
            return false;
        }
        let mut no_exit = false;
        while let Some(arg) = options.next() {
            let opt = arg.trim_start_matches(['-', '/']);
            if opt == arg {
                return no_exit;
            }
            match opt {
                "noexit" | "noe" => no_exit = true,
                "noprofile" | "nop" | "nologo" | "nol" | "mta" | "sta" | "login" | "l"
                | "interactive" | "i" => {}
                "workingdirectory" | "wd" | "executionpolicy" | "ep" | "ex" | "windowstyle"
                | "w" => {
                    options.next();
                }
                _ if opt.len() >= 4 && "noninteractive".starts_with(opt) => return false,
                "sshs" | "sshservermode" | "servermode" => return false,
                _ if "command".starts_with(opt)
                    || "file".starts_with(opt)
                    || "encodedcommand".starts_with(opt)
                    || "commandwithargs".starts_with(opt) =>
                {
                    return no_exit
                }
                _ => return false,
            }
        }
        true
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn distinguishes_shells_from_commands_even_with_a_console() {
            for (name, args, allowed) in [
                ("cmd.exe", vec!["/q"], true),
                ("cmd.exe", vec!["/d/cecho"], false),
                ("cmd.exe", vec!["/k", "title", "/c"], true),
                (
                    "pwsh.exe",
                    vec!["-WorkingDirectory", "C:/", "-NoLogo"],
                    true,
                ),
                ("pwsh.exe", vec!["-Command", "echo", "-NoExit"], false),
                ("powershell.exe", vec!["-File", "task.ps1"], false),
                ("pwsh.exe", vec!["-NoExit", "-Command", "setup"], true),
                ("pwsh.exe", vec!["-NoExit", "-NonInteractive"], false),
                ("pwsh.exe", vec!["-NoExit", "-NonIn"], false),
            ] {
                let args = std::iter::once(name)
                    .chain(args)
                    .map(OsString::from)
                    .collect::<Vec<_>>();
                assert_eq!(interactive_arguments(name, &args), allowed);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detect(vars: &[(&str, &str)], linux_pty: Option<bool>) -> CollectMode {
        automatic_mode(
            |key| {
                vars.iter()
                    .find(|(name, _)| *name == key)
                    .map(|(_, value)| value.to_string())
            },
            linux_pty,
        )
    }

    #[test]
    fn auto_needs_local_graphical_terminal_evidence() {
        assert_eq!(
            detect(&[("TERM", "xterm-256color")], None),
            CollectMode::Fast
        );
        assert_eq!(
            detect(&[("WT_SESSION", "session")], None),
            CollectMode::Full
        );
        assert_eq!(
            detect(&[("TERM_PROGRAM", "Apple_Terminal")], None),
            CollectMode::Full
        );
        for signal in [("DISPLAY", ":0"), ("WAYLAND_DISPLAY", "wayland-0")] {
            assert_eq!(detect(&[signal], Some(true)), CollectMode::Full);
            assert_eq!(detect(&[signal], Some(false)), CollectMode::Fast);
        }
        assert_eq!(
            detect(&[("DISPLAY", "localhost:10.0")], Some(true)),
            CollectMode::Fast
        );
        assert_eq!(
            detect(
                &[("TERM", "linux"), ("WT_SESSION", "inherited")],
                Some(true)
            ),
            CollectMode::Fast
        );
    }

    #[test]
    fn ssh_overrides_forwarded_or_inherited_graphical_signals() {
        for variable in ["SSH_CONNECTION", "SSH_CLIENT", "SSH_TTY"] {
            let vars = [
                (variable, "ssh"),
                ("DISPLAY", "localhost:10.0"),
                ("WT_SESSION", "inherited"),
                ("TERM_PROGRAM", "Apple_Terminal"),
            ];
            assert_eq!(detect(&vars, Some(true)), CollectMode::Fast);
            assert_eq!(detect(&vars, None), CollectMode::Fast);
        }
    }
}
