#!/usr/bin/env python3
"""Exercise the installed shell hooks through actual Unix terminal devices."""
import argparse
import errno
import fcntl
import os
from pathlib import Path
import pty
import select
import shutil
import signal
import statistics
import struct
import subprocess
import tempfile
import termios
import time
import unicodedata


def terminal(argv, env, size=(80, 25), exchanges=(), expected_exit=0):
    """Send input only after an interactive shell has reached its profile marker."""
    pid, master = pty.fork()
    if pid == 0:
        try:
            cols, rows = size
            fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, 0, 0))
            attrs = termios.tcgetattr(0)
            attrs[3] &= ~termios.ECHO
            termios.tcsetattr(0, termios.TCSANOW, attrs)
            os.execvpe(str(argv[0]), list(map(str, argv)), env)
        finally:
            os._exit(127)
    data = bytearray()
    offset = 0
    pending = list(exchanges)
    deadline = time.monotonic() + 45
    try:
        while True:
            timeout = deadline - time.monotonic()
            if timeout <= 0 or not select.select([master], [], [], timeout)[0]:
                raise AssertionError(f"Timed out running {argv}: {data[-2000:]!r}")
            try:
                chunk = os.read(master, 65536)
            except OSError as exc:
                if exc.errno != errno.EIO:
                    raise
                break
            if not chunk:
                break
            data.extend(chunk)
            while pending:
                expected, reply = pending[0]
                pos = data.find(expected, offset)
                if pos < 0:
                    break
                pending.pop(0)
                offset = pos + len(expected)
                if reply:
                    os.write(master, reply)
        _, status = os.waitpid(pid, 0)
        pid = None
        assert os.waitstatus_to_exitcode(status) == expected_exit and not pending, (argv, status, pending, data)
        return data.decode().replace("\r", "")
    finally:
        os.close(master)
        if pid:
            os.kill(pid, signal.SIGKILL)
            os.waitpid(pid, 0)


READY = b"TR300_READY"
EXIT = [(READY, b"exit\n")]
# Ratatui may position the cursor between words instead of emitting spaces.
SETTINGS = b"Terminal"
DOWN = b"\x1b[B"
UP = b"\x1b[A"
RIGHT = b"\x1b[C"
LEFT = b"\x1b[D"
ENTER = b"\r"


def configure(binary, env, keys, *, flag="config", after=()):
    output = terminal([binary, flag], env, exchanges=[(SETTINGS, keys), *after])
    assert "\x1b[?1049h" in output and "\x1b[?1049l" in output, output
    return output


def install_fixture(home, binary, env):
    # Create the login file before install so Bash and the installer select it.
    (home / ".bash_profile").touch()
    subprocess.run([binary, "install"], check=True, env=env, capture_output=True)
    for profile in [".bashrc", ".bash_profile", ".zshrc"]:
        with (home / profile).open("a") as stream:
            stream.write("\ncase $- in *i*) printf 'TR300_READY\\n';; esac\n")
    with (home / ".config/fish/config.fish").open("a") as stream:
        stream.write("\nif status is-interactive; echo TR300_READY; end\n")


def local(binary):
    with tempfile.TemporaryDirectory() as folder:
        home = Path(folder)
        env = {"PATH": os.environ["PATH"], "HOME": folder, "XDG_CONFIG_HOME": str(home / ".config"),
               "TERM": "xterm", "LC_ALL": "C", "PS1": "$ ", "SHELL": "/bin/bash"}
        install_fixture(home, binary, env)
        for shell in [["bash", "-i"], ["bash", "--login", "-i"]]:
            out = terminal(shell, env, exchanges=[(READY, b"bash -i\n"), (READY, b"exit\nexit\n")])
            assert out.count("PROCESSOR") == 1, out
        for shell in ["zsh", "fish"]:
            if shutil.which(shell):
                out = terminal([shell, "-i"], env, exchanges=EXIT)
                assert out.count("PROCESSOR") == 1, out
        # Exit from the first real PowerShell prompt. This proves interactive
        # startup without making its optional editor talk to a raw capture PTY.
        with (home / ".config/powershell/profile.ps1").open("a") as stream:
            stream.write("\nfunction global:prompt {\n"
                         "    [Console]::WriteLine('TR300_FIRST_PROMPT')\n"
                         "    [Console]::Out.Flush()\n"
                         "    [Environment]::Exit(0)\n}\n")
        ps_env = {**env, "TERM": "dumb", "POWERSHELL_TELEMETRY_OPTOUT": "1"}
        pwsh = shutil.which("pwsh")
        assert pwsh, "PowerShell 7 is required on this hosted qualification runner"
        for switches in [[], ["-i"]]:
            out = terminal([pwsh, "-NoLogo", *switches], ps_env)
            assert out.count("PROCESSOR") == 1 and "TR300_FIRST_PROMPT" in out, out
        script = home / "command.ps1"
        script.write_text("Write-Output 'PS_COMMAND_OK'\n")
        for switches in [["-Command", "'PS_COMMAND_OK'"], ["-File", str(script)], [str(script)]]:
            out = terminal([pwsh, "-NoLogo", *switches], ps_env)
            assert "PS_COMMAND_OK" in out and "PROCESSOR" not in out, out
        piped = subprocess.run([pwsh, "-NoLogo", "-i"], input=b"exit\n", env=ps_env,
                               timeout=20, check=True, capture_output=True)
        assert b"PROCESSOR" not in piped.stdout, piped.stdout
        print("Passed native PowerShell interactive, -i, command/script and redirection cases")
        for command, option in [(binary, "--startup"), (binary, "--fast"), (binary, "-f"),
                                (binary.with_name("report"), "fast")]:
            for width, height in [(80, 25), (26, 10), (11, 25), (80, 4), (0, 0)]:
                out = terminal([command, "--ascii", option], env, (width, height))
                lines = out.splitlines()
                if not width:
                    assert len(lines) == 1 and len(lines[0]) <= 24, out
                elif width < 12 or height <= 4:
                    assert not lines, out
                else:
                    assert 1 <= len(lines) <= height - 4, out
                    for line in lines:
                        cells = sum(0 if unicodedata.combining(c) else
                                    2 if unicodedata.east_asian_width(c) in "WF" else 1 for c in line)
                        assert cells < width, (width, line)

        # Keep the original 5.0 account preference until the user chooses a new one.
        config_dir = home / ("Library/Application Support" if os.uname().sysname == "Darwin" else ".config")
        legacy = config_dir / "tr300" / "startup-full"
        legacy.parent.mkdir(parents=True, exist_ok=True)
        legacy.touch()
        out = terminal([binary, "--startup"], env, (26, 10))
        assert len(out.splitlines()) > 10 and "UPTIME" in out, out
        mode_file = legacy.with_name("startup-mode")
        os.mkfifo(mode_file)
        out = terminal([binary, "--startup"], env, (26, 10))
        assert 1 <= len(out.splitlines()) <= 6, out
        mode_file.unlink()

        # Cycle report values directly, including across the ends of the list.
        configure(binary, env, LEFT + DOWN * 2 + RIGHT * 2 + b"q")
        assert legacy.with_name("default-fast").exists() and mode_file.read_text().strip() == "Fast"
        configure(binary.with_name("report"), env, RIGHT + DOWN * 2 + LEFT + b"q", flag="--config")
        assert not legacy.with_name("default-fast").exists() and mode_file.read_text().strip() == "Auto"
        # Enter opens the active value. Browsing a list only commits on Enter.
        configure(binary, env, DOWN * 2 + ENTER + LEFT + b"q")
        assert mode_file.read_text().strip() == "Auto"
        configure(binary, env, DOWN * 2 + ENTER + LEFT + ENTER + b"q")
        assert mode_file.read_text().strip() == "Full"
        configure(binary, env, DOWN + RIGHT + b"q")
        assert not legacy.with_name("startup-disabled").exists()

        # A disposable account can change preferences through the same menu users see.
        configure(binary.with_name("report"), env,
                  ENTER + DOWN + ENTER + DOWN * 2 + ENTER + ENTER + b"q", flag="--config")
        assert (legacy.parent / "default-fast").exists() and mode_file.read_text().strip() == "Full"
        out = terminal([binary], env, (26, 10))
        assert 1 <= len(out.splitlines()) <= 6, out
        out = terminal(["bash", "-i"], env, (26, 10), exchanges=EXIT)
        assert len(out.splitlines()) > 10 and "CPU USAGE" in out and "UPTIME" in out, out
        configure(binary, env, DOWN * 2 + ENTER + DOWN + ENTER + b"q")
        assert mode_file.read_text().strip() == "Auto"
        graphical = {**env, "TERM_PROGRAM": "WezTerm", "DISPLAY": ":0"}
        ssh = {**graphical, "SSH_CONNECTION": "192.0.2.1 12345 192.0.2.2 22"}
        console = {**graphical, "TERM": "linux"}
        out = terminal([binary, "--startup"], graphical, (26, 10))
        assert len(out.splitlines()) > 10 and "CPU USAGE" in out and "UPTIME" in out, out
        for session in [env, ssh, console]:
            out = terminal([binary, "--startup"], session, (26, 10))
            assert 1 <= len(out.splitlines()) <= 6 and "CPU USAGE" not in out, out
        standalone = home / "uninstall-test" / "tr300"
        standalone.parent.mkdir()
        shutil.copy2(binary, standalone)
        out = configure(standalone, env, DOWN * 4 + ENTER + DOWN * 2 + ENTER,
                        after=[(b"Are you sure? [y/N]: ", b"n\n")])
        assert out.index("\x1b[?1049l") < out.index("Are you sure?")
        assert "Are you sure? [y/N]" in out and "Uninstall cancelled." in out, out
        assert standalone.is_file()
        configure(binary, env, ENTER + UP + ENTER + DOWN * 2 + ENTER + UP * 2 + ENTER
                  + UP + ENTER + DOWN + ENTER,
                  after=[(b"TR-300 startup reports are disabled for your account.", b""), (SETTINGS, b"q")])
        assert not (legacy.parent / "default-fast").exists() and mode_file.read_text().strip() == "Fast"
        assert (legacy.parent / "startup-disabled").exists()
        assert "PROCESSOR" not in terminal(["bash", "-i"], env, exchanges=EXIT)
        configure(binary, env, DOWN + ENTER + ENTER, flag="--config",
                  after=[(b"Installation complete!", b""), (SETTINGS, b"q")])
        assert not (legacy.parent / "startup-disabled").exists()
        plain = terminal([binary, "config"], {**env, "TERM": "dumb"},
                         exchanges=[(b"Choose a number: ", b"0\n")])
        assert "\x1b[?1049h" not in plain and "Default report" in plain
        assert "PROCESSOR" in terminal(["bash", "-i"], env, exchanges=EXIT)
        out = terminal(["bash", "-c", 'source "$HOME/.bashrc"; echo COMMAND_OK'], env)
        assert out.strip() == "COMMAND_OK", out
        target = home / "redirected"
        terminal(["bash", "-c", 'exec "$1" --startup > "$2"', "bash", binary, target], env)
        assert target.read_bytes() == b""
        out = terminal(["bash", "-c", 'exec "$1" --startup </dev/null', "bash", binary], env)
        assert not out, out
        # Exercise the same profile-only opt-out and installer refresh used by updates.
        subprocess.run([binary, "uninstall"], input=b"1\n", check=True, capture_output=True, env=env)
        subprocess.run([binary, "configure-startup-user"], check=True, capture_output=True, env=env)
        assert "PROCESSOR" in terminal([binary, "--startup"], env)  # Explicit previews still work.
        assert not terminal([binary, "--startup-hook"], env, expected_exit=3)
        assert "PROCESSOR" not in terminal(["bash", "-i"], env, exchanges=EXIT)
        assert "PROCESSOR" in terminal([binary, "--fast"], env)
        subprocess.run([binary, "install"], check=True, capture_output=True, env=env)
        assert terminal(["bash", "-i"], env, exchanges=EXIT).count("PROCESSOR") == 1

        timings = {"--fast": [], "--startup": []}
        for _ in range(3):
            for flag, samples in timings.items():
                start = time.monotonic()
                assert "PROCESSOR" in terminal([binary, flag], env)
                samples.append((time.monotonic() - start) * 1000)
        print("Native 80x25 PTY median (3 samples): " + ", ".join(
            f"{flag} {statistics.median(samples):.1f} ms" for flag, samples in timings.items()))
        print("Passed local shell, nested PTY, viewport, redirection and noninteractive cases")


def remote(ssh_args):
    env = dict(os.environ, TERM="xterm")
    out = terminal(["ssh", *ssh_args, "-tt", "tr300-fixture"], env, exchanges=EXIT)
    assert out.count("PROCESSOR") == 1 and "SERVER IP" in out and "127.0.0.1" in out, out
    for tty in ["-T", "-tt"]:
        args = ["ssh", *ssh_args, tty, "tr300-fixture",
                "printf '%s %s %s\\n' REMOTE_COMMAND_OK \"$TERM_PROGRAM\" \"$DISPLAY\""]
        out = terminal(args, env)
        assert out.strip() == "REMOTE_COMMAND_OK WezTerm :0", out
    print("Passed OpenSSH PTY login, command without PTY and forced-PTY command")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("mode", choices=["local", "setup", "ssh"])
    parser.add_argument("path", type=Path)
    args = parser.parse_args()
    if args.mode == "local":
        local(args.path.resolve())
    elif args.mode == "setup":
        install_fixture(Path.home(), args.path.resolve(), os.environ)
        configure(args.path.resolve(), {**os.environ, "TERM": "xterm"},
                  DOWN * 2 + ENTER + DOWN * 2 + ENTER + b"q")
    else:
        remote(["-F", str(args.path)])
