# issue-50 — document-added entries materialise Go's zero fields

Written by the 2026-12-24 delivery tick on `issue-50`, worktree
`/home/aibot/prj/wt/issue-50`, based on origin/main `407b058`. A first tick on this
branch committed the work (checkpoint `5abb074`, feature `219e274`) and was killed
before pushing; this tick reconciled that state, re-verified it by measurement,
finished the delivery, and filed the issue the first tick's commit claimed but had
not created.

## What this branch shipped

- `crates/crab-config/src/zerofill.rs` (commit `219e274`, decision D-0015): a
  schema-driven zero-fill walk, wired in `load` after `apply_dm_scope` -- the last
  stage that edits the document -- so the loaded value and a save of it carry the
  same entry. It adopts every document-added map entry and slice item at the
  in-scope positions against the schema dump, filling what the document left
  unstated in declaration order, and skips the four element types another path owns
  (`Channel`, `SkillRegistryConfig`, `ModelConfig`, `SecureString`) by the Go type
  name the dump carries.
- The pins: `crates/crab-config/tests/zerofill_entries.rs` -- six tests over the
  twelve measured shapes, the issue's own shape byte for byte
  (`{"enabled":false,"command":"c"}`). The corpus grades none of these positions
  (no case adds an entry there), so the pins are the only statement of the
  behaviour until an oracle family exists -- D-0007's deferral pattern.
- D-0015 in DECISIONS.md, committed with what it decides, checkpointed before
  (`5abb074`), carrying the twelve-shape measurement table.
- Issue #53 filed (this tick): the struct-position class (`agents.defaults.routing:
  {}`) that D-0015 scoped out and the first tick's commit message claimed but had
  not filed. Both sides measured before filing; the issue carries the two candidate
  fix routes and why neither is measured to completion.
- This tick's correction commit: the module doc's first measurement table
  contradicted D-0015's committed measurement -- its s1 row claimed
  `args:[]`/`env:{}`/`headers:{}` render (they carry omitempty and drop at zero)
  and its s3/s4/s10-s12 rows described shapes that were not the final set. The
  table is replaced cell for cell with a re-measurement at `f2ba0c75`; all twelve
  shapes reproduce D-0015's recorded table exactly.

## What the delivery tick re-measured, not taken on faith

- State reconciled first: the branch was two commits ahead of origin/main, the
  remote carried no `issue-50` ref, and no PR existed -- the first tick's work was
  committed and undelivered.
- Both sides of the issue's shape and of s9, one process per shape, environment
  pinned the way `cmd/oracle` pins it (`HOME=/home/oracle`, every `PICOCLAW_*`
  cleared), Go at `f2ba0c75` through a probe module that `replace`s onto a clean
  `git archive` tree of the pin: s1 Go `{"s1":{"enabled":false,"command":"c"}}` =
  port; s9 Go `{"enabled":false,"light_model":"","threshold":0}` vs port `{}` --
  the filed gap.
- The pins proven red then green on this tree: with the walk's call commented out
  all six tests fail; restored, all six pass and the tree is clean again.
- Gates on the final tree, each read under its own exit code: fmt 0, clippy
  `-D warnings` 0 (6 of 6 crates, forced re-check), `cargo test --all-targets` 0
  (all suites, replay 219 of 219 at `f2ba0c75` read under `--nocapture`), fixtures
  step 0 (6 files, schema and case_count asserted, 219 config cases).

## What is still owed

- A review on this PR. Requesting it is the supervisor's verb; the unit does not
  ask.
- Issue #53, the struct-position class. Not this unit's scope: D-0015 scoped it
  out, and the fix needs pointer-ness the schema dump does not carry.
- The corpus family for document-added entries. The oracle's curated families do
  not emit a case that adds an entry, so the in-crate pins grade alone. Neither
  #50 nor D-0015 commits a picoclaw tracker for it; by the #44/#45/#46 precedent
  the tracker is filed when a unit actually sets out to grade the shapes through
  the fixture. Deliberately left, recorded here so it is not silent.
- The struct-position pin stays deliberately unpinned: `zerofill_entries.rs`
  records why ("the pin would only cement the divergence"). When #53 is fixed, the
  pin lands with the fix.

## Constraints a stranger would break

- The broker admits pushes only under `refs/heads/agent/`, `refs/heads/h-` and
  `refs/heads/issue-`; pushes go through `abox push`, not `git push` (no git
  credentials on this machine), and PR bodies cannot be rewritten -- a correction
  is a comment.
- The unit's Rust toolchain lives in `~/.cargo` (1.100.1); `cargo` is not on a
  bare PATH.
- Go probes against the pinned picoclaw: the checkout's go directive is 1.26.9
  while the system toolchain is 1.26.8 -- a probe module declaring `go 1.26.9`
  builds with `GOPROXY=off` because the 1.26.9 toolchain is in the module cache
  (`~/go/pkg/mod/golang.org/toolchain@v0.0.1-go1.26.9.linux-amd64`); no go-directive
  surgery needed. Build with `-tags goolm,stdjson` as the oracle's usage line says.
- `pkg/config` at `f2ba0c75` is byte-identical to the fork head (diff empty); the
  fixture's pin measures current Go.
- This tick's probes are scratch, not deliverable:
  `/tmp/plock-unclaimed-50-quWBRW/` holds `go-s9-probe/` (the twelve-shape Go
  measurements), `port-s9-probe/` (the port-side load measurements) and
  `struct-position-issue.md` (issue #53's body). The durable record is D-0015,
  the walk, the pins, and the corrected module doc.
