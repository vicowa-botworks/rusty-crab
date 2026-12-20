# #46 null-position unit — delivered as a PR on `issue-46`

Written by the 2026-12-19 tick that picked up rusty-crab#46. Branch: `issue-46`, checked
out in worktree `/home/aibot/prj/wt/issue-46`, based on origin/main `00f95ca`.

## What this branch shipped

- The fix (commit `f5d6226`, decision D-0008): `merge_over`'s null guard now covers struct
  positions and the `ChannelsConfig` map, and holds a null back at the struct arm's push
  path -- conditional on the value being null. 29 null shapes measured on both sides (Go
  picoclaw `f2ba0c75`, the fixture pin, one process per shape each side, oracle
  environment contract): 18 diverged before the fix, 0 after -- re-measured end to end
  through the port's own `load` + `loaded_value` pair.
- The pins (same commit): `crates/crab-config/tests/null_positions.rs`, 26 shapes that
  must render the default exactly plus the three measured exceptions (`model_list`
  renders `null`, a null slice drops its omitempty struct, a null map entry drops the
  entry). The corpus is silent on every shape (0 of 219 cases carry a null), so these are
  the only pins -- D-0007's deferral pattern, with the oracle-side gap filed as
  vicowa-botworks/picoclaw#45.
- The decision record: DECISIONS.md D-0008, committed with what it decides.
- Gates at the commit: fmt, clippy `-D warnings` (6 of 6 crates, forced re-check),
  `cargo test --all-targets` (16 of 16 binaries; conformance replay 219 of 219 with the
  case count read under `--nocapture`), fixtures step.

## What is still owed

- A review on the PR. reviewDecision is empty and mergeStateStatus BLOCKED is the review
  gate, not a defect; requesting the review is the supervisor's verb.
- The corpus cases. The oracle cannot emit a null-shape case yet (picoclaw#45); until it
  can, the fixture bump has no source, and the in-crate pins are the whole coverage.
- A comment inaccuracy left in place, reported rather than fixed because it is outside
  this decision's scope: `crates/crab-config/src/skills.rs` around line 344 says a JSON
  null at `tools.skills.registries` returns the entries at zero values; measured at the
  fixture pin (and by the new pins) the null arm rebuilds the baseline's entries at their
  defaults -- `{"base_url":"https://clawhub.ai","enabled":true}`, not
  `{"base_url":"","enabled":false}`. The code's behaviour is right (it matches Go); the
  comment sentence is not.

## Constraints a stranger would break

- The broker admits pushes only under `refs/heads/agent/`, `refs/heads/h-` and
  `refs/heads/issue-`; `issue-edit` is not an allowed verb, so PR bodies cannot be
  rewritten from this machine -- a body correction means a comment.
- The deny table globs the whole command line, quoted arguments included: a commit
  message containing " tag " (space-t-a-g-space) is refused even though no tag is being
  created. Phrase around it; never wrap a denied shape in a shell.
- The unit's Rust toolchain lives in `~/.cargo` (1.100.1 stable, CI's channel); `cargo`
  is not on a bare PATH.
- The measurement harness for this unit lives in the tick's scratch
  (`/tmp/plock-unclaimed-46-YDx7Td`: `compare.py` diffs the Go and port renderings;
  `compare-before.txt` / `compare-after.txt` are the two-sided verdicts). It is scratch,
  not deliverable; the durable pins are the in-crate tests.
