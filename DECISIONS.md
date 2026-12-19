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

## D-0002 — Use the real Go env variable name in the env tests (reviewer finding #1)

Question: the mechanism test `an_env_map_replaces_the_environment_for_the_duration_of_a_load`
cites `PICOCLAW_AGENT_MAX_TOKENS` as "a name Go really binds … not an invented one", but the
reviewer measured that string appears nowhere in picoclaw at f2ba0c7524, and called this
"the only one I'd want corrected in the merge" (finding #1 of the five on PR #39). What goes
in its place?

State measured before the decision:

- `git grep -F PICOCLAW_AGENT_MAX_TOKENS` at picoclaw f2ba0c7524: no hits. The test passes
  with either name — the crate reads no environment yet — so the comment is the only thing
  the reader can trust, and it inverts the claim it makes.
- `git grep -F PICOCLAW_AGENTS_DEFAULTS_MAX_TOKENS` at the same commit hits
  `pkg/config/config.go:432` "MaxTokens int `json:\"max_tokens\" env:\"PICOCLAW_AGENTS_DEFAULTS_MAX_TOKENS\"`"
  — the agent `max_tokens` field, the exact name the comment meant to point at.
- The invented name occurs exactly twice in the tree, both in
  `crates/crab-config/tests/conformance.rs`: the probe literal in the mechanism test and the
  key literal in `env_on_an_op_that_reads_no_environment_is_refused`.

Options:

1. Replace both literals with `PICOCLAW_AGENTS_DEFAULTS_MAX_TOKENS` and name the source in
   the comment.
2. Leave the name and defer to the binding PR. Refused: the reviewer warned "the binding PR
   will grep this file for the name", so an invented name left here is a trap for exactly
   that unit, and the re-review this push spends would meet the same finding again.
3. Drop the "a name Go really binds" claim and use a neutral placeholder. Refused: it
   changes the test's meaning to fit the bug — the test exists to document the shape of a
   real binding (rule 6: the surrounding code's intent is the real name).

Chose: option 1.

Why the tie-break selected it: fewest characters changed with the meaning made true rather
than weakened (rules 3 and 4 — refuse a claim the source does not carry, touch the least);
reversible by `git revert` (rule 5); no behaviour change — the suite is re-run after this
commit and the conformance verdict is unchanged at 219 of 219, because the crate reads no
environment yet either way.

Scope note: the reviewer's findings #2 (`with_env`'s saved set and remove set differ in
size, so a non-`PICOCLAW_`-prefixed key would be destroyed rather than handed back) and #3
(restore is skipped when the graded closure panics) are real hardening items, but the
reviewer scoped them as not blocking and explicitly limited the merge-time correction to
#1. They stay open for the binding PR; they are recorded on the hand-off page and in the
pull request body rather than folded in here, under the same fewest-files rule.

Checkpoint: 659e2e5e9c2e24430de4e7ec4789cf944ce76987

Decision: D-0002