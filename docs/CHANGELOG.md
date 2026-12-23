# Documentation change log

## 2026-12-23 — Territory terminology

- Previous generic wording: valley, valley-wide, valley-born.
- New wording: territory, territory-wide, born in the territory.
- The home area is not necessarily a valley. Actual landforms keep their names; the generic fallback is territory. This change covers current documentation prose, design notes, reference hand-written sections, and the release-note template.
- The exact public issue titles and milestone labels in BACKLOG.md are records, not terminology instructions. Preserve their identity until a coordinated tracker rename; the surrounding prose uses the new terminology. The explicit historical decision and release records, code identifiers and generated reference sections stay verbatim. The rendered-source and internal-name migrations are separate work; regenerate reference tables from their updated source, rather than editing generated rows here.

### Proposed hygiene check (warning first)

In the existing tools/hygiene check, scan only added lines in current docs and new contributor instructions for case-insensitive whole-word valley/valleys, including hyphenated compounds. Skip fenced or inline code, source-generated blocks, archived records and exact issue-title/milestone metadata. Require the remaining new matches to explain a real landform or a quoted existing label, using a narrow explicit reviewed allowlist; otherwise use territory. Do not flag Stardew Valley, lily of the valley, terrain examples or old public references. Start as a report-only warning until the false-positive set is reviewed, then make new generic misuse a failing check. Do not apply a repository-wide string replacement or change save fields.
