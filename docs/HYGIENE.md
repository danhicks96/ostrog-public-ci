# What the hygiene check enforces

The `hygiene` check (`.github/workflows/hygiene.yml`, scanner `tools/hygiene/scan_identifiers.py`)
is the repository's main protection. It runs on every pull request, docs-only ones included, and
runs again when the title, description or base is edited. A failure names the rule and the line,
never the matched text. Issues get the text rules from `issue-hygiene.yml`.

| Where | What fails |
|---|---|
| Added file lines | email addresses, IP addresses, home paths, dynamic-DNS hosts, SSH logins, tokens; the owner's personal name (say "the maintainer"; `NOTICE` and `LICENSE-ASSETS` are exempt); the private repository's name (links to the public development repository are fine); "the box" (name the role, such as "the build server"; GDScript/scene files are exempt); AI tool and vendor names |
| PR title and description, issue title and body | all of the above, plus a "Generated with ..." footer, an attribution HTML comment, a "Requested by" line, project-thread or session links |
| Commit messages in the PR | AI or co-author trailers (`Co-Authored-By`, session trailers), and all of the text rules |
| Commit author and committer | an email that is not a noreply or example address; a name that is the owner's or an AI tool's (use the neutral identity "Ostrog CI") |
| Head branch name | a prefix naming an AI tool (`claude/`, `copilot/`, `codex/`, `gemini/`); use a neutral name such as `fix/<topic>` |

There are no inline suppression markers. The owner's name is matched by salted hash of whole
words, so no real name is stored in the scanner. Guard tests are `tools/tests/hygiene_rules_guard_test.py`
and `tools/tests/public_boundary_guard_test.py`.

To require it: Settings, Rules (or Branch protection), `main`, require status check **`hygiene`**
(see REPO-SETTINGS.md). Turn that on only after open pull requests' titles and descriptions are clean,
or it blocks them.

## Commit attribution

Use an account-bound GitHub noreply address verified in account settings, or a
designated neutral lane address under the reserved .invalid domain. A fabricated
username at the GitHub noreply domain can credit a different account. The known
colliding address and tool names are blocked in author and committer metadata,
including on merge commits. Both author and committer email are checked on every incoming commit, including merges; diagnostics never print the address. The landed check is an alert, not a substitute for a pre-merge check. Verify the effective identity before committing with
git var GIT_AUTHOR_IDENT and git var GIT_COMMITTER_IDENT. Do not post the output.

Require the separate `commit-attribution` check alongside `hygiene` during rollout.
A previously green hygiene run alone is not sufficient.

The push audit flags the known address, tool identities, and attribution
trailers in landed commits. It does not stop a push or change history. Inspect
the squash message before merging and use the private noreply setting for web merges.
