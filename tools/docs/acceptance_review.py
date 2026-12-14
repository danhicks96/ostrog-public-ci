"""Read a local issue snapshot and flag acceptance records for human review."""
import argparse
import json
from pathlib import Path
import re

ENTRY = re.compile(r"^### (OST-\d+) · ", re.M)
ISSUE_ID = re.compile(r"^\[?(OST-\d+)\b")
TRACKER = re.compile(r"\bTracking issue:?\**\s*\[#(\d+)\]\([^)]*/issues/(\d+)\)", re.I)


def index(records, states):
    if not isinstance(records, list):
        raise ValueError("invalid collection")
    result = {}
    for record in records:
        number = record["number"]
        if type(number) is not int or number <= 0 or number in result:
            raise ValueError("invalid or duplicate number")
        if record["state"] not in states:
            raise ValueError("invalid state")
        result[number] = record
    return result


def review(text, snapshot):
    issues = index(snapshot["issues"], ("OPEN", "CLOSED"))
    prs = index(snapshot["pulls"], ("OPEN", "CLOSED", "MERGED"))
    followups = {}
    for number, issue in issues.items():
        key = ISSUE_ID.match(issue["title"])
        if key and issue["state"] == "OPEN":
            followups.setdefault(key[1], []).append(number)
    results = []
    parts = ENTRY.split(text)
    retired = set(re.findall(r"^\| (OST-\d+) \| #\d+ \|", parts[0], re.M))
    for key, block in zip(parts[1::2], parts[2::2]):
        if key in retired:
            continue
        block = block.split("\n## ", 1)[0]
        state = re.search(r"\*\*State:\*\* ([^·\n]+)", block)
        if not state:
            continue
        state = state[1].strip()
        check = re.search(r"^\*\*(?:First implementation acceptance|Acceptance):\*\* (.*)", block, re.M)
        proof = check[1].strip() if check else ""
        flags = []
        # Imported summaries sometimes stop at a fixed character budget. Shorter
        # paraphrases and legitimate differences in wording are not failures.
        if proof.count("`") % 2 or (595 <= len(proof) <= 600 and not proof.endswith((".", "!", "?"))):
            flags.append("possible cutoff")
        links = []
        for label, target in TRACKER.findall(block):
            number = int(target)
            links.append(number)
            if target != label:
                flags.append("link number mismatch")
            issue = issues.get(number)
            if issue is None:
                flags.append("linked issue unavailable")
            elif (other := ISSUE_ID.match(issue["title"])) and other[1] != key:
                flags.append("number refers to another OST entry")
        pending = sorted(followups.get(key, []))
        if len(pending) > 1:
            flags.append("multiple open issues")
        if state in ("Landed", "Released") and pending:
            flags.append("open acceptance after integration")
        refs = re.search(r"\*\*Public PR:\*\* (.*)", block)
        pulls = [int(n) for n in re.findall(r"/pull/(\d+)", refs[1])] if refs else []
        if state not in ("Landed", "Released"):
            if any(prs.get(n, {}).get("state") == "MERGED" for n in pulls):
                flags.append("merged PR with unsettled ledger state")
            if any(n not in prs for n in pulls):
                flags.append("PR unavailable")
        if flags:
            results.append(dict(key=key, state=state, reasons=flags, acceptance=proof,
                                tracking=links, open_issues=pending, pulls=pulls))
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("snapshot", type=Path)
    parser.add_argument("--backlog", type=Path,
                        default=Path(__file__).resolve().parents[2] / "docs/BACKLOG.md")
    args = parser.parse_args()
    try:
        entries = review(args.backlog.read_text(encoding="utf-8"),
                         json.loads(args.snapshot.read_text(encoding="utf-8")))
    except (OSError, KeyError, TypeError, ValueError) as exc:
        parser.error(f"review inputs unavailable or invalid ({type(exc).__name__})")
    print(json.dumps(entries, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
