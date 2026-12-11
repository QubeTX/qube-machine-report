#!/usr/bin/env python3
"""Take one opt-in Apple Silicon research sample with an operator-selected macmon."""

import argparse
import json
from pathlib import Path
import subprocess
import time


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("macmon", type=Path, help="path to the macmon executable")
    args = parser.parse_args()
    interval_ms = 500
    start = time.monotonic()
    try:
        result = subprocess.run(
            [str(args.macmon.resolve()), "pipe", "-s", "1", "-i", str(interval_ms)],
            check=True, capture_output=True, timeout=10,
        )
        sample = json.loads(result.stdout)
        if not isinstance(sample, dict) or "temp" not in sample or "fans" not in sample:
            raise ValueError("unrecognized macmon sample")
    except (OSError, subprocess.SubprocessError, ValueError) as error:
        parser.exit(1, f"Could not sample macmon: {error}\n")

    # Keep source field names for temperatures and fans. Project only hardware
    # measurements, even if a newer macmon adds additional host information.
    temperatures = sample.get("temp") or {}
    print(json.dumps({
        "source": "macmon pipe",
        "interval_ms": interval_ms,
        "elapsed_ms": round((time.monotonic() - start) * 1000),
        "average_celsius": {k: temperatures.get(k) for k in ("cpu_temp_avg", "gpu_temp_avg")},
        "fans": [{k: fan.get(k) for k in ("name", "rpm")} for fan in sample.get("fans") or []],
        "estimated_watts": {k: sample.get(k) for k in ("cpu_power", "gpu_power", "chip_power")},
    }, indent=2))


if __name__ == "__main__":
    main()
