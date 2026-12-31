# issue-53 — document objects at defaults-nil struct positions materialise Go's allocation

Written by the 2026-12-24 delivery tick on `issue-53`, worktree
`/home/aibot/prj/wt/issue-53`, based on origin/main `8399dbf` (the merge of PR #54).
A first tick on this branch committed the work (checkpoint `021353a`, feature
`286c61b` with D-0017) and pushed the branch, and was killed before opening a
pull request; this tick reconciled that state, re-verified the committed work by
direct measurement rather than on faith, and delivered.

## What this branch shipped

- `crates/crab-config/src/zerofill.rs` (commit `286c61b`, decision D-0017): a
  pointer-struct arm in the zero-fill walk. A document object at a struct
  position the defaults document leaves nil (absent or null) is adopted against
  that struct's own schema by the existing `adopt` — the same rebuild a map
  entry gets — so `agents.defaults.routing:{}` loads
  `{"enabled":false,"light_model":"","threshold":0}` instead of `{}`, on the
  load side and on the save side alike. The owned element names stay excluded;
  the rule is keyed on the defaults document, not a hand-kept pointer list.
- `crates/crab-config/src/lib.rs`: `load` threads a `defaults_base` clone of
  the pre-merge defaults tree into `zero_fill`, the same way it takes
  `baseline_registries`.
- The pins: `crates/crab-config/tests/pointer_struct_positions.rs` — six tests
  over the eight measured shapes (t1–t8 in D-0017), the issue's own shape byte
  for byte, plus the save side, the refusal control, and the SecureString
  exclusion control. The corpus grades none of these positions (zero routing
  hits in `config_load_save.json`, and the oracle cannot emit the shape today),
  so the pins are the only statement of the behaviour until the fixture carries
  it — D-0007's deferral pattern.
- D-0017 in DECISIONS.md, committed with what it decides, checkpointed before
  (`021353a`), carrying the measured state and the option analysis.
- picoclaw#47 (filed by the first tick, verified OPEN by this one): the
  oracle-side case family that would let the fixture grade the shapes end to
  end.
- The `zerofill.rs` and `zerofill_entries.rs` doc updates: s9 is no longer
  "out of scope" — the pointer-struct section records the rule, the
  six-position enumeration, and why the rule is safe.

## What the delivery tick re-measured, not taken on faith

- State reconciled first: `HEAD == origin/issue-53` (`286c61b`, the feature
  commit already pushed), no open PR for the branch in any state, issue #53
  OPEN, picoclaw#47 OPEN. The first tick's work was committed and pushed but
  undelivered as a PR.
- The six-position enumeration re-derived independently from `defaults.json`
  and `schema.json` (scratch script `enumerate.py`, struct-only descent
  mirroring the walk): exactly six struct positions absent from the defaults
  document — `agents.defaults.routing` [RoutingConfig], `agents.dispatch`
  [DispatchConfig], and four `SecureString` positions — and zero null struct
  positions. The walk excludes the four owned names; the two pointers are the
  arm's.
- The pins proven red then green on this tree: with the pointer-struct arm's
  guard disabled (`false &&`, backup taken first and restored by `cp`), the
  four materialise pins fail and the two refusal/exclusion controls pass —
  the pins measure the arm, not the suite. Restored, all six pass and
  `git status --porcelain` is empty.
- Gates on the final tree, each read under cargo's own exit code: fmt 0,
  clippy `-D warnings` 0 (6 of 6 crates, forced re-check, the CI crate-count
  rule), `cargo test --all-targets` 0 (18 suites, 312 passed, 0 failed,
  1 ignored — the pre-existing crab-memory umask child-process test, not a
  conformance case), fixtures step 0 (6 files, schema and case_count
  asserted). Replay under `--nocapture`: 219 of 219 cases match Go byte for
  byte at `f2ba0c75`, no case listed as unported.

## What is still owed

- A review on this PR. Requesting it is the supervisor's verb; the unit does
  not ask.
- picoclaw#47, the oracle case family. Until it lands, the in-crate pins grade
  the shapes alone; the fixture bump is a separate act (one corpus change at a
  time, per rusty-crab#32's precedent).
- The corpus-side grading of the save shape (t5): the pins grade it in-crate
  only, for the same reason.

## Constraints a stranger would break

- The broker admits pushes only under `refs/heads/agent/`, `refs/heads/h-` and
  `refs/heads/issue-`; pushes go through `abox push`, not `git push` (no git
  credentials on this machine), and PR bodies cannot be rewritten — a
  correction is a comment (`abox pr-comment`).
- The unit's Rust toolchain lives in `~/.cargo/bin`; `cargo` is not on a bare
  PATH.
- This tick's probes are scratch, not deliverable:
  `/tmp/plock-unclaimed-53-nCKDGK/` holds `enumerate.py` (the
  six-position re-derivation), `zerofill.rs.bak` (the mutation-check backup,
  restored), and the gate logs. The durable record is D-0017, the walk, the
  pins, and the module docs.

## Correction (a later unit, issue-53-record branch)

The six-position enumeration above -- and the two "six-position enumeration" bullets under
"What this branch shipped" -- is discredited; do not re-derive from it. The struct-only descent
conflated *walk reachability* with *schema positions*: it finds exactly six because it
never enters list entries, which is why it missed the 30 `model_list[*].streaming`
positions and the two `tools.skills.registries[*].auth_token` positions. The full
enumeration the issue requires -- every struct position against the defaults document,
list positions expanded across all default entries in whichever form the defaults carry
them (the dict-form `registries` defaults included; `schema_dump.go:243-252` documents
the dict form as the slice's serialization) -- finds **38** absent struct positions: the
two pointers, six `SecureString`s, and 30 `model_list[*].streaming`. The arm's firing set
is still exactly the two pointers: the `SecureString` positions are owned and refused
before the walk runs, and the walk does not descend into `model_list` or `registries`
entries (owned element names). The corrected record lives in D-0017's correction
paragraph, the `zerofill.rs` module doc, and the `pointer_struct_positions.rs` header
(commit `81931c9` and its follow-up on `issue-53-record`). The `enumerate.py` referenced
above is scratch and implements the flawed six-finding descent; the corrected derivation
is in this unit's scratch (`enum53b.py`), not the tree.
