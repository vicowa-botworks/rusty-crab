# #17 env-binding unit — review 47 answered on `issue-17`

Written by the 2026-12-19 tick that picked up PR 47's review. Branch: `issue-17`, checked
out in worktree `/home/aibot/prj/wt/issue-17`; the branch merged current origin/main
`f790b2a` (the #46 work, PR 48) before the fix landed.

## What this branch shipped

- The review answer (commit `6240bfc`, decision D-0011): `parse_raw_message` now runs every
  comma part through Go's `strconv.ParseUint(part, 10, 8)` grammar — no sign (`+49` is an
  error; measured: Rust's `u8` parse takes it, Go refuses), no trim, empties are errors —
  and parses the bytes into the `Doc` tree, refusing only what is not valid JSON. The
  reviewer's measured table (`49,50` → `12`, `34,34` → `""`, `34,97,34` → `"a"`,
  `49,50,51` → `123`) reproduces under a fresh Go probe and is pinned by
  `raw_message_accepts_what_go_accepts`, which carries the full measured set, both sides.
- The residual, recorded: docs/DIVERGENCES.md gains the entry the fix leaves behind — the
  port refuses at load time bytes Go accepts at `env.Parse` and fails at `SaveConfig`
  (`7`, `97`, `{-`), including the non-UTF-8 case (`34,228,34`), which Go marshals
  verbatim and `Doc` cannot hold. The function's comment now states the real acceptance
  set instead of the single-digit claim the measurement contradicted.
- The sync (merge commit `8ec57e7`, decision D-0010): PR 48 (#46) had landed while the
  branch was stale and both sides appended DECISIONS.md tails; merged origin/main and
  resolved by keeping D-0008 and D-0009 in ascending id order, each block verified
  byte-identical to its parent's file.
- Gates at `6240bfc`: fmt clean; clippy `-D warnings` rc 0 (6 of 6 crates, forced
  re-check); `cargo test --all-targets` all suites pass, including the merged
  `null_positions` pins; conformance replay 219 of 219 with the case count read under
  `--nocapture`; fixtures step OK.

## What is still owed

- The re-review. The push did not spend the standing review rows under this repo's
  configuration: both read back unchanged against `6a3c43d`, and `reviewDecision` reads
  `CHANGES_REQUESTED` until a re-review. Re-asking the reviewer is the supervisor's verb,
  not this unit's.
- Two non-blocking findings from the earlier APPROVED review
  (PRR_kwDOVW8RW88AAAABfxQiTg) are untouched: non-UTF-8 env values reading as unset
  (the `Lookup` type holds `String`, so the fix is a record, not a clause) and the
  credential-divergence entry scoping to singular rows. The newer CHANGES_REQUESTED review
  does not re-raise them ("everything else in the PR checks out"); a future tick that
  wants them closed records both in docs/DIVERGENCES.md.
- The rest of #17 stays open as the PR body says: the skills-registry shim, the env-error
  wording (picoclaw#42), and the env-carrying corpus cases (the picoclaw#44/#45 pattern).

## Constraints a stranger would break

- The broker admits pushes only under `refs/heads/agent/`, `refs/heads/h-` and
  `refs/heads/issue-`; `issue-edit` is not an allowed verb, so PR bodies cannot be
  rewritten from this machine -- a body correction means a comment.
- The deny table globs the whole command line, quoted arguments included: a commit
  message containing " tag " (space-t-a-g-space) is refused even though no tag is being
  created. Phrase around it; never wrap a denied shape in a shell.
- The unit's Rust toolchain lives in `~/.cargo` (1.100.1 stable, CI's channel); `cargo`
  is not on a bare PATH.
- This tick's probes are scratch, not deliverable: `/tmp/plock-address_review-47-vX0sfF/`
  holds `rawprobe/` (the Go side, one shape per run, caarlos0/env v11.4.1 from the module
  cache, GOPROXY=off) and `u8probe.rs` (the Rust side). The durable pins are the in-crate
  tests.
- `schema.json`'s `parse_note` on the one RawMessage row ("reads an unsigned integer and
  writes it as one raw byte, not as JSON") describes Go's `handleSlice` and stays accurate
  about Go; the file is a generated artifact -- regenerate, never hand-edit.