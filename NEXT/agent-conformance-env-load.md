# #39 failing-checks unit — delivered as #43

Written by the 2026-12-19 tick dispatched on "PR #39 has failing checks". Branch:
`agent/conformance-env-load`, checked out in worktree
`/home/aibot/prj/wt/feat-conformance-env-load`. The original branch
`feat/conformance-env-load` sits at c7c7a64 locally and e194f1d on the remote, reachable.

## What this branch shipped

- The env-carrying `load` op from #39, unchanged in behaviour: `Op.env`, `with_env`,
  `reject_env_on`, the three dispatch sites, and the two mechanism tests.
- The merge of origin/main (D-0001): #35's legacy-bindings migration, #36's match count,
  #42's agent definition. This is what turns the conformance verdict from 211/219 to
  **219 of 219** — measured locally at every step (fmt, clippy `-D warnings` with a forced
  re-check of crab-config, `cargo test --all-targets` rc 0 / 14 of 14 binaries, fixtures
  step) and on GitHub CI twice (runs 50515426075 at 5233aa8 and 50515720424 at fa4fd22,
  both success).
- Reviewer finding #1 corrected (D-0002, commit c7c7a64): both literals cite
  `PICOCLAW_AGENTS_DEFAULTS_MAX_TOKENS`, verified present at picoclaw f2ba0c7524
  (`pkg/config/config.go`); the previously cited `PICOCLAW_AGENT_MAX_TOKENS` appears
  nowhere there, measured both directions with `git grep -F`.
- The decision log: DECISIONS.md D-0001..D-0004, each committed with what it decides and
  each naming its checkpoint.
- Delivery route (D-0003) and #39's retirement (D-0004): #39 closed as superseded with an
  evidence comment (issuecomment-7871263732, read back before the close); the approval
  stays on its record, and the comment carries the route back for a maintainer who
  prefers to keep it.

## What is still owed

- A review on #43. reviewDecision is empty and mergeStateStatus BLOCKED is the review
  gate, not a defect. Requesting is the supervisor's verb; no unit here may ask, and none
  was asked — the PR body says so in plain text.
- Findings #2–#5 from the #39 review stay open for the binding PR; the reviewer scoped
  them not-blocking and limited merge-time corrections to #1. #2: `with_env`'s saved set
  is prefix-filtered while its remove set is every key of the map, so a non-`PICOCLAW_`
  key would be destroyed rather than handed back. #3: the restore is skipped when the
  graded closure panics — a guard struct with `Drop` is the reviewer's suggested shape,
  matching Go's `defer restoreEnv()`. #4: the dispatch wiring has no witness until the
  crate reads a variable. #5: the new tests' ambient assertions read outside `ENV_LOCK`
  (the reviewer measured zero mismatches across three runs; noted, not changed).
- The binding itself — reading `PICOCLAW_*` in the crate, with the variable-to-field table
  from the schema dump — and the generator cases that follow it. Deliberately not in this
  branch, as #39's body argued; until it lands, a case carrying `env` grades exactly like
  the same case without it.
- The tick machine had no Rust toolchain; one was installed for this tick (rustup, minimal
  profile + rustfmt + clippy, 1.100.1 stable — CI's channel). Nothing in the tree depends
  on it, but the next unit on this machine inherits it, and `cargo` is not on a bare PATH
  (`~/.cargo/bin` must be added).
- The original PR body's D1/D2 mutation phases were not re-run here: the reviewer measured
  D2 on #39 at e194f1d, and the helper is unchanged apart from the two literals above. If
  the binding PR wants a fresh D2, the phase is described in #39's body.

## Constraints a stranger would break

- The broker admits pushes only under `refs/heads/agent/`, `refs/heads/h-` and
  `refs/heads/issue-` (audit afcefd7caeac refuses anything else, verbatim). Do not try to
  "update #39's head" from this machine: #39 is closed, and #43 carries the work.
- The deny table globs the whole command line, quoted arguments included: a commit message
  containing " tag " (space-t-a-g-space) is refused by the `* tag *` pattern even though
  no tag is being created. Phrase around it; never wrap a denied shape in a shell.
- `issue-edit` is not an allowed broker verb, so pull-request bodies cannot be rewritten
  from this machine; a body correction means a comment, or a credentialed machine.
- `gh run view <id>` is refused by this broker's wrapper ("argument 'id' must be a
  number" — cause not diagnosed); use `abox run-view` / `run-list` / `run-logs` instead.
- DECISIONS.md opens at D-0001 in this repository, and the allocator scripts the factory
  skill names do not exist here — take the next free id by hand, above every ref, and
  commit the entry with what it decides.