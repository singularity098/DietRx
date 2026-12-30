# CLAUDE.md

A food monitoring app, to check for food safety related to your own medical conditions.

## Git workflow
- Solo project: commit and push directly to `main`. No feature branches or PRs
  unless the owner explicitly asks.
- If the session starts on its own branch (common in Claude Code on the web), don't
  commit to or push that branch. Commit on `main` (or push with `git push origin HEAD:main`).

## Release signing
- The workflow signs the APK with the release key from repository secrets.
  Don't generate or commit a keystore, or change the signing setup, without asking.

## Wording

DietRx gives information, not medical advice: keep that clear wherever it makes a claim, and
don't promise diagnoses. Scores are 1 (no concern) to 10 (very likely to cause trouble).
