# DECISIONS

Product decisions for this repository: one entry per decision, committed in the same commit
as the change it decides, each carrying its `Decision:` trailer in that commit's message.
Ids ascend from the first free number above the union of the current checkout, `HEAD`,
`refs/heads` and `refs/remotes`; this log opens at `D-0001`. Harness work would log under
`factory/DECISIONS.md` with an `H-` id; this repository carries no harness log, so nothing
here uses one. Entries cite by function name, commit sha and CI run id rather than by
`path:line`, because a merge slides every line number in the tree under a citation.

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