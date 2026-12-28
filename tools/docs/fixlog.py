#!/usr/bin/env python3
"""Validate pending fix-log entries; fold them into history once per drain train."""
from __future__ import annotations

import argparse
import hashlib
import os
from pathlib import Path
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
NAME = re.compile(r"[0-9]{4}-[0-9]{2}-[0-9]{2}-[a-z0-9]+(?:-[a-z0-9]+)*\.md")
HEADER = re.compile(rb"## ([0-9]{4}-[0-9]{2}-[0-9]{2}) \xe2\x80\x94 [^\n]+\n")
START = b"# Fix log\n\n"


def entries(root: Path) -> list[tuple[Path, bytes, bytes]]:
    pending = root / "docs/history/fixlog.d"
    out = []
    if not pending.exists():
        return out
    for path in sorted(pending.iterdir(), reverse=True):
        if path.name == "README.md":
            continue
        if not NAME.fullmatch(path.name) or not path.is_file() or path.is_symlink():
            raise ValueError(f"invalid fix-log fragment: {path.name}")
        data = path.read_bytes()
        data.decode("utf-8")
        match = HEADER.match(data)
        if (not match or match[1].decode() != path.name[:10] or
                b"\r" in data or not data.endswith(b"\n") or
                len(re.findall(rb"(?m)^## ", data)) != 1 or
                b"<!-- fixlog:" in data):
            raise ValueError(f"expected one dated, LF-only entry: {path.name}")
        for label in (b"Symptom", b"Cause", b"Fix"):
            if not re.search(rb"(?m)^- " + label + rb": [^\n]+", data):
                raise ValueError(f"{path.name}: missing {label.decode()}")
        if not re.search(rb"(?m)^- (?:Guard|Tests?): [^\n]+", data):
            raise ValueError(f"{path.name}: missing guard or test evidence")
        digest = hashlib.sha256(data).hexdigest()
        marker = f"<!-- fixlog:{path.name}:{digest} -->".encode()
        out.append((path, data, marker))
    return out


def fold(root: Path, *, write: bool) -> int:
    history = root / "docs/history/FIXLOG.md"
    old = history.read_bytes()
    if not old.startswith(START):
        raise ValueError("unexpected FIXLOG heading; no changes made")
    pending = entries(root)
    blocks = []
    for path, data, marker in pending:
        prefix = f"<!-- fixlog:{path.name}:".encode()
        if prefix in old:
            if old.count(prefix) != 1 or marker + b"\n" + data not in old:
                raise ValueError(f"existing history disagrees with fragment: {path.name}")
        else:
            blocks.append(marker + b"\n" + data + b"\n")
    if not write:
        return len(pending)
    if blocks:
        # Preserve existing history bytes; replace atomically before clearing folded entries.
        replacement = START + b"".join(blocks) + old[len(START):]
        fd, temp = tempfile.mkstemp(prefix=".fixlog-", dir=history.parent)
        try:
            with os.fdopen(fd, "wb") as handle:
                handle.write(replacement)
                handle.flush()
                os.fsync(handle.fileno())
            os.chmod(temp, history.stat().st_mode & 0o777)
            os.replace(temp, history)
        finally:
            if os.path.exists(temp):
                os.unlink(temp)
    # A retry after interruption recognizes exact already-folded bytes above.
    for path, data, _ in pending:
        if path.read_bytes() != data:
            raise ValueError(f"fragment changed during fold: {path.name}")
        path.unlink()
    return len(pending)


def require_entry(root: Path, base: str) -> None:
    """Reviewer-selected behavior fix: require a new committed entry, including legacy PRs."""
    def git(*args: str) -> bytes:
        return subprocess.run(["git", "-C", str(root), *args], check=True,
                              stdout=subprocess.PIPE).stdout

    # Resolve the exact revision and use its common ancestor with HEAD.
    ref = git("rev-parse", "--verify", "--end-of-options", base + "^{commit}").strip().decode()
    ancestor = git("merge-base", ref, "HEAD").strip().decode()
    added = set(git("diff", "--name-only", "-z", "--diff-filter=A", ancestor,
                    "HEAD", "--", "docs/history/fixlog.d").split(b"\x00"))
    for path, data, _ in entries(root):
        relative = path.relative_to(root).as_posix()
        if relative.encode() in added:
            if git("show", f"HEAD:{relative}") != data:
                raise ValueError("committed fragment differs from worktree; review a clean checkout")
            return
    legacy = git("diff", "--no-ext-diff", "--unified=0", ancestor, "HEAD",
                 "--", "docs/history/FIXLOG.md")
    if re.search(rb"(?m)^\+## [0-9]{4}-[0-9]{2}-[0-9]{2} \xe2\x80\x94 [^\n]+", legacy):
        return
    raise ValueError("behavior fix has no new committed fix-log entry")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fold", action="store_true", help="drain train only: fold validated entries")
    parser.add_argument("--require-folded", action="store_true", help="train gate: reject pending entries")
    parser.add_argument("--require-entry", metavar="BASE", help="review a behavior fix against its base")
    args = parser.parse_args()
    if args.fold and (args.require_folded or args.require_entry):
        parser.error("choose fold or check, not both")
    try:
        count = fold(ROOT, write=args.fold)
        if args.require_entry:
            require_entry(ROOT, args.require_entry)
        if args.require_folded and count:
            raise ValueError(f"{count} pending fix-log entries; fold on train")
    except (OSError, UnicodeError, ValueError, subprocess.CalledProcessError) as exc:
        parser.exit(1, f"fixlog: {exc}\n")
    print(f"FIXLOG {'FOLDED' if args.fold else 'CHECKED'}: {count} pending entries")


if __name__ == "__main__":
    main()
