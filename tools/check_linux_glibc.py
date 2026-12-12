#!/usr/bin/env python3
"""Check glibc requirements on the actual x86-64 ELF files going into an archive."""

import os
from pathlib import Path
import re
import subprocess
import sys


def version(value):
    if not re.fullmatch(r"[0-9]+\.[0-9]+(?:\.[0-9]+)?", value):
        raise ValueError(f"invalid glibc version {value!r} (example: 2.35)")
    parts = tuple(map(int, value.split(".")))
    return parts + (0,) * (3 - len(parts))


def requires(path):
    process = subprocess.run(
        ["readelf", "--wide", "--file-header", "--version-info", "--", path],
        check=True, capture_output=True, text=True, env={**os.environ, "LC_ALL": "C"},
    )
    text = process.stdout
    if not re.search(r"^\s*Class:\s+ELF64$", text, re.M) or not re.search(
        r"^\s*Machine:\s+Advanced Micro Devices X86-64$", text, re.M
    ):
        raise ValueError(f"{path.name}: expected a Linux x86-64 ELF file")
    _, _, needs = text.partition("Version needs section ")
    for match in re.finditer(r"\bName: GLIBC_(\S+)", needs):
        name = match[1]
        try:
            yield version(name), name
        except ValueError:
            raise ValueError(f"{path.name}: unrecognized glibc requirement GLIBC_{name}") from None


def main(args):
    if len(args) < 2:
        print("usage: check_linux_glibc.py MAX_VERSION ELF...", file=sys.stderr)
        return 2
    ceiling, *paths = args
    try:
        cap = version(ceiling)
        for item in paths:
            path = Path(item)
            highest = max(requires(path), default=None)
            if highest is None:
                print(f"{path.name}: no versioned glibc requirement")
            elif highest[0] > cap:
                raise ValueError(f"{path.name} requires glibc {highest[1]}, above the {ceiling} ceiling")
            else:
                print(f"{path.name}: glibc {highest[1]} or newer (ceiling {ceiling})")
    except subprocess.CalledProcessError as error:
        print(f"Linux ABI check failed: {error.stderr.strip()}", file=sys.stderr)
        return 1
    except (OSError, ValueError) as error:
        print(f"Linux ABI check failed: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
