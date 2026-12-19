# DECISIONS

Product decisions for this repository: one entry per decision, committed in the same commit
as the change it decides, each carrying its `Decision:` trailer in that commit's message.
Ids ascend from the first free number above the union of the current checkout, `HEAD`,
`refs/heads` and `refs/remotes`; this log opens at `D-0001`. Harness work would log under
`factory/DECISIONS.md` with an `H-` id; this repository carries no harness log, so nothing
here uses one. Entries cite by function name, commit sha and CI run id rather than by
`path:line`, because a merge slides every line number in the tree under a citation.

## D-0001 — Merge origin/main into feat/conformance-env-load to clear the inherited CI red

Question: PR #39's only check, the CI `test` job, is red (run 43797278188 at e194f1d,
2026-11-16). What turns it green?

State measured before the decision:

- The red reproduces on the branch: `cargo test -p crab-config --test conformance` at
  e194f1d reports `0 passed, 8 failed` — the eight `*legacy_bindings*` cases, each
  diverging because the Rust side omits the `dispatch.rules` migration section Go emits.
  The two env tests this PR adds pass in the same run.
- The same red existed on `main` at the branch point: CI run 43754481295 at e9445fb
  failed. The PR body already attributed it — "the eight legacy-bindings cases need the
  migration in #35".
- `main` is green now: CI run 49004645620 at 0f90d62 succeeded, after #35 (df86adf,
  "migrate the legacy `bindings` array the way Go does", adding
  `crates/crab-config/src/legacy_bindings.rs`), #36 (be08ad4, counting matched cases in
  the conformance report) and #42 (7926cbe, the factory agent definition).
- The merge is conflict-free: the branch's hunks in `crates/crab-config/tests/conformance.rs`
  (the `Op.env` field, `reject_env_on`, `with_env`, the three dispatch sites and the two
  new tests) and main's hunk (#36's `report.record(case, got)` inside
  `loading_matches_what_go_returned`) do not overlap; git auto-merged the file.

Options:

1. Merge origin/main into the branch and push, so CI re-runs on top of the migration.
2. Rebase the branch onto main. Refused: force-push is denied to this agent and this
   repository's history is merge-based — squash and rebase merges are disabled on the repo,
   and the log carries only merge commits from landed work.
3. Edit the test to skip or tolerate the eight cases. Refused: it weakens the gate, and
   #35 fixes the root cause on main. The harness's own contract cuts the same way —
   `loading_matches_what_go_returned` panics when a case on the deferred list starts
   matching, so the design refuses to hide a case in either direction.
4. Hand the tick back still red, on the ground that mergeStateStatus=UNSTABLE does not
   block the merge. Refused: the tick's deliverable is the green check; main has since gone
   green, so the fix is in this unit's hands, not a person's.

Chose: option 1.

Why the tie-break selected it: nothing in `Cargo.toml` or `Cargo.lock` changes enters the
branch (rule 1 — no dependency is added); the merge introduces no new branch-side content,
only main's (rule 4 — fewest files the branch itself touches); the merge commit is
reversible by `git revert -m 1` (rule 5); and the surrounding code already takes this
option (rule 6) — the repository's own history carries "Merge origin/main into the 219-case
carrier" (2d3207a), and every landed change here arrived through a merge commit.

On pushing into an already-APPROVED pull request: the factory skill's rule against adding
to an APPROVED head is weighed here and overridden by this tick's explicit directive — fix
PR #39's failing checks, "stop once the pull request is open or updated". A stacked
replacement PR would leave #39 red, which is the state the tick exists to end, and the
reviewer's approval is already conditioned in its own text on finding #1 being corrected
in the merge (D-0002 does that). The push spends the approval (hermesvicowa, filed at
e194f1d on 2026-11-16); the review state is read back after the push and the dismissal is
named on the pull request, per the skill's conflict-resolution precedent: "every tick that
clears a conflict on a branch that already has a review pays a re-review, and that is
fine". The supervisor's re-ask path (`factory_request_review`) owns re-requesting.

Verification planned for this commit: the CI job's own four steps run locally —
`cargo fmt --all --check`, `cargo clippy --all-targets --all-features -- -D warnings`,
`cargo test --all-targets`, and the fixture non-empty/versioned check — because this
repository carries no `make verify`; CI is the gate, and the local run measures the same
four steps on the merged tree. Toolchain: rustc/cargo 1.100.1 stable, installed for this
tick because the machine carried no Rust at all; CI uses `dtolnay/rust-toolchain@stable`,
so the local gate matches CI's channel rather than the 1.99.1 container the original PR
body was graded in.

Checkpoint: e93d19d67314eacf7b48babcdbad5d5fa99188f7

Decision: D-0001