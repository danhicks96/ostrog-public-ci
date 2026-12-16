#!/usr/bin/env python3
"""Every enum in hf-sim/src at a release baseline must be an unchanged prefix of the same
enum here: saves store variants by position, so a variant appended out of order (a merge
putting a branch's new variants before master's) loads old saves wrong.

Usage:
  tools/enum_order.py <worktree> <base ref>   compare the worktree with that ref
  tools/enum_order.py <worktree> --select-baseline
                                             print the newest tag reachable from HEAD~1

A missing release baseline (no reachable tag, shallow clone, first commit) is an intentional
skip and exits 2 from --select-baseline. A broken checkout, an unreadable ref or any failed
Git read is an error and exits 1 from either mode. Neither is ever reported as a pass.
"""
import os
import re
import subprocess
import sys


def git(wt, *args):
    """Run git in `wt`, capturing output so no read failure is ever mistaken for empty data."""
    return subprocess.run(
        ["git", "-C", wt, *args],
        capture_output=True,
        encoding="utf-8",
        errors="replace",
    )


def die(message):
    print(f"enum_order: {message}", file=sys.stderr)
    raise SystemExit(1)


def skip(message):
    print(f"enum_order: {message}", file=sys.stderr)
    raise SystemExit(2)


def working_tree(wt):
    r = git(wt, "rev-parse", "--is-inside-work-tree")
    if r.returncode != 0 or r.stdout.strip() != "true":
        die(f"not a Git work tree: {wt!r} ({r.stderr.strip() or 'git failed'})")


def valid_ref(wt, ref):
    return git(wt, "rev-parse", "--verify", "--quiet", f"{ref}^{{commit}}").returncode == 0


def select_baseline(wt):
    """Find a trustworthy release baseline without piping `git tag` into `head`.

    Exit 0 + ref: a verified tag merged into HEAD~1.
    Exit 2:       intentional no-release-baseline (no tag / shallow clone / first commit).
    Exit 1:       broken checkout or failed Git read; must fail CI, not skip it.
    """
    working_tree(wt)
    if git(wt, "rev-parse", "--verify", "--quiet", "HEAD").returncode != 0:
        die("HEAD cannot be read")

    shallow = git(wt, "rev-parse", "--is-shallow-repository")
    if shallow.returncode != 0:
        die("git cannot report whether the checkout is shallow")
    is_shallow = shallow.stdout.strip() == "true"

    parent = git(wt, "rev-parse", "--verify", "--quiet", "HEAD~1")
    if parent.returncode != 0:
        commits = git(wt, "rev-list", "--count", "HEAD")
        if commits.returncode != 0:
            die("git cannot count commits in HEAD")
        if is_shallow or commits.stdout.strip() == "1":
            skip("no release baseline (shallow clone or first commit); skipped by design")
        die("HEAD~1 cannot be read in a full history")

    # Capture the whole list: a pipe to `head` makes git die of SIGPIPE under `pipefail`,
    # which used to turn a valid baseline into a silent skip.
    tags = git(wt, "tag", "--merged", parent.stdout.strip(), "--sort=-creatordate")
    if tags.returncode != 0:
        die(f"git tag failed: {tags.stderr.strip() or 'unknown error'}")
    names = [line for line in tags.stdout.splitlines() if line]
    if not names:
        skip("no release baseline (no tag merged into HEAD~1); skipped by design")

    base = names[0]
    if not valid_ref(wt, base):
        die(f"selected baseline {base!r} cannot be read")
    print(base)


def enums(text):
    out = {}
    for m in re.finditer(r"pub enum (\w+)[^{]*\{", text):
        i = m.end()
        depth = 1
        body = []
        j = i
        while depth and j < len(text):
            c = text[j]
            if c in "{(":
                depth += 1
            elif c in "})":
                depth -= 1
            j += 1
        seg = text[i : j - 1]
        names, d = [], 0
        for line in seg.split("\n"):
            s = line.strip()
            if d == 0:
                mm = re.match(r"([A-Z]\w*)\s*(\{|\(|,|=|$)", s)
                if mm and not s.startswith("//") and not s.startswith("#"):
                    names.append(mm.group(1))
            d += line.count("{") + line.count("(") - line.count("}") - line.count(")")
        out[m.group(1)] = names
    return out


def check(wt, base):
    working_tree(wt)
    if not valid_ref(wt, base):
        die(f"unreadable comparison baseline {base!r}")

    current = git(wt, "ls-files", "crates/hf-sim/src")
    if current.returncode != 0:
        die(f"git ls-files failed: {current.stderr.strip() or 'unknown error'}")
    files = [f for f in current.stdout.splitlines() if f.endswith(".rs")]
    if not files:
        die("no tracked .rs files under crates/hf-sim/src; cannot check enum order")

    # Files that did not exist at the baseline are genuinely new, not reorderings.
    baseline_files = git(wt, "ls-tree", "-r", "--name-only", base, "--", "crates/hf-sim/src")
    if baseline_files.returncode != 0:
        die(f"git ls-tree failed for {base!r}: {baseline_files.stderr.strip() or 'unknown error'}")
    at_base = set(baseline_files.stdout.splitlines())

    bad = 0
    for f in files:
        if f not in at_base:
            continue
        old = git(wt, "show", f"{base}:{f}")
        if old.returncode != 0:
            die(f"git show failed for {f} at {base!r}: {old.stderr.strip() or 'unknown error'}")
        try:
            with open(os.path.join(wt, f), encoding="utf-8") as handle:
                new = handle.read()
        except OSError as error:
            die(f"cannot read {f}: {error}")

        eo, en = enums(old.stdout), enums(new)
        for k, v in eo.items():
            if k in en and en[k][: len(v)] != v:
                bad += 1
                first = next(
                    i
                    for i, (a, b) in enumerate(zip(v, en[k] + [""] * len(v)))
                    if a != b
                )
                print(
                    f"{f}: enum {k}: base variant {first} {v[first]!r} is now "
                    f"{en[k][first] if first < len(en[k]) else None!r}"
                )

    print("enum prefix check:", "OK" if not bad else f"{bad} reordered")
    return 1 if bad else 0


def main():
    if len(sys.argv) != 3:
        die("usage: enum_order.py <worktree> <base ref|--select-baseline>")
    wt, base = sys.argv[1], sys.argv[2]
    if base == "--select-baseline":
        select_baseline(wt)
        return 0
    return check(wt, base)


if __name__ == "__main__":
    sys.exit(main())
