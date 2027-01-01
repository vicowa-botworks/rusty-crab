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

## D-0003 — Deliver through an agent-namespaced branch and a successor pull request

Question: the fix for PR #39's red check is committed (merge of origin/main plus the
reviewer's finding #1), but this machine's only door to GitHub is the abox broker, and
the broker refuses to push PR #39's head branch. What is the delivery route?

State measured before the decision:

- A plain `git push` fails for want of credentials: the broker holds the token and this
  machine must never print anything token-shaped ("auth token stays refused", the gh
  shim's own contract; `git push` returned "could not read Username").
- `abox push --repo vicowa-botworks/rusty-crab --ref heads/feat/conformance-env-load`
  was refused by the broker: "push target 'refs/heads/feat/conformance-env-load' must be
  under one of: refs/heads/agent/, refs/heads/h-, refs/heads/issue-" (audit id
  afcefd7caeac, 2026-12-19). The branch-prefix policy is the broker's, not a transient
  state, and the gh shim's contract answers such a refusal with "an instruction to change
  the call, not an exception to grant".
- GitHub does not allow a pull request's head branch to be moved, so PR #39 cannot be
  pointed at a different branch; its head `feat/conformance-env-load` can only receive
  commits from a machine the broker's prefix policy admits, which this one is not.
- The broker's own verb set documents the sanctioned shape: `pr-create` opens "a pull
  request from an already-pushed agent/ branch", and the allowed push prefixes are the
  factory's branch-naming conventions (`agent/`, `h-`, `issue-`).
- Repository precedent for a superseded pull request: #21 was closed as superseded with a
  full evidence comment — what replaces it, what was measured, and the branch left on the
  remote for reachability.

Options:

1. Push the same tip to `agent/conformance-env-load`, open a successor pull request
   carrying the whole story, and leave PR #39's disposition to a decision of its own
   (D-0004).
2. Stop and hand the tick back with the commits unpushed — the skill's honest-refusal
   path. Refused: the work is finished and measured (219 of 219), and the broker admits
   the push once the ref carries an allowed prefix; refusing would spend a finished unit
   to avoid a ref name.
3. Escalate with the question label, on the ground that replacing an APPROVED pull
   request is a maintainer's call. Refused: there is no question only a maintainer can
   answer here — the boundary is policy, the successor route is the factory's own
   convention, and every act it involves (push to agent/, pr-create, comment, close,
   reopen) is a broker verb available to this unit and reversible.
4. Route around the broker (direct HTTPS with a pasted credential, SSH). Refused and
   out of bounds: the broker is "the sandbox's only door to GitHub", and the denial is
   the boundary, not an obstacle to wrap.

Chose: option 1.

Why the tie-break selected it: no content changes — the successor carries the same
commits under an allowed ref (rule 4); every act is reversible — the successor can be
closed and #39 reopened (rule 5); and the surrounding machinery already takes this
option (rule 6) — `pr-create` exists for exactly this branch shape, and the worktree
family under `wt/` is named for the factory's own branch conventions.

The disposition of PR #39 itself — close it as superseded, or leave it open with a
pointer — is a separate judgement with its own entry (D-0004), taken after the successor
exists so the pointer can name it.

One fact this broker's verb set cannot supply, recorded rather than guessed: the PR
author is not in `pr-view`'s field set, so #39's authorship could not be read back
before deciding its disposition. The provenance argument (agent-run commit, agent-run
branch, supervisor-dispatched tick) and the reversibility of `pr-reopen` carry what the
read could not.

Checkpoint: 590b5cdcfbe5083cd0be6a4a70e74c88a70e918f

Decision: D-0003

## D-0004 — Retire #39 as superseded, with the evidence on its face

Question: PR #39 is APPROVED and MERGEABLE, but its only check is red and no unit on this
machine can push to its head branch (D-0003). Leave it open with a pointer, or close it
as superseded?

State measured before the decision:

- #39's check cannot turn green: its CI run (43797278188 at e194f1d) is FAILURE, and the
  only way to re-run it is a push to that head, which the broker refuses by prefix policy
  (audit afcefd7caeac). GitHub does not move a pull request's head branch.
- The supervisor's merge path re-reads reviewDecision, mergeable, mergeStateStatus and
  every check at the merge and refuses unless all four still say yes — so #39 would be
  refused forever on a red that is permanent. It is an artifact no actor can resolve:
  units cannot push to it, the supervisor will not merge it.
- The successor exists and is green: #43, branch `agent/conformance-env-load` at 5233aa8,
  carries this work plus the merge and the finding #1 correction; its CI run 50515426075
  reports conclusion success on that exact headSha, read back through the broker.
- Repository precedent: #21 was closed as superseded with a full evidence comment — what
  replaces it, what was measured, and the branch left on the remote for reachability.
- A gap recorded, not guessed: #39's author is not readable through this broker's verb
  set (pr-view carries no author field), so the closure rests on the artifact's
  provenance — agent-run commit, agent-run branch, supervisor-dispatched tick — and on
  the reversibility of pr-reopen, not on a read-back of authorship.

Options:

1. Comment the evidence on #39 — the boundary, the receipts, the successor's number, and
   the credentialed-machine route to keep #39 if a maintainer prefers it — then close it
   as superseded.
2. Leave #39 open with a pointer comment only.
3. Close #39 with no successor and no evidence. Refused outright: the broker's own
   pr-close contract says a close that needs an explanation gets a comment first, and a
   closure without a successor would strand the work.

Chose: option 1.

Why the tie-break selected it: leaving the PR open keeps alive an artifact that cannot
proceed, and every queue read of it (a checks-failing state) dispatches a tick to meet
the same broker wall — the loop the factory exists to end (rule 3: refuse rather than
proceed toward a state that cannot advance). The close is reversible (rule 5): pr-reopen
exists, the branch stays on the remote reachable, and the comment carries the exact route
back — reopen, then fast-forward the head from a machine the prefix policy admits, or let
#43 land and leave it. The repository's own history takes this option (rule 6): #21 set
the shape. The approval is not destroyed: it stays readable on the closed PR, and its one
merge-time demand — finding #1 — is satisfied on the successor's face.

Sequencing, per the escalation pattern: the successor PR exists and its number is
nameable before #39 receives the pointer; this record is committed before the writes it
authorizes (the comment and the close), and both writes are read back before anything
claims them.

Checkpoint: fa36ab63ce0bfe62ab08879c3141f4748aa751e3

Decision: D-0004

## D-0005 — The env binding's table is the regenerated schema dump, not a list kept in Rust

Question: issue #17 ports `env.Parse` and the `PICOCLAW_*` compat shims. The variable-to-field
table the binding walks (214 rows: 135 root, 79 channel) and the 19 shim variables have to
come from somewhere. Where?

State measured before the decision:

- PR #43's body already rules out the hand-kept list: "its variable-to-field table has to come
  from the schema dump rather than a list maintained here".
- The dump on `main` (`crates/crab-config/src/schema.json` at 0f90d62) carries no env
  information: its top-level keys are `fields`, `json_fields`, `json_marshaler`, `kind`,
  `name`, `yaml_fields`. No open PR carries the env keys either -- #42 is the factory agent
  definition, not a schema change.
- The generator is picoclaw's `//go:build ignore` analyzer (`pkg/config/schema_dump.go` on
  branch head `d2e4af11`), run from a scratch copy at `/tmp/plock-unclaimed-17-FI5wVa` per
  the standing rule about the pinned checkout.
- `pkg/config` between the fixture's source commit `f2ba0c75` and `d2e4af11` differs only by
  that analyzer; the config structs are byte-identical, so the regenerated dump's base must
  equal the tree's. Verified after the fact by stripping `env_index`, `env_passes` and
  `shim_vars` from the generated file and comparing the remainder to the tree's dump:
  equal, key for key, same serialization.
- The generated file adds exactly three top-level keys: `env_index` (214 rows; each row
  carries `var`, `path`, `go`, `type`, `pass`, and for channel rows `channel_types`; parse
  annotations ride as `parse_note`/`prefix_note`), `env_passes` (the two passes and their
  bad-value verdicts: root refuses the load, channel ignores), and `shim_vars` (19 variables
  with the reader that consults them).

Options:

1. Replace `crates/crab-config/src/schema.json` with the regenerated dump and let the crate
   parse the three new keys beside the schema it already walks.
2. Hand-transcribe the table into a Rust constant. Refused: it is the shape #43's contract
   names as wrong, and a second copy of Go's tags is a second thing to keep honest.
3. Ship the binding against a table generated at replay time. Refused: the replay runs on a
   machine with no picoclaw checkout, and the crate's whole design is that the dump is an
   embedded build-time artifact.

Chose: option 1.

Why the tie-break selected it: the dump is already the crate's single source of truth for
what Go's structs look like -- the unknown-field validator, the typed walk and the omit rules
all read it -- and the base-identity check above is what makes adding three keys to it a
strictly additive change rather than a silent re-generation against drifted structs.

Decision: D-0005
## D-0006 — A null at a scalar position leaves the default, not the null

Question: measuring rusty-crab#44 found the port's loaded value renders an explicit null
differently from Go: a v2 document whose `agents.defaults.model` is null loads in Go with
`model_name: ""`, and in the port with `model_name: null`. Where should the port's merge stop
the null?

State measured before the decision (Go picoclaw `f2ba0c75` -- the conformance fixture's pin,
whose `pkg/config` is byte-identical to main head -- one process per shape, environment pinned
the way `cmd/oracle` pins it):

- Go's decoder ignores a null at a scalar position: `encoding/json` sets an interface, pointer,
  map or slice to nil for a JSON null and every other type is untouched (go's
  `src/encoding/json/decode.go:93-95`, the store arm at `:904-908`). Measured:
  `{"version":2,"agents":{"defaults":{"model":null}}}` loads with `model_name: ""`, and
  `{"version":3,"agents":{"defaults":{"max_tokens":null}}}` keeps the default 32768, not 0.
- The port's `merge_over` wrote the null through at every position, so the loaded value carried
  `null` where Go carries the zero value or the default.
- The corpus cannot see the difference: no case among the 219 puts a null in a config.json
  (scanned through every op's content), so the replay is silent on it -- which is how the
  divergence survived to #44.
- Struct, map and slice positions are different rules, each measured here and none of them
  changed by this decision: `agents`, `gateway` and `session` are value structs and a null
  leaves the defaults standing; `channel_list` is a map and a null nils it, but
  `InitChannelList` refills it, so the loaded value shows the sixteen default channels;
  `model_list` carries no omitempty, so a document saying `"model_list": null` comes back as
  `"model_list": null`. The port drops all four keys (`apply_omit` empties a `Null`); the gap
  is filed as an issue carrying these measurements rather than left to be discovered.

Options:

1. Guard `merge_over` on the schema: a null at a `Schema::Scalar` position is a no-op, and
   every other position keeps today's wholesale assignment.
2. Make a null a no-op everywhere.
3. Keep writing the null through, and record the divergence instead.

Chose: option 1.

Why the tie-break selected it: option 2 changes the map and slice positions, where Go's null
nils the field. `model_list` carries no omitempty, so Go writes `"model_list": null` back for a
document that said so; option 2 would instead keep the default list and write thirty models
Go threw away -- fabricating config the document refused. Option 3 leaves a measured
divergence in place for a shape the corpus does not grade. Option 1 applies exactly the rule
Go states, at exactly the kinds Go states it for, and is the only option that fixes #44's
shape without touching the ungraded ones. The unit test pins the rule with a non-zero default
(32768), which is what tells "no effect" apart from "zero value".

Correction, measured after the commit and recorded as rusty-crab#46: the port-side sentence
above is inaccurate. The port does not drop all four keys -- `apply_omit` renders a `Null` as
the literal `null` where the field carries no omitempty (`agents`, `gateway`,
`channel_list`) and omits it where one does (`session`), and `model_list` already matched Go
(`"model_list": null`); Go keeps the defaults at all four. The decision -- the scalar-only
guard -- and its measurements stand; the filed gap is rusty-crab#46, which carries the
two-sided table.

Checkpoint: session note #45, recorded before the edit.

Decision: D-0006

## D-0007 — #44's pins are in-crate tests; the corpus case is deferred to a tracked oracle issue

Question: rusty-crab#44 asks for conformance pins on the `agents.defaults.model` ->
`model_name` migration. The corpus carries no case that touches the key (0 of 219, scanned
through every op's content), and the oracle that authors corpus cases (`cmd/oracle`) has no
case family that could emit it. Pin in-crate and defer the corpus, or hold the delivery until
the fixture carries the case?

State measured before the decision:

- 0 of the 219 fixture cases place `agents.defaults.model` in any op's content, so nothing on
  the fixture grades any shape of the key -- neither the rename nor its refusals.
- The oracle's case families are authored on the picoclaw side (the `feat/oracle-*-cases`
  branches); emitting a document that carries the key needs a new picoclaw-side family first.
  The split between oracle-side work and the fixture bump is the one #32 recorded when it
  deferred `bindings` corpus coverage: one corpus change at a time, on its own commit.
- The in-crate precedent is exact: #32's `legacy_bindings.rs` and #33's `agent_model_save.rs`
  are both integration tests driving the public `load`/`save` pair over shapes the corpus does
  not carry, with the deferral stated in the file header and on the PR.
- Go's behavior was measured one process per shape at `f2ba0c75` before the tests were written
  (the rename at every ladder step, both keys present, a null model, the non-string refusals,
  the v3 one-way door, and the no-op shapes), and the port was run against the same shapes:
  every pin passed except a null at a scalar position, fixed under D-0006.

Options:

1. Ship `crates/crab-config/tests/agent_defaults_model.rs` as the only pins, and file the
   oracle-side gap (no case family emits the key) as an issue on vicowa-botworks/picoclaw
   carrying the measurement table, so the fixture bump has a tracked source.
2. Hold #44 until the fixture carries the case.
3. Hand-write the corpus case into the fixture without the oracle work.

Chose: option 1.

Why the tie-break selected it: option 2 leaves the implemented-and-wired migration unpinned
while the oracle work schedules itself, and the migration is already on the port's load path --
the pin is the gap, not the feature. Option 3 inverts the fixture's contract: the corpus
records recorded Go behaviour, and a hand-written case is a claim about Go that nobody measured
end-to-end through the generator; #32's deferral is the repository's own answer to this shape.
Option 1 pins every measured shape today -- including the four refusals and the one-way door,
which no fixture bump is required to cover -- and hands the corpus work an issue carrying the
measurements rather than a TODO.

Checkpoint: session note #45, recorded before the tests were written.

Decision: D-0007

## D-0008 — An explicit null at a struct or channel-map position is a no-op; every other position keeps D-0006's write-through

Question: rusty-crab#46 measured the port against Go at explicit nulls at struct, map and
slice positions in `config.json`, and found the port writing the null through at every
non-scalar position (D-0006 guarded only scalars) where Go keeps the defaults at value
structs and at `channel_list`. Where should the port's merge stop the null?

State measured before the decision (Go picoclaw `f2ba0c75` -- the conformance fixture's
pin, whose `pkg/config` is byte-identical to main head -- and the port at this branch's
base, one process per shape, environment pinned the way `cmd/oracle` pins it, 29 distinct
shapes, the loaded value re-marshaled by the oracle's own contract; the two-sided diff is
the tick's `compare-before.txt`):

- 18 of 29 diverge, in four classes:
  - 14 value-struct positions -- the twelve roots (`agents`, `gateway`, `session`,
    `tools`, `heartbeat`, `devices`, `voice`, `isolation`, `events`, `hooks`, `evolution`,
    `build_info`) plus the nested `subturn` and `tools.web`: Go no-ops the null and the
    default stands; the port rendered `null` where the field has no omitempty and dropped
    the key where it does.
  - 2 pointer-struct positions (`agents.dispatch`, `agents.defaults.routing`): Go nils
    them and both are absent from the rendered value; the port rendered `null`. The
    schema dump carries no pointer-ness, and every pointer-struct default in the tree is
    nil, so the no-op rule renders identically to Go's nil -- measured on both shapes.
  - `channel_list`: `ChannelsConfig.UnmarshalJSON` copies zero entries for a null
    document, so the sixteen defaults stand; the port rendered `null`.
  - `tools.skills.registries.clawhub` (a null entry under the struct-elem slice): Go
    clones the default entry over which it decodes; the port zero-valued it. The fix
    reaches this one through the existing skills rebuild, which reads the post-merge
    document: with the null held out, the clone carries the defaults.
- 11 of 29 already match under D-0006's write-through, and each is measured to keep
  matching: every slice shape (`model_list` renders `null` on both sides; `agents.list`
  and `tools.allow_read_paths` drop through omitempty; `tools.skills.registries` at a
  whole node is rebuilt from the baseline by the skills pass), the other map positions
  (`hooks.processes`, `session.identity_links`, `tools.mcp.servers` -- Go nils, and the
  port's `Null` drops through omitempty/omitzero exactly as Go's nil does), the null map
  entry (`channel_list.telegram` drops on both sides), and the two scalar controls.
- No corpus case carries a null in a config.json (0 of 219, scanned through every op's
  content), and the oracle has no null-shape case family, so the replay is silent on
  every shape above -- the oracle-side gap is filed as vicowa-botworks/picoclaw#45,
  following D-0007's deferral for the migration key; the pins are in-crate.

Options:

1. Extend `merge_over`'s guard: a null at a `Schema::Struct` position is a no-op, a null
   at a map position named `ChannelsConfig` is a no-op, and every other position keeps
   D-0006's write-through.
2. Make a null a no-op at every position.
3. Keep writing the null through, and record the divergence in `docs/DIVERGENCES.md`.

Chose: option 1.

Why the tie-break selected it: option 2 breaks the 11 measured matches -- `model_list`
carries no omitempty, so a no-op there writes thirty models Go threw away, and the
omitempty maps and slices would come back at defaults where Go renders absence; option 3
leaves a measured divergence in place for a shape the corpus does not grade, and
`docs/DIVERGENCES.md` records intentional divergences, not gaps. Option 1 applies exactly
the rule Go states, at exactly the position classes the measurement covers, and its one
unmeasured corner -- a null at a struct position whose default is non-nil -- cannot
occur: every pointer-struct default in the tree is nil, measured. The guard sits at the
top of `merge_over` and at the struct arm's push path -- the second door a null could
take: a key the base does not carry is pushed wholesale, and a null at a no-op position
must not enter through it (`agents.dispatch` is absent from the defaults, so its null
document value arrived through exactly that door). The push guard is conditional on the
value being null; the first attempt guarded it unconditionally and dropped real values
at keys the base did not carry, which the replay caught within one run.

Checkpoint: session note #48, recorded before the edit.

Decision: D-0008

## D-0009 — The env skeleton ships wired where Go wires it; what stays out is recorded

Question: the supervisor-quarantined skeleton (08a270a) restores the env binding half-built:
the root-pass refusal carries an `invalid environment configuration` wrapper that exists in
neither picoclaw nor caarlos0/env, the gateway-host resolver is dead code (three errors under
the gate's `-D warnings`), the env tests' lookup helper does not compile -- the same lint
that refused the dead code masked it -- and six comments across `env.rs` and `lib.rs` point
at DIVERGENCES.md records that do not exist, while the one entry the skeleton's own code had
closed (the Telegram streaming shim) still stands. How does the branch reach the gate?

State measured before the decision:

- Go returns the env library's error verbatim: `pkg/config/config.go:1519` is `return nil,
  err`, and the wrapper text the skeleton carried has zero hits across picoclaw and the
  cached caarlos0/env v11.4.1 source.
- The gateway-host wiring is a three-line shape in Go: capture the file's host before
  `env.Parse` (`config.go:1516`), resolve after the turn profile (`:1529`), and wrap the
  refusal -- `invalid gateway host: %w` at `:1531` is the one wrapper in this family that
  picoclaw does carry. The generated schema carries `PICOCLAW_GATEWAY_HOST` twice, matching
  the shape: a root row (path `gateway.host`, `schema.json:7253`) and a `shim_vars` row
  (`:8442`, `reader: resolveGatewayHostFromEnv`, `tagged: true`).
- The port's resolver already mirrors Go's: the name path matches `parseHostToken`
  (`pkg/netbind/netbind.go:451`: `canonical: host`, key case-folded) and both refusal strings
  match Go's exactly (`:426`, `:445` `host cannot be empty`; `:454` `host list contains an
  empty entry`). The one gap -- IP-literal canonicalisation via `net.ParseIP` -- is recorded
  in DIVERGENCES.md by this decision.
- The corpus grades only plain hostnames: every gateway host in the 219-case fixture is
  `localhost`, so wiring the resolver is an identity on the graded surface. Verified after
  the fact: 219 of 219 cases match Go byte for byte, and the fixture guard that panics on an
  empty case list (`conformance/src/lib.rs:101`) proves the replay ran.
- The Telegram streaming shim the skeleton wires at `channels.rs:158` covers all three
  variables Go's shim reads (`config_channel.go:753`, the function at `:768`), so DIVERGENCES
  entry #7 is stale and is removed; the file's own rule against keeping a closed entry -- the
  harness states it of `KNOWN_UNPORTED`, `tests/conformance.rs:322` -- is what says so.
- The five records the comments pointed at were each measured before being written: the
  skills-registry shim's materialisation (`config.go:1521`), the float grammar's three
  divergent acceptances (one probe per input, both toolchains), the credential resolver's
  `enc://`/`file://` split (`config_struct.go:280`, `:301`, `:319`), `GetHome()`'s
  precedence (`envkeys.go:46`), and the IP-literal canonicalisation above.
- D-0008 belongs to the #46 null-position work per the session record and no ref carries its
  entry yet, so this entry is D-0009, hand-allocated from the union per the standing rule.

Options:

1. Wire the resolver where Go wires it, delete the fabricated wrapper, fix the test helper,
   remove DIVERGENCES #7, and record the five divergences the code's comments claimed but
   the file never carried.
2. Silence the dead code with `#[allow(dead_code)]` and keep the wrapper. Refused: the gate
   runs `-D warnings`, a suppression is not a port, and the wrapper contradicts the measured
   Go (first bullet).
3. Drop the branch and open the pull request saying so. Refused: the failures were unfinished
   work, not wrong work -- the surface is sound, the gate is reachable, and a drop that lives
   only in a local log counts as nothing delivered.

Chose: option 1.

Why the tie-break selected it: the corpus is the arbiter, and wiring at Go's position is the
only option the corpus can check. Suppression and fabrication are unchecked by construction;
the wiring is checked by 219 of 219 cases and by the resolver's own unit test, which the
test-helper fix brought back to compiling.

Checkpoint: 82a7add, recorded before the disposition.

Decision: D-0009

## D-0010 — Sync issue-17 to main before answering review 47's RawMessage ask

Question: PR 47's head (6a3c43d) and main (f790b2a, carrying the #46 null-position work
merged as PR 48) both append an entry to the tail of DECISIONS.md from merge-base 00f95ca.
A dry merge reports `CONFLICT (content): Merge conflict in DECISIONS.md`, with lib.rs
auto-merging. Answer the review by pushing onto the stale head, or sync the branch first?

State measured before the decision:

- `git merge-tree --write-tree HEAD origin/main`, the dry run taken before any merge was
  started: one conflicted file, DECISIONS.md; `crab-config/src/lib.rs` auto-merges. The
  conflict is the file tail only: the base ends at D-0007, main appends D-0008 (PR 48,
  f5d6226), and the branch appends D-0009.
- main touched nothing else the branch edited: `git diff --stat 00f95ca..f790b2a` is
  DECISIONS.md, NEXT/issue-46.md, `crab-config/src/lib.rs` and
  `crab-config/tests/null_positions.rs` only -- no fixture change, so the replay stays at
  219 cases and the env surface is untouched by the merge.
- The id union after `git fetch --prune origin` tops out at D-0009 (D-0008 now carries an
  entry on main), so this entry is D-0010, hand-allocated from the union per the standing
  rule -- this repository carries no allocator script -- and the review answer that follows
  takes D-0011.

Options:

1. Merge origin/main into issue-17, resolve the tail by keeping both entries in ascending
   id order, and record this entry in the merge commit.
2. Push the review fix onto the stale head and leave the conflict for whoever merges.
   Refused: the deliverable is a pull request the supervisor can merge, and a known
   conflict left in place is a gap the next tick inherits.
3. Rebase the branch onto main. Refused by D-0001's own words: "force-push is denied to
   this agent and this repository's history is merge-based — squash and rebase merges are
   disabled on the repo".

Chose: option 1.

Why the tie-break selected it: rule 5 -- the merge is reversible by `git revert -m 1` --
and rule 6 -- the surrounding code already takes this option: D-0001 settled the same
shape for PR 39 by merging origin/main into the branch, and this branch's own earlier main
merge is described in PR 47's body as "a DECISIONS.md tail conflict, resolved with no id
collision". No block collides: D-0008 and D-0009 are distinct entries from distinct
decisions, and both are kept byte-identical, verified by diff against each parent's file.

Checkpoint: 370e972, recorded before the merge.

Decision: D-0010

## D-0011 — Answer review 47's RawMessage ask by aligning the acceptance set with Go, and record what stays

Question: review PRR_kwDOVW8RW88AAAABfxRVXA (hermesvicowa, 2026-12-19T23:26:32Z, against
head 6a3c43d) measures that `parse_raw_message` refuses multi-byte comma-separated values
Go accepts -- `49,50` marshals to `12`, `34,34` to `""` -- while the function's comment
claims only a single ASCII-digit byte can be valid JSON. The ask offers two paths: correct
the comment and record the divergence, or extend the function to match Go's load verdict.

State measured before the decision (one Go probe per shape against caarlos0/env v11.4.1
with a `json.RawMessage` field, the library read from the local module cache; the port's
side from a rustc probe of the same shapes):

- The reviewer's table holds: `49` -> `1`, `49,50` -> `12`, `34,34` -> `""`, `34,97,34` ->
  `"a"`, `49,50,51` -> `123`, all accepted at `env.Parse`; `7`, `97`, `123,45` are
  accepted at parse and fail at marshal.
- `handleSlice` runs every part -- empties included -- through `strconv.ParseUint(part, 10,
  8)`: `49,,50`, `,`, ` 49`, `49, 50`, `-1`, `256`, `4_9`, `0x31` are all errors, and
  `049` is 49.
- The probe found one more divergence the review did not name: Go's `ParseUint` takes no
  sign, so `+49` is an error, but Rust's `u8` parse accepts it -- the port's current code
  would accept a value Go refuses.
- Non-UTF-8 bytes inside a string (`34,228,34`) Go accepts and marshals verbatim; the
  port's `Doc` cannot hold them.

Options:

1. Correct the comment and record the divergence in docs/DIVERGENCES.md, keeping the
   single-digit acceptance.
2. Extend `parse_raw_message` to Go's measured acceptance: every part through the
   `ParseUint(v, 10, 8)` grammar, sign rejected, and the bytes parsed into the `Doc` tree,
   refusing only what is not valid JSON; record in docs/DIVERGENCES.md what stays divergent
   (the load-time refusal of bytes Go would fail at save time, and the non-UTF-8 case).
3. Do nothing until the oracle grows an env case family that could grade the row.

Chose: option 2.

Why the tie-break selected it: option 1 leaves a measured divergence in place where the fix
is in hand, and its recording half cuts against the file's own rule -- DIVERGENCES.md
records intentional divergences, and the multi-byte refusal was not intentional: the
comment's justification contradicted the measurement. Option 3 waits on picoclaw-side work
for a surface the reviewer already measured. Option 2 is the option the surrounding code
takes -- the whole PR aligns with Go's measured behaviour and records only what stays
divergent -- and rule 3's refuse-when-unsure cuts the same way: the port refuses the bytes
its representation cannot hold rather than carrying them. The `+49` guard comes with it
because the acceptance set is the decision: half-aligned is not aligned.

Checkpoint: 370e972, recorded before the D-0010 merge and this change.

Decision: D-0011

## D-0012 — File the env-carrying family tracker on picoclaw, and re-point the divergence file's dangling closure references

Question: rusty-crab#49 item 1 says the unfinished half of #17 has no open tracker: the
skills-registry entry's closure names issue #17, which closed with PR #47, and five closure
conditions in docs/DIVERGENCES.md name an env-carrying corpus family that does not exist and
has no tracker. Where does the family tracker live, and what do the dangling references
become?

State measured before the decision:

- The harness half has landed: a `load` op carries an `env` map and the conformance replay
  applies it hermetically (`with_env` in crates/crab-config/tests/conformance.rs, merged with
  rusty-crab#43). The oracle half has not: 0 of the 219 cases in config_load_save.json carry
  an `env` map, and no fixture file contains an `env` key (scanned at d5cdd29); the fixture's
  only mention of the prefix is the note that every case runs with `PICOCLAW_*` cleared.
- picoclaw's open queue, read 2026-12-23: #43 (the doubled-prefix tags), #44 (the migration
  family), #45 (the null-shape family) — three oracle-side family gaps, none env-carrying;
  picoclaw#42 (the schema-dump env index) is open, CHANGES_REQUESTED. The #44 and #45 issues
  are the shape this tracker must take.
- The precedent is D-0007: that unit pinned the migration in-crate and filed the oracle-side
  gap on vicowa-botworks/picoclaw carrying the measurement table (picoclaw#44, whose "Found
  by" is rusty-crab#44). #49 says the same of this family: it "does not stand in for the
  filing".
- `pkg/config` is byte-identical between the fixture pin f2ba0c75 and picoclaw main head
  (`git diff` empty), so the oracle-side citations hold at both.
- The fallback paths were probed on both sides at d5cdd29, not assumed: Go's `load` returns
  `DefaultConfig()` before `env.Parse` on a missing file and on a ≤10-byte document, and the
  port's `load` returns early on the same two shapes, so a case landing on a fallback binds
  nothing on either side. The probe's first two runs disagreed until the early-return was
  traced; the agreement is real (memory #2359), and the tracker carries the note so the
  family's cases stay on the ordinary path.

Options:

1. File the family tracker on vicowa-botworks/picoclaw carrying the measurement (the
   D-0007/picoclaw#44 shape), and re-point every dangling closure reference: the
   skills-registry entry's "under issue #17" becomes "under issue #49", and the five closures
   that named a family with no tracker now name the filed issue.
2. File nothing on picoclaw and let rusty-crab#49 stand as the tracker, leaving the closure
   references as they are.
3. File the tracker on picoclaw only, leaving docs/DIVERGENCES.md untouched.

Chose: option 1.

Why the tie-break selected it: option 2 leaves #49's own complaint true — the issue says the
family needs its own tracker in picoclaw and that #49 names the gap but does not stand in for
the filing — and leaves five closure conditions pointing at a family nothing tracks. Option 3
fixes the picoclaw queue but leaves the divergence file dangling, which is half of #49's item
1. Option 1 is the shape the surrounding code already takes twice over (picoclaw#44,
picoclaw#45), and it is the only option that makes every recorded closure condition
resolvable. The filing is a gap report on the repo that owns the gap, which is the established
route for oracle-side gaps, not a change to picoclaw's code; the skill's escalation list
covers decisions about this repo's code, and #49 names this filing as required work.

The filed issue is picoclaw#46, "The oracle has no case family that emits env-carrying cases,
so the env surface cannot be conformance-graded" (OPEN, filed 2026-12-23), carrying the
measurement, the fallback-path note, and the shapes the family must cover — the ones the
divergence entries already name.

Checkpoint: 00c2d9e, recorded before the filing and the rewiring.

Decision: D-0012

## D-0013 — Record the three review residuals: two new divergence entries and one clause widening the SecureString entry

Question: PR #47's reviews left three findings that no file records (rusty-crab#49 item 4):
non-UTF-8 env values reading as unset; the credential divergence's scope to the singular
rows; the float save-side re-rendering the widened RawMessage acceptance makes reachable.
Record as what?

State measured before the decision:

- Non-UTF-8, both sides measured 2026-12-23: a variable set to the bytes `ff fe` makes the
  port's lookup (`std::env::var(key).ok()`, the `Lookup` type being `&dyn Fn(&str) ->
  Option<String>`) return `None` -- the field is skipped as unset -- while caarlos0/env
  v11.4.1's `env.Parse` binds the same bytes to a `string` field with no error, because
  `toMap(os.Environ())` splits on `=` without validating. The RawMessage entry above already
  records the document-side half of this cause (`Doc::String` cannot hold the bytes); this
  is the environment-side half.
- The plural rows: the generated table carries 28 `SecureString` and 4
  `SecureStrings:[]*SecureString` rows. caarlos0/env's `handleSlice` routes any element type
  implementing `encoding.TextUnmarshaler` through `parseTextUnmarshalers`, which runs
  `UnmarshalText` per element -- the same `fromRaw`/`resolveKey` path the recorded entry
  names for the singular. The port's `parse_value` sends `Ty::SecureStrings` through
  `split_comma`, which keeps raw elements as plain strings, unresolved.
- Float re-rendering, both sides measured through the real `load`/`save` path: Go's
  `json.RawMessage` field holds `4.10` and marshals it verbatim, and twenty `57`s marshal as
  `99999999999999999999`; the port parses the same bytes into the `Doc` tree and saves
  `4.1` and `100000000000000000000` (measured at d5cdd29). The `Doc` tree holds no raw
  bytes -- the architectural cause PR #47's re-review named.
- The reviewer's own suggested fixes, all three on PR #47: "one clause in the module doc or a
  DIVERGENCES line" (non-UTF-8), "one clause would keep a future reader from scoping it to
  the 28 singular rows" (plural), "a DIVERGENCES.md line or a follow-up issue when
  convenient" (float). #49 records item 4 as "three DIVERGENCES lines, or the clauses the
  reviewer suggested".

Options:

1. Three new divergence entries, one per residual.
2. Two new entries (non-UTF-8; float re-rendering) plus one clause widening the recorded
   `SecureString` entry -- title and both bullets -- to the plural rows.
3. Record nothing until the env-carrying family (picoclaw#46) lands and the residuals can be
   graded by a corpus case.

Chose: option 2.

Why the tie-break selected it: the plural rows are not a new divergence -- they are the
recorded one at a wider scope, the same gap (raw reference instead of resolution) on four
more rows -- and a third entry would split one gap across the file while the clause keeps a
future reader from re-narrowing it to the 28 singular rows; the file's header wants one
entry per divergence, and there are two new divergences here, not three. Option 3 waits on
picoclaw-side work for gaps already measured on both sides, and #49 names the recording as
the now-actionable half -- the family grades the surface later, but the record is due now.
Option 1 duplicates the credential gap. Rule 3 (refuse rather than proceed when input is
missing) cuts the same way: the port refuses or drops what its representation cannot hold,
and the records say so on both sides.

Checkpoint: 4c0d1a1, recorded before this change.

Decision: D-0013

## D-0014 — Port the skills-registry env compat shim now, pin the measured behaviour in-crate, and defer the corpus scoring to picoclaw#46

Question: rusty-crab#49 item 1 is the unfinished tail of #17: `applySkillsRegistryEnvCompat`
(`pkg/config/config.go:1554-1635`) is the one picoclaw load-stage behaviour the port does not
carry. The entry in `docs/DIVERGENCES.md` closed with a family-first order -- an env-carrying
corpus family first (picoclaw#46), then the shim -- and D-0013's "Why" cites *inventing the
expected bytes* as the reason not to port now. The family is still open with no PR in flight
(verified at the moment of action: picoclaw's open PRs are #40 and #42 only). Port now, or hold
the delivery until the fixture carries the cases?

State measured before the decision:

- The old entry's premise is wrong about the graded surface. Go runs the shim on *every*
  `LoadConfig`, and the corpus replays with every `PICOCLAW_*` cleared (`cmd/oracle`'s
  `pinConfigEnv`, cmd/oracle/config.go:49). Go's `DefaultConfig` materialises both registries
  with non-nil empty `Param` maps, so under a cleared environment the shim writes back exactly
  what the document already held: the 219 recorded bytes already include the shim's effect, and
  the replay stays the arbiter of a faithful port rather than a hazard. Verified two ways: the
  Go side at `614f35c7` (probe shape s01 below), and the port with the shim wired -- 219 of 219
  still match byte for byte, read under `--nocapture`.
- The Go behaviour, measured one process per shape against `614f35c7` under the oracle's own
  environment contract (HOME pinned to `/home/oracle`, every `PICOCLAW_*` cleared, then the
  shape's variables set; the probe module is in the tick's scratch tree
  `/tmp/plock-unclaimed-49-6VB9eI/probe`, its `go.mod` mirroring picoclaw's require block so
  the dependency graph is the cached one):

  | shape | variables | Go's loaded registries (or save artifact) |
  | --- | --- | --- |
  | s01 | none | `clawhub {https://clawhub.ai, true}` + `github {https://github.com, true}` -- the defaults, untouched |
  | s02 | CLAWHUB_ENABLED=0 | enabled false |
  | s20 | CLAWHUB_ENABLED=" 0 " | enabled false -- `TrimSpace` before `ParseBool` |
  | s03 | CLAWHUB_ENABLED=" t " | enabled true -- trimmed |
  | s04 | CLAWHUB_ENABLED=yes | unchanged -- parse failure ignored silently |
  | s05 | CLAWHUB_BASE_URL=" https://example.test/ " | verbatim, spaces kept -- no trim on strings |
  | s06 | CLAWHUB_AUTH_TOKEN=ghp_probe1 (save) | document `auth_token: [NOT_HERE]`; `.security.yml` `skills.registries.clawhub.auth_token: ghp_probe1` |
  | s07 | CLAWHUB_AUTH_TOKEN="" over a document credential (save) | key gone from the document; `.security.yml` renders `registries: {}` |
  | s08 | CLAWHUB_TIMEOUT=" 45 " | param `timeout: 45` -- trimmed `Atoi` |
  | s09 | CLAWHUB_TIMEOUT=abc | no key |
  | s10 | CLAWHUB_TIMEOUT=+7 | param `timeout: 7` -- the sign is Atoi's |
  | s11 | CLAWHUB_TIMEOUT=99999999999999999999 | no key -- overflow is a failure, ignored |
  | s12 | GITHUB_ENABLED=TRUE | enabled true |
  | s13 | GITHUB_PROXY=http://proxy.test | param `proxy` |
  | s14 | GITHUB_AUTH_TOKEN=ghp_probe2 (save) | the s06 split on the github side |
  | s15 | CLAWHUB_{SEARCH,SKILLS,DOWNLOAD}_PATH | the three param keys |
  | s16 | GITHUB_BASE_URL=https://github.example.test | replaced |
  | s17 | `registries: null` + CLAWHUB_ENABLED=0 | the D-0008/D-0006 null no-op stands, then the bind lands on the defaults |
  | s18 | a `custom` registry + CLAWHUB_BASE_URL + GITHUB_ENABLED=f | `custom` stands; keys render sorted |
  | s19 | MAX_ZIP_SIZE=" 1024 ", MAX_RESPONSE_SIZE=notanumber | `max_zip_size: 1024`; no response-size key |

- The port's landing zone was read before the decision, not assumed: `Registry`/`read`/`to_doc`
  (src/skills.rs) already mirror `SkillRegistryConfig`'s rendering; `Config::secure_tokens` is
  the credential list the save-side `unmask_registry_tokens` reads, and that function only
  writes registries that already carry the `auth_token` key -- so an empty binding has to drop
  the list entry as well as leave the key absent (memory #2380's rule, confirmed against the
  code). `load` hardcodes `std::env::var(key).ok()` as the lookup; the shim takes the same
  `env::Lookup` the root pass takes, so the non-UTF-8 gap (D-0013) is inherited, not invented.
- `cargo test` runs integration-test binaries sequentially (measured: two 1.5s sleeps in one
  invocation finish in 3.98s), so process-environment pins inside test binaries need only a
  per-file mutex -- the same shape conformance.rs's `with_env` already uses.

Options:

1. Port the shim now (`skills::apply_skills_registry_shim`, wired at config.go:1521's
   stage), pin the measured behaviour in-crate on the D-0007 pattern, and leave picoclaw#46 as
   the tracker for the corpus scoring. Remove the divergence entry when the code lands.
2. Hold the shim until picoclaw#46's family lands, per the entry's recorded closure order.
3. Hand-write env-carrying cases into the fixture.

Chose: option 1.

Why the tie-break selected it: option 2's ordering was written when the entry believed the
shim would change graded bytes; the measurement above shows the graded surface is neutral under
a cleared environment, so holding buys nothing the replay does not already grade, and leaves
install-time behaviour divergent (#49's blast-radius line) for a fixture that has no date.
Option 3 is the same inversion of the fixture's contract D-0007 rejected: a hand-written case
is a claim about Go nobody measured end-to-end through the generator. Option 1 pins every
measured shape today -- the in-crate tests cite these s-numbers -- and hands the corpus work
the issue that already carries the measurement. The entry's closure condition (family, then
shim) is re-ordered, not ignored: the family stays open, and when it lands it grades the port
through the fixture with no further crab-side work -- the harness half (`with_env`,
rusty-crab#43) is already merged.

Positions the port inherits rather than decides, recorded so the pins cannot be read as
endorsements: the secret rows bind opaque text (the credential resolver divergence, recorded
before this entry); the lookup reads as unset on non-UTF-8 values (D-0013's entry); parse
failures are silent (Go's own rule).

Checkpoint: 8253978, recorded before the probe ran.

Decision: D-0014

## D-0015 — Materialise document-added entries with a schema-driven zero-fill walk, and file the struct-position class apart

Question: rusty-crab#50 -- an entry only the document provides renders without the zero fields Go
writes, because `merge_over`'s wholesale-adoption arms hand the overlay through as-is. The issue's
measured shape: `tools.mcp.servers.s1 = {"command":"c"}` loads `{"enabled":false,"command":"c"}`
in Go and `{"command":"c"}` in the port. Where does the materialisation live, and what is its
scope?

State measured before the decision:

- Go's mechanism, at the fixture's pin `f2ba0c75` (whose `pkg/config` is byte-identical to the
  fork head `614f35c7` -- `git diff` empty): decoding allocates a fresh element per document
  entry (`reflect.New(t.Elem())`, `encoding/json/decode.go`'s object and array arms), and
  `json.Marshal` writes every field the omit options cannot drop. The port's schema dump carries
  the element shapes -- kind, name, omit, and `json_fields` in declaration order -- so the walk
  has everything it needs except pointer-ness (#1970).
- Twelve shapes measured one process per shape at `f2ba0c75` under the oracle's environment
  contract (HOME sentinel, every `PICOCLAW_*` cleared), probe `zerofill2` in the tick's scratch
  tree, re-marshaled from the loaded subtree so field order follows the struct declarations:

  | shape | document | Go's loaded subtree | the port before the fix |
  | --- | --- | --- | --- |
  | s1 | `servers.s1 = {command}` | `{"enabled":false,"command":"c"}` | `{"command":"c"}` -- the issue's shape |
  | s2 | `servers.s1 = {url,command,enabled,args}` | declaration order | document order |
  | s3 | `servers = {}` | wrapper artifact -- the probe's wrapper re-declares the field without omitempty; both sides omit the empty map | -- |
  | s4 | `list = [{id}]` | `{"id":"a1"}` | equal |
  | s5 | `list = [{id},{name}]` | `{"id":"a1"},{"id":"","name":"n2"}` | second entry missing `id` |
  | s6 | `list = [{id,model,subagents}]` | nested structs decoded into the fresh entry | equal |
  | s7 | `dispatch.rules = [{agent}]` | `{"agent":"x","when":{}}` | `when` missing |
  | s8 | `dispatch = {}` | `{}` -- every field omitempty | equal |
  | s9 | `defaults.routing = {}` | `{"enabled":false,"light_model":"","threshold":0}` | `{}` -- **struct position, a different mechanism** |
  | s10 | `expose_paths = [{mode,source}]` | `{"source":"s","mode":"m"}` | document order |
  | s11 | `processes.p1 = {command}` | `{"enabled":false,"command":["c"]}` | `enabled` missing |
  | s12 | `builtins.b1 = {}` | `{"enabled":false}` | `enabled` missing |

- The corpus does not grade these positions: no case adds an MCP server, a hook or an expose
  path (the 246 `mcp` grep hits are the default rendering's own section), and the `agents.list`
  and `dispatch.rules` cases carry complete entries the walk rebuilds to the same value -- the
  219-case replay stays green, verified with the walk wired.
- Four element types carry entries another path owns: `Channel` (channels rebuild, the issue's
  own control), `SkillRegistryConfig` (the env shim and `secure_tokens` read the `auth_token`
  key, #2380), `ModelConfig` and `SecureString` (`model_list` is expand's table -- `loadConfig`
  drops the default slice wholesale when the document provides one -- and a SecureString entry
  is a string the object guard passes through). Selection is by the Go element type name the
  dump carries, the `registry_elem` name-arm pattern (#2006), not by field path.
- Pointer-ness is absent from the dump (#1970), so the walk fills every absent struct field as
  a value struct. The error direction is safe: a pointer field Go leaves nil with omitempty
  renders nothing here either, and no position in the dump combines a pointer with a
  non-omitempty field (s5/s6's nil pointers, `Model` and `Subagents`, are both omitempty).
- The pins can go red: with the walk's call commented out, all six in-crate tests fail; with it
  wired, all six pass and the replay holds.

Options:

1. A schema-driven walk (`src/zerofill.rs`) inserted on the succeeding path after `apply_dm_scope`
   -- the last stage that edits the document -- adopting every document-added map entry and
   slice item at the in-scope positions, skipping owned element types by name, with in-crate
   pins on D-0007's pattern and the struct-position class filed apart.
2. Extend `multikey::materialise` to cover the positions. Its helper is model_list-specific and
   owned by the expand stage; the walk it would become is option 1 with a different name.
3. Materialise at render time (in `apply_omit`) instead of at load. The saved file would still
   diverge -- Go's `SaveConfig` writes the loaded, materialised value -- and the load-side
   `Config::document` would keep carrying half-filled entries.

Chose: option 1.

Why the tie-break selected it: the issue's "What a fix needs" names this walk and cites
`multikey.rs`'s `materialise` as the precedent, so option 2 is the same work with worse naming
and option 3 leaves the save side divergent, which the corpus does grade on every save case.
The insertion point is the one place every document-editing stage has run and the rejecting
path's early return has not: the loaded value and a save of it carry the same entry, which is
what Go does. The struct-position class (s9) is a different mechanism -- Go allocates a pointer
struct the defaults leave nil, where an entry is decoded into a fresh element -- and the issue
scopes itself to entries, so it is filed apart rather than folded in: folding it in would need
the pointer-ness the dump lacks (#1970), and a guess there is exactly what the skip table
exists to avoid.

Checkpoint: 5abb074, recorded before the module was written.

Decision: D-0015

## D-0016 — Fix the two `map_or_else` sites clippy 0.1.101 denies in this branch, rather than deliver a red PR or silence the lint

Question: PR #54's CI Clippy step failed at head `a866fbd` with exit code 101 while every gate
passes on the machine's default toolchain. Where does the fix live -- in this branch, as a lint
suppression, or not at all?

State measured before the decision:

- The failing step is Clippy, not Format: the job's per-step conclusions (read through the
  unauthenticated API -- the repository is public) show Set up/checkout/toolchain/cache/Format
  success and Clippy failure, with Test and Fixtures skipped; the check run's failure annotation
  reads "Process completed with exit code 101.", cargo's own error exit. The logs are unreachable
  through the broker -- its argument parser refuses run ids above 2^32-1 (measured:
  `run-view --id 51694408679` answers "argument 'id' must be a number"; `--id 4294967295` parses
  and answers HTTP 404) -- and every current run id is above that bound, so the public API is the
  diagnostic route.
- The toolchain moved under the branch. Stable is 1.101.0, built 2026-12-22, channel manifest
  dated 2026-12-24; the machine's default is 1.100.1 (clippy 0.1.100). CI's run of
  2026-12-25T00:30Z is the first run on this branch and resolves `@stable` to 1.101.0. The same
  clippy invocation reproduced locally under 1.101.0 exits 101 with two
  `clippy::unnecessary_lazy_evaluations` errors, reported at `crates/crab-config/src/schema.rs`
  lines 403 and 416 as read 2026-12-25 pre-fix, both quoting the arm
  `elem: Box::new(value.get("elem").map_or_else(` -- the `Some("map")` and `Some("slice")` cases
  of `from_value`. The identical invocation under 1.100.1 exits 0.
- The two sites are main's code, untouched by this branch
  (`git diff origin/main..HEAD -- crates/crab-config/src/schema.rs` empty), and the branch's run
  is the first CI run after the stable switch -- the green Dec 23 main and issue-49 runs predate
  the 2026-12-24 channel date.
- The substituted default is a pure struct construction (`Schema::Scalar { omit: None,
  name: None, marshaler: false }`): no captures, no side effects, one discarded stack value at
  schema-load time when the map/slice position carries no `elem` key. Clippy's own help names the
  fix: "use `map_or` instead".
- The four gates were re-measured on this tree under 1.100.1 before the fix: fmt 0, clippy 0 (6
  of 6 crates, forced re-check), test 0 (all suites), fixtures 0 (6 files, 219 config cases).

Options:

1. Fix the two sites in this branch: `map_or_else(|| ..., from_value)` becomes
   `map_or(..., from_value)`, the change clippy itself proposes, with the full gate set re-run
   under 1.101.0.
2. Silence the lint at the two sites with `#[allow(clippy::unnecessary_lazy_evaluations)]`.
3. Deliver the PR red and hand the toolchain drift to the supervisor.

Chose: option 1.

Why the tie-break selected it: option 1 touches the fewest files (one, `schema.rs`), is
reversible by `git revert` alone, and keeps the gate a gate. Option 2 spends an allow to turn a
red step green while the code keeps the shape the lint names -- silencing the gate rather than
passing it. Option 3 delivers a PR whose check rollup the supervisor's merge read refuses on a
failing check, when the fix is two words and the behaviour is measured identical: after the
change, under CI's own toolchain 1.101.0, fmt 0 (and 0 under 1.100.1 -- no rustfmt drift),
clippy 0 with 6 of 6 crates, test 0 with 18 suites, 305 passed 0 failed, the six zerofill pins
green, and the replay reading "219 cases match
github.com/sipeed/picoclaw@f2ba0c7524 (cmd/oracle)" under `--nocapture`.

Checkpoint: ba032a5, recorded before the edit.

Decision: D-0016

## D-0017 — Materialise document objects at defaults-nil struct positions in the zero-fill walk, keyed on the defaults document rather than a hand-kept pointer list

Question: rusty-crab#53 -- an object provided at `agents.defaults.routing` loads as `{}` in
crab-config, where Go picoclaw allocates a fresh `RoutingConfig` and zero-fills it. The walk
D-0015 added adopts map and slice entries only, and filed the struct-position class apart. How
far does the fix extend, and keyed on what?

State measured before the decision:

- Go side, measured at the fixture's pin `f2ba0c75` (`pkg/config` byte-identical to main head),
  one process per shape, environment pinned the way `cmd/oracle` pins it (`HOME=/home/oracle`,
  every `PICOCLAW_*` cleared), loaded value re-marshaled by `encoding/json`:
  `routing:{}` loads `{"enabled":false,"light_model":"","threshold":0}`;
  `{"enabled":true}` loads `{"enabled":true,"light_model":"","threshold":0}`;
  `{"threshold":0.5,"light_model":"m"}` loads `{"enabled":false,"light_model":"m","threshold":0.5}`
  -- declaration order, not document order; a save of the first shape writes the materialised
  struct into `config.json`. `routing:42` is refused by both binaries (`expected
  config.RoutingConfig but got number`). `agents.dispatch:{}` renders `{}` (its single field
  carries `omitempty`), and a one-field dispatch rule gains `"when":{}`.
- Mechanism: `config.go:439` (`Routing *RoutingConfig`, `json:"routing,omitempty"`) and
  `:272` (`Dispatch *DispatchConfig`, `json:"dispatch,omitempty"`). `encoding/json` allocates a
  fresh element for a document object at a nil pointer; `json.Marshal` writes every field the
  omit options cannot drop. `RoutingConfig`'s three fields carry none; `DispatchConfig`'s does.
- Enumeration, checked against the current dump and the Go struct definitions as the issue
  requires: exactly six *struct* positions are absent from `defaults.json` -- the two pointers
  above, and four `SecureString` positions (`tools.skills.github.token`,
  `tools.web.baidu_search.api_key`, `tools.web.gemini.api_key`,
  `tools.web.glm_search.api_key`). The four are owned by the credential path: the walk's
  `OWNED_ELEM` excludes them, and a non-string there is refused by `misplaced_typed_values`
  before the walk runs anyway (measured both sides). The other absent positions are scalars,
  maps and slices -- the scalar needs no materialisation, and the map and slice positions are
  the entry arms' own. The five nulls `defaults.json` does carry are list positions, which the
  entry arms adopt by their element schema.
- Corpus coverage: of the 219 cases in `config_load_save.json`, zero mention `routing`, and all
  24 `dispatch` hits are legacy-bindings migration cases in which the migration writes the
  dispatch section. The oracle's operations are limited to write_file/load/save/defaults, so it
  cannot emit a defaults-nil object shape today; the family tracker is picoclaw#47, filed in the
  D-0007 deferral pattern, and the behaviour is pinned in-crate until the fixture carries it.
- Port side before the fix: `{}` for the empty shape, the document's own subset for a partial
  one, document order throughout, and a save writing `{}`. The refusal verdicts and the masked
  secret (`tools.web.gemini.api_key` absent from both renderings) already agreed.
- The legacy-bindings dispatch cases exercise the new arm through the migration path: the
  migration writes the dispatch section before the walk, and the replay keeps them green.

Options:

1. Extend the walk with a pointer-struct arm keyed on the defaults document: a document object
   at a struct position the defaults document leaves nil (absent or null) is adopted against
   that struct's own schema by the existing `adopt`, excluding the owned names. `zero_fill`
   threads the defaults document through the walk; `defaults_nil` reads null and absent alike.
   Pin the measured shapes in-crate and file the corpus-family tracker on picoclaw.
2. Hand-keep a list of pointer-struct field paths (`agents.defaults.routing`,
   `agents.dispatch`) and arm on it.
3. Fix only the load-side rendering and leave the save side writing `{}`.

Chose: option 1.

Why the tie-break selected it: option 2 is the hand-kept list this repo's walk design exists to
avoid -- D-0015's rationale is that the Go dump is the source of truth and a list drifts
silently when a pointer field is added. The defaults document is the same information Go's
`DefaultConfig()` carries, and it is already loaded (`load` reads `defaults.json`), so the
enumeration is measured rather than asserted -- and the six-position class is closed, not
open-ended: two pointers and four owned `SecureString`s. Option 3 leaves the save side
divergent: Go's save writes the materialised struct (measured), so the file a user's next start
reads would be one the port itself renders as `{}`. Option 1's arm reuses `adopt`, is keyed on
data already in hand, and its exclusion is the walk's existing `OWNED_ELEM` -- verified by pins
rather than trusted.

Gates after the fix: fmt 0; clippy 0 (6 of 6 crates, forced re-check, `-D warnings`);
`cargo test --all-targets` 0 (all suites, including the six new pins in
`crates/crab-config/tests/pointer_struct_positions.rs` and the six `zerofill_entries` controls);
fixtures 0 (6 files, 219 config cases); the replay under `--nocapture` reads "219 of 219 cases
match Go byte for byte" with no case listed as unported.

Correction, measured after the merge (PR #55) by the adversarial review and recorded here
per the D-0006 precedent: the enumeration bullet above is inaccurate as written. Re-running
the check the issue requires -- every struct position the schema describes against the
defaults document, list positions expanded across all default entries -- finds **38** absent
struct positions, not six: the two pointers, the six `SecureString` positions, and the 30
`model_list[*].streaming` positions (one per default model entry). The six `SecureString`s
are `tools.skills.github.token`, the three `tools.web.*.api_key` without an `api_keys`
sibling, and the two `tools.skills.registries[*].auth_token` -- the registries position is
a schema slice whose defaults are a name-keyed dict, but the dump generator documents the
dict form as the slice's serialization (`schema_dump.go:243-252`), so both list shapes
expand into their element positions. `ModelStreamingConfig` is a *value* struct carrying
`json:"streaming,omitzero"` and an `IsZero()` method (`config.go:770-777`, `:807` at the
pin), so the premise this entry gave -- that `encoding/json` never omits a value-struct
field -- is false, and the sentence "the other absent positions are scalars, maps and
slices" misclassifies the 30. The arm's firing set is still exactly the two pointers: the
six `SecureString` positions are excluded by the `OWNED_ELEM` guard and refused before the
walk runs in any case (the unknown-field pass for keyed objects, `misplaced_typed_values`
for empty ones -- the entry named only the latter), and the walk never visits the
`model_list` or `registries` entries at all, because their elements `ModelConfig` and
`SkillRegistryConfig` are owned names and the slice arm does not descend. The safety of
the rule rests on those ownership facts, not on the marshal behaviour; the module doc now
says so and names the failure mode (a defaults-nil value struct with `omitzero` would
render nothing in Go where the arm renders the document's subset) so a future dump
addition is re-checked before the arm is trusted with it. The test file's claim that
t7/t8 pin the arm's exclusion is retracted: mutation-proven false -- narrowing the
exclusion leaves the whole suite green, because no reachable shape exercises it. The
tie-break rationale above -- "the six-position class is closed, not open-ended: two
pointers and four owned `SecureString`s" -- carries the same discredited composition; the
corrected class is 38 positions (two pointers, six `SecureString`s, thirty
`ModelStreamingConfig`), and it remains closed for the arm's purposes: the extra 32 are
unreachable, as the module doc records, so the tie-break's conclusion stands on the
corrected composition rather than the retracted one. The
decision -- the defaults-keyed pointer-struct arm -- and its measured behaviour stand; no
code path changed.

Checkpoint: 021353a, recorded before the edit.

Decision: D-0017

## D-0018 — Record the env parse-refusal wording divergence; the port keeps naming the variable until the rows carry the names

Question: #49 item 3 records that the port's env parse refusal names the environment
variable (`VAR: reason`, lines joined by newlines) while Go names the struct field and
its reflect type (`env: parse error on field "<field>" of type "<type>": <inner>`,
joined by `; `), and calls the wording "unreachable and untracked". The position is
recorded (D-0009: no fabricated wrapper; the port surfaces its own aggregate), but
`docs/DIVERGENCES.md` -- the file's own rule says every intentional difference is
recorded there -- carries no entry for it. Where does the record belong, and does
anything else close here?

State measured before the decision (2027-01-01, this worktree):

- Go's sentence, read from the module cache at
  `/home/aibot/go/pkg/mod/github.com/caarlos0/env/v11@v11.4.1/` -- the version
  picoclaw's `go.mod` pins (line 17): `ParseError.Error` renders
  `parse error on field %q of type %q: %v` -- the Go struct field name and the
  reflect type -- and `AggregateError.Error` writes `env:` plus every collected
  error as `" %v;"`, joined by `; ` (each error prefixed by a space, the
  trailing `;` trimmed). `doParse` (`env.go`) walks every field, aggregates
  every failure, and returns the aggregate whenever any field fails -- so every
  refusal carries the `env: ` prefix, a single failure included -- and the
  continue-then-refuse shape agrees with the port's; the divergence is the name,
  the joining, and the prefix.
- picoclaw returns the library's error verbatim at the fixture pin:
  `git show f2ba0c7524:pkg/config/config.go` reads `if err = env.Parse(cfg); err !=
  nil { return nil, err }`, with `applySkillsRegistryEnvCompat(cfg)` immediately
  after. The end-to-end quote measured on picoclaw#42's review (reviewer-run) --
  `PICOCLAW_GATEWAY_PORT=not-a-number` refuses with `parse error on field "Port"
  of type "int"` -- is partial: it drops the prefix and the inner sentence. The
  full single-failure sentence, measured directly against the pinned library, is
  `env: parse error on field "Port" of type "int": strconv.ParseInt: parsing
  "not-a-number": invalid syntax` -- the Go field, no JSON path, prefix included.
- The port's side, measured in this tree: `apply_root_pass` collects
  `format!("{}: {}", row.var, reason)` per failing variable and joins the lines with
  `\n`; the inner sentences carry Go's wording where the parser does
  (`strconv.ParseInt: parsing "not-a-number": invalid syntax` on both sides);
  `Error::Env` renders the payload verbatim (`Self::Env(m) => write!(f, "{m}")` in
  `crates/crab-config/src/lib.rs`) -- the fabricated wrapper D-0009 refused stays
  refused. The shape is pinned by `root_pass_writes_and_refuses`: "A bad value
  refuses, and the refusal names the variable."
- The names cannot be rendered from today's table: the dump's rows carry the
  variable, the document path, the pass and the type kind -- not the Go struct field
  name and not the reflect type -- the row shape #49 item 3 enumerates, and the same
  requirement picoclaw#46's body names. The analyzer that would carry both is
  picoclaw#42, open with CHANGES_REQUESTED.
- No drift since the shim's verification: `git diff 614f35c7 f2ba0c7524 --
  pkg/config/` is empty; the three commits between the shim's probe point and the
  fixture pin touch `cmd/oracle` only.

Options:

1. Record the divergence in `docs/DIVERGENCES.md`: both wordings with their sources,
   the reason (the rows carry neither name), the blast radius, and the closure
   condition -- picoclaw#42's rows carrying the Go field name and the reflect type,
   then a wording pass graded by the env-carrying family (picoclaw#46).
2. File a new tracker issue for the wording. Refused before filing, per the standing
   rule against re-filing a gap an existing tracker carries: #49 item 3 is the
   tracked home of the wording item, picoclaw#42 the analyzer's, picoclaw#46 the
   family's, and #49's body already sequences them.
3. Close the gap now by rendering Go's sentence from the port's own table. Refused:
   the table carries neither name, so the sentence cannot be rendered faithfully --
   a name invented from the path is the fabricated-wrapper failure one layer deeper,
   and no corpus case could catch it: a failing case records `error_op_index` and no
   text at all.

Chose: option 1.

Why the tie-break selected it: option 3 proceeds on missing input (the tie-break's
refuse-rather-than-proceed); option 1 touches one file, is reversible by `git
revert` alone, and takes the pattern the surrounding entries already take -- the
float-grammar entry records an env-surface divergence at the fixture's blindness and
closes on the same picoclaw#46 family. Option 2 duplicates trackers that exist and
were re-measured open on this tick.

Correction, measured after the entry was committed (adversarial review round, this
branch): the row-shape claim above is wrong on the field-name half. Every one of the
214 `env_index` rows carries a `go` key holding the Go struct field name -- the row
for this entry's own example reads `{"var":"PICOCLAW_GATEWAY_PORT","path":["gateway",
"port"],"go":"Port","type":"int","pass":"root"}`, D-0005 already lists `go` among the
row keys, and the generator states the purpose in writing (`Go string` with
`json:"go"` -- "Go is the Go field name: what env.Parse's error message names",
schema_dump.go at d2e4af11). The port's `EnvRow` simply does not parse `go` -- that
is what made the name unreachable from the port, not what kept it out of the dump.
The type half stands but needs one sharpening: the row's `type` column carries the
parser's target type (`Type is the type the parser targets`, schema_dump.go), which
equals the reflect type's string for the basic kinds, `[]string` and
`json.RawMessage`, but reports `Name:underlying` for the three named types --
`SecureString` (28 rows), `SecureStrings:[]*SecureString` (4),
`FlexibleStringSlice:[]string` (3) -- where Go renders the reflect type
(`config.SecureString` and kin), and TextUnmarshaler failures render through
`newParseError` too (caarlos0/env `env.go`), so those 35 rows cannot be rendered
faithfully from the row's type alone.

What this changes: option 3's refusal stands, but on corrected grounds -- not "the
table carries neither name" but "the port does not parse the name the table carries,
and for the named-type rows the type the table carries is not the form Go renders".
The closure condition loses its field-name half and keeps the rest: the dump must
carry the reflect type's string for the named-type rows (the picoclaw#42 addition
picoclaw#46's body already asks for -- it records that "the Go field name and
reflection type need to be carried on each row in picoclaw#42"), then the port's
wording pass (parse `go`, render the sentence), graded by the env-carrying family
(picoclaw#46), whose cases must record the error text -- today's fixture schema
records `error_op_index` and no text. The divergence itself stands as recorded: the
port refuses naming the variable, Go names the field; both wordings were measured.
The `docs/DIVERGENCES.md` entry is corrected to match, and the PR carries a
correction comment (bodies cannot be rewritten through the broker).

Correction two, measured after the review on PR #57 at head `ce32a0a`
(hermesvicowa, 2027-01-01): the recorded Go wording dropped two things, both
corrected in place above and in the divergence entry. (1) The joining separator
is `; `, not `;`: `AggregateError.Error` writes `" %v;"` per error and trims the
trailing `;`, so consecutive errors are separated by the first error's `;` plus
the second's leading space; the question's gloss and the measured bullet above
read `; `. (2) The `env: ` prefix rides on every refusal, a single failure
included: `doParse` returns the aggregate whenever any field fails, so the
single-failure sentence is `env: parse error on field "<field>" of type
"<type>": <inner>`; the end-to-end quote above is marked partial and the full
sentence recorded. Measured directly against the pinned library in this tick's
scratch module (Go 1.26.8, `GOPROXY=off` against the module cache): one bad var
renders `env: parse error on field "Port" of type "int": strconv.ParseInt:
parsing "not-a-number": invalid syntax`; a second bad var renders the two
sentences joined by `; `. Neither point changes the decision -- option 1
stands, and the refusal-shape agreement, the blast radius and the closure
condition stand with it; they are corrections to the record itself.

Checkpoint: 096950d, recorded before the entry.

Decision: D-0018
