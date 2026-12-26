---
name: merge
description: >-
  Merge a requested change in the Sky Shield repository. Invoke only when the
  user explicitly requests merging, such as choosing Merge Change or invoking
  this skill by name. Do not invoke for review, preparation, passing checks, or
  skill installation alone.
disable-model-invocation: true
metadata:
  delta-action: land
---

# Merge a Sky Shield change

Run this workflow only for an explicit user request to merge. That request is
the authorization to carry out the merge; do not ask the user to confirm the
same request again. Stop only for a genuine blocker, a required user decision,
or a permission gate that applies to an additional action beyond the requested
merge.

## Preflight

1. Confirm the repository is `NicomUA/neboshchyt`, inspect the current branch,
   working tree, remotes, and requested change. The destination is `main`.
   Check GitHub's current default branch, merge methods, and applicable branch
   protection or ruleset requirements; do not assume reviews or protections
   that are not configured.
2. Preserve all unrelated and uncommitted work. Do not reset, discard, amend,
   or commit changes that are not part of the requested change. If local
   changes cannot be safely separated from the requested change, stop and ask
   how to proceed.
3. Use a pull request for the requested change. If one does not exist, prepare
   and publish a branch and open a PR targeting `main`, using the authenticated
   GitHub CLI (`gh`) when available. Keep the PR description accurate and
   based on information supplied by the user or present in the change; do not
   invent human-authored rationale or contribution attestations.
4. Check applicable contribution requirements and repository guidance before
   proceeding. Ask for human-authored submission text if a policy or template
   specifically requires it; human approval of generated text is not a
   substitute. Complete any first-contribution or conditional requirements
   only when they apply. The current repository templates do not impose a
   general changelog, CLA, or DCO requirement; recheck current policy and PR
   templates when executing.

## Prepare and verify

1. Review the exact diff and PR base/head. Ensure generated or unrelated files
   are not included. Do not change package IDs or native release metadata
   without explicit user scope.
2. Run relevant local checks from the repository root, proportionate to the
   change:
   - `cargo fmt --all -- --check`
   - `cargo test --workspace --locked --exclude skyshield-game-android`
   - For Android host tests when relevant:
     `cargo test --locked --features test-support -p skyshield-game-android`
   These invocations are defined in `.github/workflows/test.yml`. The workflow
   also runs the Android native build and Java unit tests for pull requests,
   and an iOS Rust cross-check; use the actual PR checks as the source of truth
   for those platform validations.
3. Before merging, verify that every check required by the current repository
   rules has completed successfully for the latest PR head. Use GitHub's PR
   status/check information (for example, `gh pr checks <number>`); confirm
   the head SHA matches the revision being merged. Pending, failing, missing,
   stale, or unverifiable required checks are blockers. Do not infer success
   from starting checks, a partial green result, or an earlier revision.
4. Confirm any required review or discussion conditions from current GitHub
   rules and repository policy. Do not bypass a requirement or treat CI
   support as proof that a rule is enforced.

## Conflicts and merge

- Resolve conflicts automatically only when the intended result is clear from
  the change and surrounding code. Preserve unrelated work and re-run relevant
  checks on the resolved result. If intent is ambiguous, resolution risks
  unrelated changes, or checks fail, stop and ask the user.
- Use GitHub's **squash merge** for the PR, since it is the configured
  repository merge method. Before the operation, ensure the PR still targets
  `main`, the checked head is unchanged, all required checks passed, and
  applicable review/ruleset requirements are satisfied.
- Do not merge directly to `main`, force-push, bypass protections, or use a
  different merge method. Stop if GitHub disallows the configured method or
  the destination has advanced in a way that makes the checked result stale.

## Confirm completion

After merging, verify GitHub reports the PR as merged into `main`, record the
merge commit or resulting base revision, and confirm the destination contains
the merged change. If any blocker prevents the merge, leave it unmerged and
report the specific blocker; do not describe branch preparation or running
checks as a successful merge.
