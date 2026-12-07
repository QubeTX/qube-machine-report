"""Stage the two commands from an authenticated cargo-dist Windows ZIP."""
import hashlib
import io
from pathlib import Path
import shutil
import stat
import sys
import tempfile
import zipfile


def stage(archive_path: Path, digest: str, destination: Path) -> None:
    payload = archive_path.read_bytes()
    if digest != "sha256:" + hashlib.sha256(payload).hexdigest():
        raise ValueError("Windows ZIP does not match the exact release draft")
    if destination.exists() or destination.is_symlink():
        raise ValueError(f"Command staging destination already exists: {destination}")
    commands = ("tr300.exe", "report.exe")
    expected = sorted((*commands, "CHANGELOG.md", "LICENSE", "README.md"))
    with zipfile.ZipFile(io.BytesIO(payload)) as archive:
        entries = archive.infolist()
        if sorted(entry.orig_filename for entry in entries) != expected:
            raise ValueError("Expected the exact cargo-dist Windows ZIP inventory")
        for entry in entries:
            kind = stat.S_IFMT(entry.external_attr >> 16)
            windows_attributes = entry.external_attr & 0xFFFF
            if (
                entry.file_size <= 0
                or kind not in (0, stat.S_IFREG)
                or windows_attributes & (stat.FILE_ATTRIBUTE_DIRECTORY | stat.FILE_ATTRIBUTE_REPARSE_POINT)
                or entry.flag_bits & 1
            ):
                raise ValueError(f"Expected a nonempty regular file: {entry.filename}")
        destination.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=destination.parent) as temp:
            pair = Path(temp) / "commands"
            pair.mkdir()
            for name in commands:
                with archive.open(name) as source, (pair / name).open("xb") as output:
                    shutil.copyfileobj(source, output)
            pair.rename(destination)


if __name__ == "__main__":
    stage(Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3]))
