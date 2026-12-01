"""Read the visible rows of a disposable classic Windows console after TR-300 runs."""
import ctypes as C
from ctypes import wintypes as W
import os
from pathlib import Path
import shutil
import socket
import subprocess
import sys
import tempfile
import time
import traceback
import msvcrt


class Coord(C.Structure):
    _fields_ = [("x", C.c_short), ("y", C.c_short)]


class BufferInfo(C.Structure):
    _fields_ = [
        ("size", Coord), ("cursor", Coord), ("attributes", W.WORD),
        ("window", W.SMALL_RECT), ("maximum", Coord),
    ]


class KeyEvent(C.Structure):
    _fields_ = [("down", W.BOOL), ("count", W.WORD), ("vk", W.WORD), ("scan", W.WORD),
                ("char", C.c_wchar), ("state", W.DWORD)]


class InputRecord(C.Structure):
    _fields_ = [("kind", W.WORD), ("key", KeyEvent)]


def exercise_settings(exe, shell, args, cols, rows):
    kernel = C.WinDLL("kernel32", use_last_error=True)
    kernel.GetStdHandle.restype = W.HANDLE
    input_handle = kernel.GetStdHandle(-10)
    kernel.WriteConsoleInputW.argtypes = [W.HANDLE, C.POINTER(InputRecord), W.DWORD, C.POINTER(W.DWORD)]
    kernel.ReadConsoleOutputCharacterW.argtypes = [W.HANDLE, W.LPWSTR, W.DWORD, Coord, C.POINTER(W.DWORD)]
    kernel.GetConsoleScreenBufferInfo.argtypes = [W.HANDLE, C.POINTER(BufferInfo)]

    def key(vk, char="\0", state=0):
        records = (InputRecord * 2)(*[InputRecord(1, KeyEvent(down, 1, vk, 0, char, state))
                                      for down in (True, False)])
        written = W.DWORD()
        if not kernel.WriteConsoleInputW(input_handle, records, 2, C.byref(written)) or written.value != 2:
            raise C.WinError(C.get_last_error())

    def visible():
        # Open the active buffer, which changes on entry to and exit from the TUI.
        fd = os.open("CONOUT$", os.O_RDWR | os.O_BINARY)
        try:
            handle = msvcrt.get_osfhandle(fd)
            info = BufferInfo()
            if not kernel.GetConsoleScreenBufferInfo(handle, C.byref(info)):
                raise C.WinError(C.get_last_error())
            width = info.window.Right - info.window.Left + 1
            lines = []
            for row in range(info.window.Top, info.window.Bottom + 1):
                buf, count = C.create_unicode_buffer(width + 1), W.DWORD()
                if not kernel.ReadConsoleOutputCharacterW(handle, buf, width, Coord(info.window.Left, row), C.byref(count)):
                    raise C.WinError(C.get_last_error())
                lines.append(buf.value.rstrip())
            return "\n".join(lines)
        finally:
            os.close(fd)

    def wait_for(*words):
        until = time.monotonic() + 15
        while True:
            text = visible()
            if all(word in text for word in words):
                return text
            if time.monotonic() >= until or proc.poll() is not None:
                raise AssertionError(f"{shell} {cols}x{rows} missing {words!r}:\n{text}")
            time.sleep(0.05)

    target = exe if shell == "ps5" else exe.with_name("report.exe")
    action = "config" if cols >= 80 else "--config"
    env = {**os.environ, "TR300_TARGET": str(target), "TERM": "xterm"}
    program = ("Write-Output SHELL_BEFORE; & $env:TR300_TARGET " + action
               + "; $rc=$LASTEXITCODE; Write-Output SHELL_AFTER; exit $rc")
    proc = subprocess.Popen([*args, "-Command", program], env=env)
    try:
        brand = ("QubeTX",) if rows >= 14 else ("TR-300 settings",)
        screen = wait_for("> Default report", "Manage auto-run", "Up/Down", "Left/Right", "Enter", *brand)
        assert ("QubeTX" in screen) == (rows >= 14)
        key(0x0d, "\r")
        choices = wait_for("Full", "Fast", "Current", "> ")
        original, other = ("Fast", "Full") if "> Fast" in choices else ("Full", "Fast")
        key(0x27)
        wait_for("> " + other)
        key(0x25)
        wait_for("> " + original)
        key(0x1b, "\x1b")
        wait_for("> Default report", "Manage auto-run")
        key(0x28)
        key(0x28)
        wait_for("> Auto-run report mode")
        key(0x0d, "\r")
        wait_for("Fast", "Full", "Auto", "Current")
        key(0x1b, "\x1b")
        wait_for("> Auto-run report mode", "Manage auto-run")
        key(0x23)  # End
        key(0x27)  # Right on the action row must not start removal.
        key(0x0d, "\r")
        wait_for("> Keep installed", "Complete uninstall")
        key(0x25)  # Left wraps to the last choice, without selecting it.
        wait_for("> Complete uninstall")
        key(0x27)
        wait_for("> Keep installed")
        key(0x0d, "\r")  # Default action is safe.
        wait_for("> Uninstall options", "Manage auto-run")
        if cols >= 80:
            key(0x1b, "\x1b")
        else:
            key(ord("C"), "\x03", 0x08)  # Ctrl+C in raw mode
        assert proc.wait(timeout=10) == 0
        restored = visible()
        assert "SHELL_BEFORE" in restored and "SHELL_AFTER" in restored and "Uninstall options" not in restored, restored
    finally:
        if proc.poll() is None:
            key(ord("Q"), "q")
            proc.wait(timeout=10)


def exercise(exe, shell, cols, rows, directory):
    kernel = C.WinDLL("kernel32", use_last_error=True)
    kernel.GetStdHandle.restype = W.HANDLE
    handle = kernel.GetStdHandle(-11)

    def call(name, types, *args):
        fn = getattr(kernel, name)
        fn.argtypes = [W.HANDLE, *types]
        if not fn(handle, *args):
            raise C.WinError(C.get_last_error())

    def read_lines(start, end, column=0):
        lines = []
        for row in range(start, end):
            buf = C.create_unicode_buffer(cols + 1)
            count = W.DWORD()
            call("ReadConsoleOutputCharacterW", [W.LPWSTR, W.DWORD, Coord, C.POINTER(W.DWORD)],
                 buf, cols, Coord(column, row), C.byref(count))
            lines.append(buf.value.rstrip())
        return "\n".join(lines)

    rect = W.SMALL_RECT(0, 0, cols - 1, rows - 1)
    call("SetConsoleWindowInfo", [W.BOOL, C.POINTER(W.SMALL_RECT)], True, C.byref(rect))
    call("SetConsoleScreenBufferSize", [Coord], Coord(cols, 512))
    # Start with pre-existing shell output. The header must survive scrolling.
    call("SetConsoleCursorPosition", [Coord], Coord(0, rows - 2))
    if shell == "cmd":
        batch = directory / "interactive.cmd"
        batch.write_text('@echo off\n"%TR300_TARGET%" --startup-hook\n'
                         'if errorlevel 1 exit 90\n"%TR300_TARGET%" --startup-hook\n'
                         'if not errorlevel 3 exit 91\nexit 0\n', encoding="ascii")
        command = [os.environ["COMSPEC"], "/d", "/q", "/k", str(batch)]
        quiet = [os.environ["COMSPEC"], "/d", "/c", str(exe), "--startup-hook"]
    else:
        host = (Path(os.environ["SystemRoot"]) / "System32/WindowsPowerShell/v1.0/powershell.exe"
                if shell == "ps5" else shutil.which("pwsh"))
        if not host:
            raise RuntimeError("PowerShell 7 unavailable")
        args = [str(host), "-NoLogo", "-NoProfile"]
        run = "& $env:TR300_TARGET --startup-hook"
        command = [*args, "-NoExit", "-Command", run + "; if ($LASTEXITCODE -ne 0) { exit 90 }; "
                   + run + "; if ($LASTEXITCODE -ne 3) { exit 91 }; exit 0"]
        quiet = [*args, "-Command", run + "; exit $LASTEXITCODE"]
    env = os.environ.copy()
    env["TR300_TARGET"] = str(exe)
    # A noninteractive command can still have real console handles.
    if subprocess.run(quiet, env=env, timeout=30).returncode != 3:
        raise AssertionError(f"{shell} emitted a banner in command mode")
    subprocess.run(command, env=env, check=True, timeout=30)
    print("Profiles loaded (test)", flush=True)
    print("Prompt> ", end="", flush=True)
    info = BufferInfo()
    call("GetConsoleScreenBufferInfo", [C.POINTER(BufferInfo)], C.byref(info))
    visible = read_lines(info.window.Top, info.window.Bottom + 1, info.window.Left)
    if socket.gethostname().casefold() not in visible.casefold() or "Prompt>" not in visible or "Profiles loaded" not in visible:
        raise AssertionError(f"{shell} {cols}x{rows} lost heading or prompt:\n{visible}")

    for start, (command, option) in enumerate([(exe, "-f"), (exe.with_name("report.exe"), "fast")], 1):
        top = start * 100
        call("SetConsoleCursorPosition", [Coord], Coord(0, top))
        subprocess.run([str(command), "--ascii", option], env=env, check=True, timeout=30)
        call("GetConsoleScreenBufferInfo", [C.POINTER(BufferInfo)], C.byref(info))
        displayed = info.cursor.y - top
        if not 1 <= displayed <= rows - 4 or info.cursor.x != 0:
            raise AssertionError(f"{command.name} {option} exceeded {cols}x{rows}: {displayed} rows")
        if "PROCESSOR" not in read_lines(top, info.cursor.y):
            raise AssertionError(f"{command.name} {option} omitted processor details")

    if shell != "cmd":
        exercise_settings(exe, shell, args, cols, rows)


def main():
    if len(sys.argv) > 2:
        exe, shell, width, height, tmp = sys.argv[1:]
        try:
            exercise(Path(exe), shell, int(width), int(height), Path(tmp))
        except Exception:
            (Path(tmp) / "failure.txt").write_text(traceback.format_exc(), encoding="utf-8")
            return 1
        return 0
    exe = Path(sys.argv[1]).resolve(strict=True)
    with tempfile.TemporaryDirectory() as tmp:
        for shell in ("cmd", "ps5", "ps7"):
            for width, height in ((80, 25), (42, 12)):
                startup = subprocess.STARTUPINFO()
                startup.dwFlags |= subprocess.STARTF_USESHOWWINDOW
                startup.wShowWindow = subprocess.SW_HIDE
                result = subprocess.run([sys.executable, __file__, str(exe), shell,
                                         str(width), str(height), tmp], startupinfo=startup,
                                        creationflags=subprocess.CREATE_NEW_CONSOLE, timeout=90)
                if result.returncode:
                    raise RuntimeError((Path(tmp) / "failure.txt").read_text(encoding="utf-8"))
                print(f"{shell} {width}x{height}: header and prompt visible, once per console")
    return 0


if __name__ == "__main__":
    sys.exit(main())
