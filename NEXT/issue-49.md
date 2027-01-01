# #49 env-tracking unit — delivered as a PR on `issue-49`

Written by the 2026-12-23 tick that picked up rusty-crab#49. Branch: `issue-49`, checked
out in worktree `/home/aibot/prj/wt/issue-49`, based on origin/main `d5cdd29`.

## What this branch shipped

- The tracker #49 said was missing (decision D-0012): vicowa-botworks/picoclaw#46,
  "The oracle has no case family that emits env-carrying cases, so the env surface cannot
  be conformance-graded" (OPEN, filed 2026-12-23). It carries the measurement — 0 of 219
  cases carry an `env` map, the harness half landed with rusty-crab#43, the fallback paths
  bind nothing on either side (probed, not assumed: Go returns `DefaultConfig()` before
  `env.Parse` on a missing file and a ≤10-byte document; the port returns early on the same
  two shapes) — and the shapes the family must cover, the ones the divergence entries name.
- The six dangling closure references re-pointed (same commit): the skills-registry entry's
  "then the shim itself under issue #17" — #17 closed with PR #47 — becomes "under issue
  #49", and the five closures that named a family with no tracker (skills-registry, float
  grammar, credential resolver, gateway IP-literal, `PICOCLAW_HOME`) now name picoclaw#46.
- The three review residuals from PR #47 recorded (decision D-0013): the non-UTF-8 lookup
  gap and the float save-side re-rendering as new `docs/DIVERGENCES.md` entries, and the
  plural credential rows as a clause widening the `SecureString` entry's title and both
  bullets. Every claim is measured on both sides: `ff fe` through the port's lookup closure
  (`None`) and through caarlos0/env v11.4.1's `env.Parse` (bound verbatim); `4.10` and
  twenty `57`s through the real `load`/`save` on both sides at d5cdd29.
- The decision records: DECISIONS.md D-0012 and D-0013, each committed with what it
  decides, each checkpointed before.
- Gates at the commit: fmt, clippy `-D warnings` (6 of 6 crates, forced re-check),
  `cargo test --all-targets` (16 of 16 targets), fixtures step (6 files, schema and
  case_count asserted), conformance replay 219 of 219 with the case count read under
  `--nocapture`.

## What is still owed

- The skills-registry shim port itself. #49 sequences it after the family ("Items 1 and 4
  are crab-side and small once item 2 lands"), and the divergence entry's closure now names
  picoclaw#46 as the grading source; the shim stays tracked under #49.
- The env-error wording pass. It waits on picoclaw#42 carrying the Go field name and
  reflect type on each row (caarlos0/env v11.4.1's error names both, and the generated
  table has neither); picoclaw#42 is open with CHANGES_REQUESTED — one false sentence in
  the map bullet, per the review — and merging it is not a unit's move.
- A review on this PR. reviewDecision is empty and mergeStateStatus BLOCKED is the review
  gate, not a defect; requesting the review is the supervisor's verb.
- The fixture bump. When picoclaw#46's family lands, the rusty-crab fixture pin moves in
  its own commit (one corpus change at a time, per rusty-crab#32's precedent).

## Constraints a stranger would break

- The broker admits pushes only under `refs/heads/agent/`, `refs/heads/h-` and
  `refs/heads/issue-`; `issue-edit` is not an allowed verb, so PR bodies cannot be
  rewritten from this machine — a body correction means a comment.
- The deny table globs the whole command line, quoted arguments included: a commit
  message containing " tag " (space-t-a-g-space) is refused even though no tag is being
  created. Phrase around it; never wrap a denied shape in a shell.
- The unit's Rust toolchain lives in `~/.cargo` (1.100.1 stable, CI's channel); `cargo`
  is not on a bare PATH.
- Go probes against caarlos0/env run from a scratch module with `GOPROXY=off` against the
  local module cache (`/home/aibot/go/pkg/mod/github.com/caarlos0/env/v11@v11.4.1/`);
  picoclaw's own checkout needs its go directive lowered in a scratch copy before any
  probe runs.
- This tick's probes are scratch, not deliverable: `/tmp/plock-unclaimed-49-3imvB2/`
  holds `goprobe/` (the RawMessage and non-UTF-8 Go measurements), `rustprobe/` (the
  load/save re-rendering measurement), `utf8probe/` (the lookup measurement) and
  `issue-body.md` (the filed issue's body). The durable record is the two new
  DIVERGENCES entries, the widened clause, and D-0012/D-0013.
## 2026-12-23, later tick on the same branch: the shim port landed (D-0014)

Written by the tick that picked up the unfinished tail of #49 after PR #51 merged
(`e24d22f`). Branch `issue-49`, same worktree. This section supersedes the two
"still owed" bullets above it -- the shim port and the review on PR #51 -- and
carries the rest forward.

- Delivered: `skills::apply_skills_registry_shim`, the port of picoclaw's
  `applySkillsRegistryEnvCompat` (`config.go:1554-1635`), wired at the same stage
  of the load ladder (`config.go:1521`, after `env.Parse`, before `InitChannelList`).
  Thirteen `PICOCLAW_SKILLS_REGISTRIES_*` names, presence-based lookup through the
  same `env::Lookup` the root pass takes, `TrimSpace` on the bool/int rows only,
  parse failures ignored silently, secret rows as opaque text (the credential
  resolver divergence is inherited, not reimplemented), both built-in entries
  force-materialised. The credential bookkeeping mirrors the save side: a non-empty
  binding updates the masked `auth_token` and the `secure_tokens` list together; an
  empty binding drops both, because `unmask_registry_tokens` only writes registries
  that already carry the key. The divergence entry is removed with the code.
- The ordering the old entry recorded (family first, then shim) was re-ordered on
  measurement, not ignored: Go's `DefaultConfig` materialises both registries, so
  the shim is neutral under a cleared environment and the recorded corpus bytes
  already include its effect. Probed 20 shapes one process per shape against
  picoclaw `614f35c7` under the oracle's own environment contract; with the shim
  wired the replay still reads 219 of 219. The family stays deferred to picoclaw#46
  (open, no PR in flight); when it lands it grades these shapes through the fixture,
  with the harness half (rusty-crab#43) already merged. D-0014 carries the table.
- The pins: 20 integration shapes in
  `crates/crab-config/tests/skills_registry_env_compat.rs` (citing the probe's
  s-numbers, environment guarded per file), 9 unit pins in `src/skills.rs` for the
  arms the load path cannot reach (zero-value materialisation, the non-object
  guard). Gates at `68e636a`, each read under its own exit code: fmt 0, clippy
  `-D warnings` all-targets all-features 0, `cargo test --all-targets` 0 (162 unit,
  20 new integration pins, replay green), fixtures step 0 with 219 config cases.
- Still owed, carried forward unchanged: the env-error wording pass (item 3, waits
  on picoclaw#42 -- open, CHANGES_REQUESTED, and merging it is not a unit's move);
  the fixture bump when picoclaw#46's family lands (one corpus change at a time,
  per rusty-crab#32's precedent); a review on the new PR (supervisor's verb).
- The constraints section above still holds. This tick's probes are scratch, not
  deliverable: `/tmp/plock-unclaimed-49-6VB9eI/probe/` holds the Go measurement
  module (`run.sh`, `results/s01..s20`) and the oracle-contract harness. The
  durable record is D-0014, the shim, and the two pin files.

## 2027-01-01, third tick on the same branch: the wording divergence recorded (D-0018)

Written by the tick that picked up the unfinished tail of #49 after PR #56 merged
(`402f43a`). Branch `issue-49`, same worktree, branch 0/0 with origin/main at
start -- both earlier waves' work is merged (PR #51: tracker + residuals; PR #52:
the shim). This section supersedes the second wave's "still owed" bullet on the
wording item's tracking half, and carries the rest forward.

- Delivered: the env parse-refusal wording divergence recorded in
  `docs/DIVERGENCES.md` (decision D-0018) -- #49 item 3 calls it "unreachable and
  untracked"; the position was recorded (D-0009: no fabricated wrapper) but the
  divergence itself had no entry in the file whose own rule requires one. The entry
  carries both wordings with their measured sources (caarlos0/env v11.4.1's
  `ParseError`/`AggregateError` read from the module cache at
  `/home/aibot/go/pkg/mod/github.com/caarlos0/env/v11@v11.4.1/`; the port's
  `apply_root_pass` aggregate, `Error::Env`'s verbatim render, and the
  `root_pass_writes_and_refuses` pin), the reason, the blast radius, and the
  closure condition -- the reason and the closure were corrected after the review
  round recorded below.
- Correction, after the adversarial review round on this branch: the entry first
  claimed the dump's rows carry neither the Go field name nor the reflect type. The
  field-name half was false -- every one of the 214 rows carries `go` (the Go field
  name; D-0005 already listed it; the generator's comment says it is what
  env.Parse's error message names), and the port's `EnvRow` simply does not parse
  it. The type half was sharpened: the `type` column carries the parser's target
  type -- equal to the reflect type's string for the basic kinds, `[]string` and
  `json.RawMessage`, but `Name:underlying` for the three named types (35 rows),
  where Go renders the reflect type (`config.SecureString` and kin), and
  TextUnmarshaler failures render through `newParseError` too. D-0018 carries the
  correction paragraph; the divergence entry is corrected in place. The wording
  pass's blocker is re-derived: not "the names are missing" but "the port does not
  parse the name it has, and for the named-type rows the type it has is not the
  form Go renders."
- Re-measured live before judging what the tick owed (the pages above predate all
  of this):
  - picoclaw#42 (the analyzer, item 3's blocker): OPEN, CHANGES_REQUESTED. The
    blocking finding is one false sentence in picoclaw's `schema_dump.go` map
    bullet -- the telegram-token example conflates "not bound" with "bound but
    masked" -- plus five non-blocking findings. The fix is picoclaw-side code,
    outside this worktree; the directive pins this unit to this directory.
  - picoclaw#46 (the env-carrying family, the fixture-bump blocker): OPEN, no PR
    in flight. picoclaw#47 (the defaults-nil family): OPEN.
  - Shim drift: none. `git diff 614f35c7 f2ba0c7524 -- pkg/config/` is empty --
    the shim's verification point and the fixture pin carry byte-identical
    `pkg/config`; the three commits between them touch `cmd/oracle` only. The
    port's shim wiring sits at the same stage of the pin's load ladder
    (`env.Parse` -> shim -> `InitChannelList`).
- Still owed, carried forward:
  - The wording pass itself (item 3's closing half): waits on the dump carrying the
    reflect type's string for the named-type rows (the field-name half is carried
    today; the port must parse `go`), then the wording pass graded by picoclaw#46's
    family, whose cases must record the error text -- today's fixture schema records
    `error_op_index` and no text. The divergence entry names this closure.
  - The fixture bump when picoclaw#46's family lands (one corpus change at a time,
    per rusty-crab#32's precedent).
  - A review on this PR. Requesting one is the supervisor's verb.
- Gates at the delivery commit, each read under cargo's own exit code: fmt, clippy
  `-D warnings` all-targets all-features, `cargo test --all-targets`, the fixtures
  step, and the replay's case count under `--nocapture` -- see the PR body for the
  numbers. This tick changed no code path: the diff is one DECISIONS entry and one
  DIVERGENCES entry plus this page.
- Constraints a stranger would break: the broker admits pushes only under
  `refs/heads/agent/`, `refs/heads/h-` and `refs/heads/issue-`; `issue-edit` is not
  an allowed verb, so PR bodies cannot be rewritten from this machine -- a body
  correction means a comment. The deny table globs the whole command line, quoted
  arguments included. `cargo` is not on a bare PATH (`~/.cargo/bin`). This repo
  carries no allocator script and no `make verify`: the next free D- id is taken by
  hand, above every ref (`git for-each-ref` union, working file included), and the
  gate is CI's four steps. This tick wrote no probe files: every measurement was
  read inline -- the module cache's `error.go`/`env.go`, `git show`/`git diff`
  against the local picoclaw checkout at the pin -- and nothing was written to
  scratch that the tree does not carry. The durable record
  is D-0018 and the new divergence entry.

## 2027-01-01, fourth tick on the same branch: the review's two wording corrections (D-0018 correction two)

Written by the tick that picked up PR #57's review feedback (hermesvicowa,
CHANGES_REQUESTED filed 2027-01-01T09:35:53Z against head `ce32a0a`). Branch
`issue-49`, same worktree. This section carries the third tick's "still owed"
list forward and records what the review round changed.

- Re-measured live at start (the pages above predate it): PR #57 head `ce32a0a`,
  the review row CHANGES_REQUESTED against that head, zero comments on the PR --
  and the branch carrying one unpushed commit (`c761235`, the row-shape
  correction, landed after the review by a concurrent session under the same bot
  identity). `c761235` corrects the record's row shape but not the review's two
  wording asks; both were re-verified here against the sources before writing.
- Delivered: the two wording corrections, each independently measured before it
  was written (Go 1.26.8, scratch module, `GOPROXY=off` against the pinned module
  cache -- caarlos0/env v11.4.1; the mechanism read from the cache's `error.go`
  and `env.go`):
  - The joining separator is `; `, not `;`: `AggregateError.Error` writes `env:`
    then each error as `" %v;"` with the trailing `;` trimmed, so consecutive
    errors are separated by `"; "`. Measured: one bad var renders
    `env: parse error on field "Port" of type "int": strconv.ParseInt: parsing
    "not-a-number": invalid syntax`; a second bad var renders the two sentences
    joined by `; `.
  - The `env: ` prefix rides on every refusal, a single failure included:
    `doParse` returns the aggregate whenever any field fails.
  D-0018's question gloss and measured bullet are corrected in place and a second
  correction paragraph carries the measurement; the divergence entry's Go bullet
  and blast radius are corrected in place (the old text read as if the prefix and
  the joining only differed with several failures), and its "Recorded" line names
  both correction rounds. The decision itself is unchanged -- the review states
  option 1 stands; these are corrections to the record.
- PR #57 carries a correction comment (posted with the push; bodies cannot be
  rewritten through the broker), which also fulfils the first correction
  paragraph's claim that the PR carries one.
- Still owed, carried forward from the third tick unchanged:
  - The wording pass itself (item 3's closing half): waits on the dump carrying
    the reflect type's string for the named-type rows (the field-name half is
    carried today; the port must parse `go`), then the wording pass graded by
    picoclaw#46's family, whose cases must record the error text -- today's
    fixture schema records `error_op_index` and no text.
  - The fixture bump when picoclaw#46's family lands (one corpus change at a
    time, per rusty-crab#32's precedent).
  - A re-review of PR #57. The review row is CHANGES_REQUESTED against `ce32a0a`;
    the push moves the head but does not answer the row, and requesting the
    re-review is the supervisor's verb.
- Gates at this commit, each read under its own exit code: fmt rc 0; clippy
  `-D warnings` all-targets all-features rc 0 with 6 of 6 crates checked (sources
  touched first, per CI's own guard); `cargo test --all-targets` rc 0 (19 result
  lines ok, 311 passed, 0 failed); fixtures rc 0 (6 files, schema and
  case_count asserted); the replay's case count read under `--nocapture`: 219 of
  219 cases match Go byte for byte against `f2ba0c7524`.
- Constraints a stranger would break: unchanged from the sections above. This
  tick's probe is scratch, not deliverable:
  `/tmp/plock-address_review-57-PPDYK8/envprobe/` holds the two-case measurement
  module. The durable record is D-0018's corrected wording and its second
  correction paragraph, the corrected divergence entry, and this page.
