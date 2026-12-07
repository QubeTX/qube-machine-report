"""Add supplemental native installers to the public cargo-dist download manifest."""

import json
import sys
from pathlib import Path


def record(manifest):
    releases = manifest["releases"]
    if len(releases) != 1 or releases[0]["app_name"] != "tr300":
        raise ValueError("expected exactly one tr300 release")
    artifacts = manifest["artifacts"]
    downloads = releases[0]["artifacts"]
    for arch in ("x86_64", "aarch64"):
        target = f"{arch}-pc-windows-msvc"
        base = f"tr300-{target}"
        archive = artifacts[f"{base}.zip"]
        commands = [asset for asset in archive["assets"] if asset["kind"] == "executable"]
        if sorted(command["path"] for command in commands) != ["report.exe", "tr300.exe"]:
            raise ValueError(f"incomplete binary pair for {target}")
        for suffix in (".msi", "-corporate.msi", "-setup.exe", "-corporate-setup.exe"):
            name = base + suffix
            checksum = name + ".sha256"
            if any(key in artifacts or key in downloads for key in (name, checksum)):
                raise ValueError(f"installer name overlaps a cargo-dist producer: {name}")
            artifacts[name] = {"name": name, "kind": "installer", "target_triples": [target],
                               "assets": commands, "description": f"install via {name.split('.')[-1]}",
                               "checksum": checksum}
            artifacts[checksum] = {"name": checksum, "kind": "checksum", "target_triples": [target]}
            downloads.extend((name, checksum))


if __name__ == "__main__":
    path = Path(sys.argv[1])
    data = json.loads(path.read_text(encoding="utf-8"))
    record(data)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
