# Public repository settings

Use the live ruleset on `main` to establish which checks are required. This page records
the configuration observed on 14 December 2026. It grants no permission to change it.

## Before merging

1. Work through a pull request against `main`. Check the target branch, exact head,
   conflicting work, reviews and [ownership](../.github/CODEOWNERS).
2. Check the active rules from the repository root with
   `gh api repos/{owner}/{repo}/rules/branches/main`. The current ruleset reads
   “Require status checks to pass: `hygiene`, `commit-attribution`, `rust` and `export-structure`.”
   Do **not** require `box-ci`, `digest` or the soaks.
3. Use `gh pr checks NUMBER` to inspect the full run. The [CI workflow](../.github/workflows/ci.yml)
   selects additional validation according to the changed paths. A change to the generated
   reference can trigger the full Rust suites. Recheck after a push or a change to PR text.
4. Confirm the merged commit and its checks on `main`. A workflow run, source merge
   and [published release](RELEASE-HISTORY.md) are distinct records.

## Repository maintenance

Do not supply confidential inputs to public jobs.

Use [Issues](https://github.com/danhicks96/ostrog-public-ci/issues) for tracking and
[the backlog](BACKLOG.md) for work claims. Follow [contribution policy](../CONTRIBUTING.md).
Use [private reporting](../SECURITY.md) for vulnerabilities. Keep Actions permissions
narrow, review third-party actions and protect identity and private inputs according to
[the hygiene rules](HYGIENE.md). See [automated protections](PROTECTIONS.md) for the
workflows in this checkout.
