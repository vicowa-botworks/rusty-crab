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
