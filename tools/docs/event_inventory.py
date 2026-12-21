#!/usr/bin/env python3
"""Inventory production hf-sim EventSink raises without running the simulation."""
import argparse
from dataclasses import dataclass
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[2]
SOURCE = Path("crates/hf-sim/src")
OUTPUT = Path("docs/FLIGHT-RECORDER-EVENTS.md")
RESERVED = frozenset({"CaveIn"})
LEVELS = {"Trace", "Minor", "Notable", "Major"}
OPEN = {"(": ")", "[": "]", "{": "}"}
CLOSE = set(OPEN.values())
TOKEN = re.compile(
    r'//[^\n]*|/\*|(?:br|r)(?P<hashes>#{0,255})"[\s\S]*?"(?P=hashes)'
    r'|b?"(?:\\[\s\S]|[^"\\])*"|b?\'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^\'\\\n])\''
    r'|[A-Za-z_][A-Za-z_0-9]*|::|->|[^\s]'
)


@dataclass(frozen=True)
class Token:
    value: str
    line: int


def tokenize(text):
    """Ignore comments and keep literals opaque, preserving source line numbers."""
    pos, line = 0, 1
    while match := TOKEN.search(text, pos):
        line += text.count("\n", pos, match.start())
        start, pos = match.start(), match.end()
        word = match[0]
        if word.startswith("//"):
            continue
        if word == "/*":
            depth = 1
            while depth:
                nested = re.search(r"/\*|\*/", text[pos:])
                if nested is None:
                    raise ValueError(f"line {line}: unterminated comment")
                pos += nested.end()
                depth += 1 if nested[0] == "/*" else -1
        else:
            opaque = word.startswith(('"', "'", 'b"', "b'", 'r"', 'br"', 'r#', 'br#'))
            yield Token("<literal>" if opaque else word, line)
        line += text.count("\n", start, pos)


class RustSource:
    def __init__(self, path, text):
        self.path = path
        self.tokens = list(tokenize(text))
        self.words = [t.value for t in self.tokens]
        self.ends, self.scopes = {}, []
        stack = []
        for i, word in enumerate(self.words):
            self.scopes.append(tuple(stack))
            if word in OPEN:
                stack.append(i)
            elif word in CLOSE:
                if not stack or OPEN[self.words[stack[-1]]] != word:
                    self.fail(i, f"unbalanced {word}")
                self.ends[stack.pop()] = i
        if stack:
            self.fail(stack[-1], "unclosed group")

    def fail(self, i, message):
        raise ValueError(f"{self.path}:{self.tokens[i].line}: {message}")

    def split(self, start, stop, separator):
        """Split exclusive token bounds on a top-level separator."""
        parts = []
        first = i = start
        while i < stop:
            if self.words[i] == separator:
                parts.append((first, i))
                first = i + 1
            i = self.ends.get(i, i) + 1
        if first < stop:
            parts.append((first, stop))
        return parts

    def enum(self, name):
        for i in range(len(self.words) - 2):
            if self.words[i:i + 3] != ["enum", name, "{"]:
                continue
            for a, b in self.split(i + 3, self.ends[i + 2], ","):
                while self.words[a:a + 2] == ["#", "["]:
                    a = self.ends[a + 1] + 1
                if a >= b or not re.fullmatch(r"[A-Z]\w*", self.words[a]):
                    self.fail(a, f"unsupported variant in {name}")
                yield self.words[a]
            return
        raise ValueError(f"{self.path}: missing enum {name}")

    def cfg_test_ranges(self):
        """Drop explicit test modules/items; production cfg branches still count."""
        for i in range(len(self.words) - 7):
            if self.words[i:i + 7] != ["#", "[", "cfg", "(", "test", ")", "]"]:
                continue
            j = i + 7
            while self.words[j:j + 2] == ["#", "["]:
                j = self.ends[j + 1] + 1
            while j < len(self.words):
                word = self.words[j]
                if word in {"{", ";"}:
                    yield i, self.ends.get(j, j)
                    break
                j = self.ends.get(j, j) + 1

    def aliases(self, name):
        return {name} | {
            self.words[i + 2]
            for i in range(len(self.words) - 2)
            if self.words[i:i + 2] == [name, "as"]
        }

    def named_values(self, start, stop, prefixes, allowed):
        return [
            i + 2
            for i in range(start, stop - 2)
            if self.words[i] in prefixes and self.words[i + 1] == "::"
            and self.words[i + 2] in allowed
        ]

    def containing_value(self, name, use, prefixes, allowed):
        # Some producers bind a staged optional constructor or drain a temporary
        # Vec of kinds. Track those patterns within the surrounding lexical function.
        for brace in reversed(self.scopes[use]):
            if self.words[brace] != "{":
                continue
            head = brace - 1
            while head >= 0 and self.words[head] not in {"{", "}", ";"}:
                head -= 1
            span = self.words[head + 1:brace]
            if len(span) >= 8 and span[-8:-1] == ["if", "let", "Some", "(", name, ")", "="]:
                var = span[-1]
                return self.initializers(var, head + 1, prefixes, allowed)
            if "for" in span and "in" in span:
                first, last = span.index("for"), span.index("in")
                if name in span[first + 1:last]:
                    iterator = span[last + 1:]
                    if len(iterator) == 1:
                        var = iterator[0]
                        return self.collection(var, head + 1, prefixes, allowed)
            # Stop at the current named function; never look into a sibling.
            if "fn" in span:
                break
        return []

    def function_start(self, at):
        return max(
            (i for i in range(at) if self.words[i] == "fn"),
            default=0,
        )

    def initializers(self, name, before, prefixes, allowed):
        picks = []
        for i in range(self.function_start(before), before):
            if self.words[i:i + 2] == [name, "="]:
                parts = self.split(i + 2, before, ";")
                if parts:
                    picks.extend(self.named_values(*parts[0], prefixes, allowed))
        return picks

    def collection(self, name, before, prefixes, allowed):
        picks = []
        for i in range(self.function_start(before), before):
            if self.words[i:i + 4] == [name, ".", "push", "("]:
                picks.extend(self.named_values(i + 4, self.ends[i + 3], prefixes, allowed))
        return picks

    def function_body(self, name):
        for i in range(len(self.words) - 3):
            if self.words[i:i + 3] == ["fn", name, "("]:
                j = self.ends[i + 2] + 1
                while self.words[j] not in {";", "{"}:
                    j = self.ends.get(j, j) + 1
                if self.words[j] == "{":
                    return j + 1, self.ends[j]
        raise ValueError(f"{self.path}: missing function body {name}")

    def resolve(self, start, stop, prefixes, allowed, seen=frozenset()):
        """Follow a local binding or same-file helper; reject unaccounted for arguments."""
        if start in seen or start >= stop:
            return []
        picks = self.named_values(start, stop, prefixes, allowed)
        if picks:
            return picks
        words = self.words[start:stop]
        seen = seen | {start}
        if words[1:] == [".", "clone", "(", ")"]:
            words = words[:1]
        if len(words) == 1 and re.fullmatch(r"[A-Za-z_]\w*", words[0]):
            name = words[0]
            scope = self.scopes[start]
            for i in range(start - 1, -1, -1):
                if self.scopes[i] != scope[:len(self.scopes[i])]:
                    continue
                j = i + 1 if self.words[i] == "let" else i
                if self.words[j] == "mut":
                    j += 1
                if self.words[j] != name:
                    continue
                j += 1
                if self.words[j:j + 1] == [":"] and self.words[i] == "let":
                    while self.words[j] not in {"=", ";"}:
                        j += 1
                if self.words[j:j + 1] != ["="]:
                    continue
                a, b = self.split(j + 1, start, ";")[0]
                return self.resolve(a, b, prefixes, allowed, seen)
            return self.containing_value(name, start, prefixes, allowed)
        if len(words) >= 3 and words[1] == "(":
            name = words[0]
            for i in range(len(self.words) - 3):
                if self.words[i:i + 3] != ["fn", name, "("]:
                    continue
                j = self.ends[i + 2] + 1
                if self.words[j:j + 3] not in (["->", "Severity", "{"], ["->", "EventKind", "{"]):
                    continue
                return self.resolve(j + 3, self.ends[j + 2], prefixes, allowed, seen)
        return []

    def scan(self, kinds, realm):
        event_aliases = self.aliases("EventKind")
        severity_aliases = self.aliases("Severity")
        test = list(self.cfg_test_ranges())
        for i in range(1, len(self.words) - 4):
            method = self.words[i - 1:i + 4] == [".", "events", ".", "push", "("]
            qualified = self.words[i:i + 4] == ["EventSink", "::", "push", "("]
            if not (method or qualified):
                continue
            if any(first <= i <= last for first, last in test):
                continue
            args = self.split(i + 4, self.ends[i + 3], ",")
            if qualified:
                args = args[1:]  # Explicit receiver.
            if len(args) != 4:
                self.fail(i, "expected four EventSink::push arguments (excluding receiver)")
            severity = self.resolve(*args[2], severity_aliases, LEVELS)
            events = self.resolve(*args[3], event_aliases, kinds)
            trace = any(self.words[j] == "Trace" for j in severity)
            linked = False
            if not severity and self.path.as_posix().endswith("/realm/live.rs"):
                # Live realm raises pass the realm's severity helper through a local.
                prefix = ["let", "sev", "=", "super", "::", "chronicle", "::", "severity", "("]
                linked = self.words[args[2][0]:args[2][1]] == ["sev"] and any(
                    self.words[j:j + len(prefix)] == prefix for j in range(i)
                )
            if not severity and self.path.as_posix().endswith("/setup.rs"):
                # Initial realm history uses the same helper through a tuple converter.
                prefix = ["crate", "::", "realm", "::", "chronicle", "::", "to_events", "("]
                linked = (
                    self.words[args[2][0]:args[2][1]] == ["sev"]
                    and self.words[args[3][0]:args[3][1]] == ["kind"]
                    and any(self.words[j:j + len(prefix)] == prefix for j in range(i))
                )
                if linked:
                    start, stop = realm.function_body("to_events")
                    converter = realm.words[start:stop]
                    if not any(converter[j:j + 4] == ["severity", "(", "&", "e"]
                               for j in range(len(converter))):
                        self.fail(i, "realm tuple converter no longer calls severity")
                    event_sites = realm.named_values(start, stop, realm.aliases("EventKind"), kinds)
                    if not event_sites:
                        self.fail(i, "realm tuple converter has no resolved EventKind")
                    events = [realm.words[j] for j in event_sites]
            if linked:
                start, stop = realm.function_body("severity")
                levels = realm.named_values(start, stop, realm.aliases("Severity"), LEVELS)
                if not levels:
                    self.fail(i, "realm severity helper has no resolved Severity")
                trace = any(realm.words[j] == "Trace" for j in levels)
            if not severity and not linked:
                a, b = args[2]
                self.fail(i, f"unresolved severity: {' '.join(self.words[a:b])}")
            if not events:
                a, b = args[3]
                self.fail(i, f"unresolved kind: {' '.join(self.words[a:b])}")
            for site in events:
                name = self.words[site] if isinstance(site, int) else site
                yield name, trace


def check_coverage(sites, reserved):
    missing = sorted(name for name, refs in sites.items() if not refs and name not in reserved)
    raised = sorted(name for name in reserved & sites.keys() if sites[name])
    unknown = sorted(reserved - sites.keys())
    problems = []
    if missing:
        problems.append("no production raise and not reserved: " + ", ".join(missing))
    if raised:
        problems.append("reserved kind is raised: " + ", ".join(raised))
    if unknown:
        problems.append("reserved kind missing from EventKind: " + ", ".join(unknown))
    if problems:
        raise ValueError("; ".join(problems))


def collect(root):
    events = SOURCE / "events.rs"
    definition = RustSource(events, (root / events).read_text(encoding="utf-8"))
    sites = {name: set() for name in definition.enum("EventKind")}
    # The current live delivery point is World.events.push in hf-sim. Do not count tests,
    # presentation matches, generated string tables, deserialization, or replayed chronicle rows.
    realm_path = SOURCE / "realm/chronicle.rs"
    realm = RustSource(realm_path, (root / realm_path).read_text(encoding="utf-8"))
    for file in sorted((root / SOURCE).rglob("*.rs")):
        text = file.read_text(encoding="utf-8")
        if ("events" not in text and "EventSink" not in text) or "push" not in text:
            continue
        path = file.relative_to(root)
        for kind, trace in RustSource(path, text).scan(sites.keys(), realm):
            sites[kind].add((path.relative_to(SOURCE).as_posix(), trace))
    check_coverage(sites, RESERVED)
    return sites


def render(sites):
    ticks = chr(96)
    rows = [
        "# Flight Recorder event inventory",
        "",
        "<!-- Generated by tools/docs/event_inventory.py. Do not edit by hand. -->",
        "",
        "Scope: production simulation raises through the event sink, not recorder output",
        "coverage. Source files are relative to the simulation source directory.",
        "Source line numbers and changes in formatting do not affect this inventory.",
        "**Ever Trace** means at least one source raise can be Trace; it is not a frequency.",
        "Tests, read-side matches, and reconstructed history rows are excluded.",
        "The reserved legacy kind CaveIn remains readable but is never raised; live roof",
        "collapses use Collapse. This table does not assign recorder lanes.",
        "",
        "| Kind | Raising files | Ever Trace | Status |",
        "| --- | --- | --- | --- |",
    ]
    for kind, refs in sites.items():
        paths = ", ".join(
            f"{ticks}{path}{ticks}" for path in sorted({path for path, _ in refs})
        ) or "—"
        trace = "yes" if any(trace_at_file for _, trace_at_file in refs) else "no"
        status = "reserved" if kind in RESERVED else "raised"
        rows.append(f"| {ticks}{kind}{ticks} | {paths} | {trace} | {status} |")
    return "\n".join(rows) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="validate coverage and generated table")
    args = parser.parse_args()
    try:
        sites = collect(ROOT)
        expected = render(sites)
        output = ROOT / OUTPUT
        if args.check:
            if output.read_text(encoding="utf-8") != expected:
                raise ValueError(f"{OUTPUT} is stale; run python3 -I tools/docs/event_inventory.py")
        else:
            output.write_text(expected, encoding="utf-8", newline="\n")
    except (OSError, ValueError) as error:
        print(f"event inventory: {error}", file=sys.stderr)
        return 1
    print(f"event inventory: {len(sites)} kinds, {len(RESERVED)} reserved")
    return 0


if __name__ == "__main__":
    sys.exit(main())
