"""Request an actual Windows OpenSSH shell in a dedicated interactive console."""
import ctypes as C
from ctypes import wintypes as W
import os
from pathlib import Path
import subprocess
import sys
import time
import traceback


class Coord(C.Structure):
    _fields_ = [("x", C.c_short), ("y", C.c_short)]


class BufferInfo(C.Structure):
    _fields_ = [("size", Coord), ("cursor", Coord), ("attributes", W.WORD),
                ("window", W.SMALL_RECT), ("maximum", Coord)]


def login_report(view):
    # The SSH endpoint is known even when the guest exposes no processor name.
    rows = [line.replace("│", " ").replace("|", " ").split() for line in view.splitlines()]
    endpoints = [row for row in rows if row[:2] == ["SERVER", "IP"]]
    return (endpoints == [["SERVER", "IP", "127.0.0.1"]]
            and any(row[:1] == ["OS"] and "Windows" in row[1:] for row in rows))


def shell(ssh, config, mode):
    kernel = C.WinDLL("kernel32", use_last_error=True)
    kernel.GetStdHandle.restype = W.HANDLE
    handle = kernel.GetStdHandle(-11)

    def call(name, types, *args):
        fn = getattr(kernel, name)
        fn.argtypes = [W.HANDLE, *types]
        if not fn(handle, *args):
            raise C.WinError(C.get_last_error())

    rect = W.SMALL_RECT(0, 0, 79, 24)
    call("SetConsoleWindowInfo", [W.BOOL, C.POINTER(W.SMALL_RECT)], True, C.byref(rect))
    call("SetConsoleScreenBufferSize", [Coord], Coord(80, 512))
    command = [ssh, "-F", config, "-tt", "tr300-fixture"]
    if mode == "command":
        # Let ConPTY deliver the terminal frame before the short command exits.
        command.append("echo REMOTE_COMMAND_OK & ping -n 4 127.0.0.1 >nul")
    proc = subprocess.Popen(command)
    try:
        deadline = time.monotonic() + 40
        saw_command_output = False
        while True:
            info = BufferInfo()
            call("GetConsoleScreenBufferInfo", [C.POINTER(BufferInfo)], C.byref(info))
            rows = []
            # Include scrollback so an extra startup report cannot scroll out of view.
            for row in range(info.window.Bottom + 1):
                buf = C.create_unicode_buffer(81)
                count = W.DWORD()
                call("ReadConsoleOutputCharacterW", [W.LPWSTR, W.DWORD, Coord, C.POINTER(W.DWORD)],
                     buf, 80, Coord(0, row), C.byref(count))
                rows.append(buf.value.rstrip())
            view = "\n".join(rows)
            status = proc.poll()
            if mode == "command":
                if any(marker in view for marker in ("TR-300", "SERVER IP", "PROCESSOR", "MEMORY")):
                    raise AssertionError(f"Forced-PTY command printed a startup report:\n{view}")
                saw_command_output = saw_command_output or "REMOTE_COMMAND_OK" in view
                if saw_command_output and status is not None:
                    if status != 0:
                        raise AssertionError("The forced-PTY SSH command failed")
                    return
            elif login_report(view) and any(row.endswith(">") for row in rows):
                return
            if status is not None or time.monotonic() > deadline:
                raise AssertionError(f"Missing expected output from the remote {mode}:\n{view}")
            time.sleep(0.2)
    finally:
        if proc.poll() is None:
            proc.terminate()
        proc.wait(timeout=10)


if __name__ == "__main__":
    ssh, config, logfile = sys.argv[1:4]
    if len(sys.argv) == 5:
        try:
            shell(ssh, config, sys.argv[4])
        except Exception:
            Path(logfile).write_text(traceback.format_exc(), encoding="utf8")
            sys.exit(1)
    else:
        startup = subprocess.STARTUPINFO()
        startup.dwFlags |= subprocess.STARTF_USESHOWWINDOW
        startup.wShowWindow = subprocess.SW_HIDE
        for mode in ["login", "command"]:
            result = subprocess.run([sys.executable, __file__, ssh, config, logfile, mode],
                                    creationflags=subprocess.CREATE_NEW_CONSOLE, startupinfo=startup, timeout=65)
            if result.returncode:
                raise RuntimeError(Path(logfile).read_text(encoding="utf8"))
            print(f"Passed Windows OpenSSH {mode} with an 80x25 client console")
