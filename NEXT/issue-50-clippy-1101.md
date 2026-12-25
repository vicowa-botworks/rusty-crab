# issue-50 — second wave on this branch: the CI clippy failure under stable 1.101.0

Written by the 2026-12-25 clippy-fix tick on `issue-50`, worktree
`/home/aibot/prj/wt/issue-50`, based on `a866fbd` (the head PR #54 carried when the
tick started). This page supersedes nothing in `NEXT/issue-50.md` by rewriting it;
where the first wave's page is stale it says so below.

## What this wave shipped

- `d345f7a` (decision D-0016, checkpointed at `ba032a5`): the two
  `map_or_else` sites in `crates/crab-config/src/schema.rs` -- the `Some("map")`
  and `Some("slice")` arms of `from_value` -- become `map_or`, the change clippy
  0.1.101's `unnecessary_lazy_evaluations` proposes. The substituted default is a
  pure struct construction, so the value is identical without the closure.
- The full gate set re-measured under CI's own toolchain, 1.101.0, after the
  change: fmt 0 (and 0 under 1.100.1 -- no rustfmt drift), clippy 0 with 6 of 6
  crates under the forced re-check and crate-count rule, test 0 with 18 suites
  (305 passed, 0 failed; the six zerofill pins green), the replay reading
  "219 cases match github.com/sipeed/picoclaw@f2ba0c7524 (cmd/oracle)" under
  `--nocapture`, and the fixtures step 0 (6 files, schema and case_count
  asserted).
- The diagnosis that made the fix non-guesswork: the CI job's per-step
  conclusions (Clippy failed, Format passed, Test/Fixtures skipped) and the
  check-run annotation "Process completed with exit code 101." read through the
  unauthenticated public API, then the failure reproduced locally under
  1.101.0 with the same exit code and the same two errors.

## What the first wave's page gets wrong now, dated

- `NEXT/issue-50.md` says "the remote carried no `issue-50` ref, and no PR
  existed" -- stale since the first wave's delivery tick pushed and opened PR #54
  (read back 2026-12-25: open, head `issue-50`, APPROVED by hermesvicowa at
  `a866fbd`, mergeable, one failing CI check).
- Its gate lines ("fmt 0, clippy 0 ...") were measured under the machine's
  default 1.100.1. They hold for 1.100.1; the CI step ran under stable, which
  moved to 1.101.0 on 2026-12-22 (channel manifest dated 2026-12-24), and was red
  at `a866fbd` for the two sites D-0016 changes. The gate claim is only true of
  the tree at `d345f7a` and only under both toolchains.

## What is still owed

- The CI read-back on `d345f7a`: this tick's push triggers a fresh run under
  whatever `@stable` resolves to then; the rollup must read success before the
  supervisor's merge read says yes. If it is red again, the route below applies.
- The approval state after the push: this repository does not dismiss review rows
  on push (measured previously, #2009), but the read-back of PR #54's
  `reviewDecision`/`reviews` at the new head is owed to whoever merges.
- Everything `NEXT/issue-50.md` still lists and this wave did not touch: issue
  #53 (struct-position class), the corpus family for document-added entries, and
  the struct-position pin that lands with #53's fix.

## Constraints a stranger would break

- The CI gate is `dtolnay/rust-toolchain@stable`, which moves about every six
  weeks; the machine's default is 1.100.1 and will lag it. A gate green locally
  can be red on CI with no code change. Reproduce before touching code:
  `rustup toolchain install <version> --profile minimal --component clippy,rustfmt`
  then run each gate as `cargo +<version> ...`. The 1.101.0 toolchain is installed
  on this machine as of this tick.
- The broker refuses run ids above 2^32-1 ("argument 'id' must be a number"), so
  `abox run-view`/`run-logs` and `gh run view` cannot read current runs. The
  repository is public: the unauthenticated API
  (`/actions/runs/<id>/jobs`, `/check-runs/<id>/annotations`) is the diagnostic
  route, and it worked here.
- This wave's probes are scratch, not deliverable:
  `/tmp/plock-branch_without_pr-issue-50-lsWWSk/` holds `clippy-1101.log` (the
  reproduced failure), `clippy-1101-fixed.log`, `test-1101.log` and the 1.100.1
  gate logs. The durable record is D-0016, the two-site change, and this page.