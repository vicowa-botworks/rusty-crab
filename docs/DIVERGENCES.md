# Recorded divergences

Every intentional difference between this port and picoclaw's Go behaviour, with
the reason it exists. An empty list means the two are required to agree on
everything.

A divergence is recorded here **before** the code that implements it lands, in the
same pull request. A conformance failure "fixed" by changing a fixture without an
entry here is a bug, not a decision.

## Format

```
### <short name>

- Go: <what picoclaw does>, at <file:line or package>
- Rust: <what this port does instead>
- Why: <the reason Go's behaviour cannot be carried over>
- Blast radius: <who notices — existing installs, provider requests, ...>
- Recorded: <date>, <PR>
```

## Divergences

### Wording of a refused `time.Time`

- Go: marshalling a `time.Time` with a year outside `[0, 9999]`, or in a zone
  whose hour exceeds 23, fails the whole document with
  `json: error calling MarshalJSON for type *time.Time: year outside of range [0,9999]`
  (`time.appendStrictRFC3339`, reached through `json.Marshal`).
- Rust: `go_time::format_rfc3339_nano` returns `MarshalError` carrying Go's
  *inner* message; `MarshalError`'s `Display` renders it as
  `json: unsupported value: <message>`, which is Go's wording for the NaN/Inf
  family rather than for a `MarshalJSON` refusal.
- Why: `MarshalError` is one flat type shared with the unsupported-value family.
  Matching Go exactly here means a second error variant in `crab-gojson` for a
  string nothing parses.
- Blast radius: anyone printing or pattern-matching the error text. The
  observable contract -- no bytes emitted, the whole document fails -- is
  unchanged, and that is the half the conformance corpus can see.
- Recorded: 2026-10-26, #3.

Structural deviations -- a function living in a different crate than its Go
package, a module split that does not match a directory -- are not divergences in
this file as long as observable behaviour is identical. They belong in
`ARCHITECTURE.md`, next to the reason.

### Wording of a refused document type, and of a `registries` node

- Go: a JSON kind the target type cannot place fails the load, and the sentence is laid out --
  line, column, the field path in quotes when the decoder has one, the offending line quoted and
  a caret under it. Two measured instances:
  `config.json type error at line 1, column 3: expected map[string]jsontext.Value but got
  string` for a scalar at `tools.skills.registries` (picoclaw `1a4e1edf`), and
  `config.json type error at line 1, column 28 for field "telegram.enabled": expected bool but
  got string` for a string at a channel's `enabled` (picoclaw `99ea66d6`). Note the type each
  sentence names: the `registries` position says `map[string]jsontext.Value`, Go's *decoder*
  type, not the field's Go type.
- Rust: `crates/crab-config/src/schema.rs` walks the embedded schema dump and refuses at the
  first position whose kind the type cannot hold -- the same positions, the same load outcome --
  but renders `expected <type> but got <kind> at <dotted.path>` with no line, no column, no
  quoted line and no caret, and names the type as the dump knows it
  (`config.SkillsRegistriesConfig`, not `map[string]jsontext.Value`).
- Why: the layout belongs to `wrapJSONError`, which needs the byte offset of the failing token;
  this crate parses to a `Doc` and does not keep token offsets. A failing corpus case records
  `error_op_index` and no text at all, so nothing in the conformance set can pin either form --
  the refusal is graded, the sentence is not.
- Blast radius: anyone pattern-matching the error text. Which config *loads* agreed on every
  position these families measured -- the scalar and non-sequence positions, the `SecureString`
  siblings, the two flexible-slice kinds, both `registries` arms -- and the walk then generalises
  them by type instead of by case. That generalisation is what makes a blanket sentence tempting
  and unsafe at the same time: a position nobody probed is only as good as the exception rules in
  `crates/crab-config/src/schema.rs::misplaced_typed_values`, and one of those rules was exactly
  one name short (`config.AgentModelConfig`, found in review of #30 -- the port refused
  `"model": "gpt-4"`, which is what Go writes). The check that keeps the list honest is recorded
  there: the exemption set is closed against `git grep -c "func (.*) UnmarshalJSON(" -- pkg/config`
  answering eight, because every one of the eight is exempted or shape-correct by hand and a ninth
  would be a silent hole.
- Recorded: 2026-10-28, #8 round 4, as "a scalar at a document's `registries` is refused by Go
  and loads here". **Closed as a behaviour** by the strict-decode walk: the scalar, the
  `SecureString` number and the non-sequence-at-a-typed-position families all refuse here now.
  What closed it also corrected two claims this entry had made about Go. A
  `tools.skills.registries` **sequence** is not "ignored, the builtins standing at their
  defaults": `SkillsRegistriesConfig.UnmarshalJSON` (`pkg/config/config_struct.go:360`) decodes a
  sequence by merging each element over the builtin it names by `name`, so
  `[{name: clawhub, enabled: false}]` is a config that *changes* the set
  (`skills::rebuild`, and the two `a_sequence_of_skill_registries_*` cases). And the "same missing
  stage as the `SecureString` number refusal in vicowa-botworks/rusty-crab#15" it pointed at had
  already landed; the stage was missing for the other types only.




### A primary-only `agents.list[].model` is saved as an object; Go collapses it to a string

- Go: `AgentModelConfig.MarshalJSON` (`pkg/config/config.go:303-312`) returns
  `json.Marshal(m.Primary)` whenever `Fallbacks` is empty and `Primary` is not, so the object form
  of that field never reaches disk. Measured one process per shape at picoclaw `99ea66d6` on
  `{"version":2,"agents":{"list":[{"id":"a","model":{"primary":"gpt-4"}}]}}`: the migration writes
  `"version": 3` with `"model":"gpt-4"`; the same document spelled `version: 3` plus an explicit
  `SaveConfig` writes `"model":"gpt-4"` as well; and
  `{"primary":"gpt-4","fallbacks":["b"]}` keeps the object, so the collapse is conditional rather
  than a rewrite.
- Rust: the load echoes the document, so the same input is written back as
  `"model":{"primary":"gpt-4"}`. Measured at this head by loading that v2 document and reading the
  file it wrote; `version` reaches `3` on both sides, so the divergence is that one value.
- Why: the collapse belongs to Go's *marshalling* side, and the port has no typed struct there to
  hang it on -- it saves the `Doc` it loaded. The read side is already correct (#30: a bare string
  at either `agents.list[].model` or `agents.list[].subagents.model` loads, because
  `UnmarshalJSON` tries a string first), so this is asymmetric output, not a lost input form.
- Blast radius: every save path -- the migration write and any explicit save. Both files load in
  both binaries, so this is not a lockout (contrast vicowa-botworks/rusty-crab#32, where the port's
  migrated output is a config *neither* binary will read): what changes is the bytes on disk and
  therefore a fixture diff. Nothing pins it today -- no case in the 138-case fixture, and none in
  the 168-case copy pending in vicowa-botworks/picoclaw#38, spells `agents.list` at all; the
  generator writes `agents.defaults` only (`cmd/oracle/config.go`).
- Filed: vicowa-botworks/rusty-crab#33, 2026-11-06, from the review of #30. A fix has to key on the
  dump's type at the position and mirror Go's condition (non-empty primary, empty fallbacks), not
  rewrite every object that happens to carry a `primary`.
### `crates/crab-config` loads a non-mapping value *inside* a legacy skills key

- Go: `applyLegacySkillsSecurityNode` (`pkg/config/security.go:124`) decodes every value in
  the security file's `skills` mapping into a `SkillRegistryConfig`, and that decoder
  decodes into a `map[string]any`. A scalar or sequence there is a decode failure, so
  `skills: {github: ghp_direct}` is a config the shipped binary will not load.
- Rust: `skills::apply` answers a non-mapping node by ignoring it, so the file loads. The
  token really is dropped: an earlier round printed the bare scalar as a token, which made
  the port *manufacture* a credential (`auth_token: "[NOT_HERE]"`) on a config Go refuses --
  a worse divergence than the one recorded here, and fixed in #8 round 2.
- Not this entry: the `skills:` node itself being a non-mapping. That is refused on both
  sides since #10 -- `security_skills_{scalar,sequence,number}_is_refused`, with `null`
  loading because a null never asks for a mapping. This entry is only about a value *under*
  a legacy skills key, which the parent-node refusal does not reach.
- Why: the one corpus case in this area, `security_a_scalar_under_registries_loads_unchanged`,
  pins the file that *does* load -- `registries` is skipped by name before the decode, which
  is the only reason it survives. No case pins a non-`registries` key holding a scalar, so
  refusing now would be writing an error path against bytes nobody recorded, including which
  diagnostic wins when several keys are wrong.
- Blast radius: a hand-edited `.security.yml` with a typo that puts a token where a registry
  mapping belongs loads under the port with the token dropped, and is refused by the shipped
  binary. Nothing is silently rewritten -- the file is simply accepted that should not be --
  but it is the class of divergence that turns a rejected config into a running one.
- Closes with: one corpus case per shape (scalar, sequence) under a legacy skills key, then
  an error type on this pass. The `registries` skip itself stays unpinnable until then: with
  the skip removed this port still replays green, because it never reaches the refusal the
  skip exists to avoid.
- Recorded: 2026-10-27, re-scoped and restored 2026-10-28 (#10 round 3) after this head
  deleted it while the behaviour it describes was still live.

### The version probe's error has no preview block

- Go: the version probe (`config.go:1311`, `json.Unmarshal` into
  `struct { Version int }`) hands its error to `wrapJSONError` (`diagnostics.go:64`), which
  for an `UnmarshalTypeError` returns the summary line *and*, when the offset lands on a
  non-blank line, a second block: `   1 | {"version":"3"}` and a caret under the offending
  column, dimmed and colour-bolded when `diagnosticsUseColor()` says the stream is a
  terminal.
- Rust: `version_type_diagnostic` returns the summary line only. The line, the column, the
  field name, the expected type and the value word (`string`, `bool`, `number 3.5`) all
  match; the preview is absent.
- Why: the preview is a rendering decision, not a decoding one -- it depends on whether
  stderr is a TTY, and on `trimDiagnosticLine`'s windowing around the caret. The corpus
  records no error text at all (a failing case adds `error_op_index` and nothing else), so
  there is nothing to pin it against and everything to get wrong.
- Blast radius: anyone printing the error sees one line instead of two-then-two, and anyone
  pattern-matching the *first* line is unaffected. `DiagnosticSummary` in Go strips the
  preview for logs, so the summary the port does reproduce is the half Go treats as the
  message.
- Closes with: a preview renderer in `crab-config` plus a TTY probe, if anything ever needs
  the two-line form. Nothing in the port prints config errors today.
- Recorded: 2026-10-28, #11.


### `crates/crab-config` names a migration backup by the UTC date

- Go: `MakeBackup` builds the suffix from `time.Now().Format("20060102")`, and `time.Now()`
  is the **local** calendar date. `config.json.20261027.bak` is the day as the user's own
  wall clock reads it.
- Rust: `today()` derives the date from `SystemTime::now()` as UTC. The crate carries no date
  dependency and this is the only calendar date it needs, so it does the civil-from-days
  arithmetic itself.
- Why: the corpus cannot see the difference, in either direction. Config cases run with the
  environment cleared, so `TZ` is UTC in the generator as well as in the replay; and the
  eight date digits of a backup name are masked by the generator's clock rule anyway, because
  a timestamp at or after the generator process started is the code's own. A case here would
  compare `<date>` with `<date>`.
- Blast radius: only a migration writes a backup, so this is a once-per-upgrade file, and only
  for a user whose local date differs from UTC at that moment. West of UTC that is the last
  hours of the local day, and there **two migrations on consecutive local days fall inside one
  UTC day, so the second backup overwrites the first that Go would have kept** -- the one
  direction in which this loses data. East of UTC, in the first hours of the local day, the
  port names the file with the previous day instead, which only leaves more files behind than
  Go does. No config content changes, and the newest backup always exists.
- Closes with: a local-time source in `today()` -- a date dependency, or reading `TZ` and
  `/etc/localtime` -- and even then no corpus case can pin it, because the clock is masked, so
  treat this as permanent rather than deferred.
- Recorded: 2026-10-28, #9.
### A security `model_list` naming one slot two ways is decided by Go's map order

- Go: `mergeModelListsWithMap` iterates `for k, v := range secML` (`migration.go:520`), so
  when a `.security.yml` carries both spellings of the same slot -- `m1:0:` and `m1:`, each
  with its own `api_keys` -- the winner is whichever key the map hands over last. Five
  processes on one input and one binary gave `[b] [b] [a] [b] [b]`.
- Rust: the port walks the document in file order, so it is deterministically `[b]`, the key
  that comes later in the file.
- Why this is recorded rather than fixed: there is no Go behaviour to reproduce. A corpus case
  pinning either answer pins a coin flip, and it reads as a flaky test the first time the
  iterator disagrees.
- Blast radius: nobody running the port, which is the deterministic side. Anyone who tries to
  witness this shape in the corpus, or who diffs a hand-edited security file against Go and
  sees different keys for two files that look identical.
- Closes with: nothing. If Go ever sorts the iteration this becomes an ordinary merge and the
  corpus can pin it.
- Recorded: 2026-10-30, #9 round 4.

### A peer id that two `identity_links` keys both claim is decided by Go's map order

- Go: `resolveLegacyBindingLinkedID` walks `for canonical, ids := range identityLinks`
  (`pkg/config/legacy_bindings.go:250`) and returns the first canonical key whose value list holds
  one of the peer id's three candidate spellings. Give two keys the same id -- `key-one: [dup]`
  and `key-three: [other, dup]` -- and the winner is whichever key the map hands over first. Five
  processes on one input and one binary gave `key-one key-one key-three key-one key-one` for the
  same rule (probe shape `j`, 2026-11-14).
- Rust: the port walks `identity_links` in the order the file lists it, so it answers `key-one`
  every time -- the key that comes first in the document.
- Why this is recorded rather than fixed: there is no Go behaviour to reproduce. Which candidate
  *spelling* matched is deterministic -- Go builds the three into a `map[string]struct{}` and only
  tests membership -- so only *which key answers* is up for grabs, and a corpus case pinning one
  of them pins a coin flip that reads as a flaky test the first time the iterator disagrees.
- Blast radius: nobody running the port, which is the deterministic side. Anyone whose hand-edited
  `session.identity_links` has two entries claiming one peer id and who diffs a migration against
  Go: the migrated `agents.dispatch.rules[].when.sender` differs, and dispatch matches on the
  first rule that hits, so the difference can decide which agent receives the message. Also
  anyone who tries to witness this shape in the corpus.
- Closes with: nothing. If Go ever sorts the iteration this becomes an ordinary lookup, and the
  ordering this port already has is the answer the corpus would pin.
- Recorded: 2026-11-14, this PR.

### Gateway host canonicalisation of IP literals is not ported

- Go: `resolveGatewayHostFromEnv` (`pkg/config/gateway.go:54`) runs the host string through
  `netbind.NormalizeHostInput`, whose `parseHostToken` canonicalises IP literals with
  `net.ParseIP` and writes Go's own spelling back (`pkg/netbind/netbind.go:467` for the v4
  form, `:475` for v6), so a redundant literal -- a bracketed form, a non-shortest IPv6
  spelling -- comes back canonical.
- Rust: `env::normalize_host_input` passes every token that is not `*` or `localhost`
  through verbatim, names and well-formed dotted quads alike. The two refusals carry Go's
  exact strings (`netbind.go:426`, `:445` `host cannot be empty`; `:454` `host list
  contains an empty entry`) and the name path matches Go's (`canonical: host`, key
  case-folded, `netbind.go:451` onward).
- Why: `net.ParseIP`'s canonicalisation has no counterpart in the port, and no corpus case
  grades a non-canonical literal -- every gateway host in the 219-case fixture is the plain
  `localhost` -- so porting it here would be unverifiable guessing at this fixture.
- Blast radius: an install whose `PICOCLAW_GATEWAY_HOST` (or config file) carries a
  redundant IP literal gets the raw spelling back in the loaded config under the port and
  the canonical one under Go. Both name the same address, so the bind is the same and only
  the stored string differs.
- Closes with: the netbind port carrying `NormalizeHostInput`'s IP-literal branch, then a
  corpus case pinning it -- for the env path, the env-carrying family (picoclaw#46).
- Recorded: 2026-12-19, this PR.

### The workspace root never reads `PICOCLAW_HOME`

- Go: `GetHome()` (`pkg/config/envkeys.go:46`, at the fixture pin) resolves the state root
  as `PICOCLAW_HOME` when set, else `$HOME` plus picoclaw's home directory, else `"."`, and
  `DefaultConfig` builds the workspace under it.
- Rust: `defaults::default_config` takes the home as a parameter and never reads the
  environment; `load` passes the `$HOME` its caller handed it. An install that sets
  `PICOCLAW_HOME` to relocate its state gets the default workspace location under the port.
- Why: reading the environment at load time would make the replay machine-dependent -- the
  generator pins `HOME` at `/home/oracle` for every case precisely so the corpus does not
  record the machine -- so the port pushes the resolution to the caller, which the
  conformance harness controls. The cost is that the variable is inert in the port.
- Blast radius: an install that relocates its state through `PICOCLAW_HOME` loads a config
  whose workspace paths point at the default root under the port; nothing fails loudly. The
  graded surface is untouched: no case in the fixture sets the variable.
- Closes with: a caller-side `GetHome()` equivalent -- the loader honouring the variable
  when the caller has not pinned a home -- and a corpus case pinning it, which needs the
  env-carrying family (picoclaw#46) first.
- Recorded: 2026-12-19, this PR.

### Float env values parse under Rust's grammar, not `strconv.ParseFloat`'s

- Go: `strconv.ParseFloat(v, 64)`, measured one input per probe run at the local toolchain.
  Three acceptances diverge from Rust's: hexadecimal literals parse (`"0x1p-2"` and
  `"0X1P-2"` give 0.25, `"0x.8p0"` gives 0.5), underscores parse (`"1_0"` gives 10), and an
  overflowing value fails -- `"1e400"` is `value out of range`.
- Rust: `parse_float64` is `str::parse::<f64>`, which refuses the hexadecimal and
  underscore spellings as invalid float literals, and -- the sharp edge -- parses `"1e400"`
  to `inf` instead of failing. The shared refusals carry the same sentence Go does
  (`strconv.ParseFloat: parsing "0x10": invalid syntax` on both sides).
- Why: the divergence is ungradable at this fixture -- the table's only float-typed row is
  `PICOCLAW_AGENTS_DEFAULTS_TEMPERATURE`, the corpus sets it a decimal, and no case in the
  219 sets any environment variable -- so porting ParseFloat's exotic grammar would be
  unverifiable here.
- Blast radius: an install that puts an overflowing value in a float env variable gets a
  loaded config of `inf` under the port and a refused load under Go; a hexadecimal or
  underscored value is refused by the port and loaded by Go. The only float-typed field is
  a sampling temperature, so the overflow case is the one with a wrong answer, and it needs
  a value no realistic config carries.
- Closes with: the env-carrying corpus family (picoclaw#46) pinning a float row, then a port
  of ParseFloat's acceptance set -- or a decision that the table's single float row never
  needs it.
- Recorded: 2026-12-19, this PR.

### `SecureString` and `SecureStrings` env values keep their raw reference instead of resolving it

- Go: an env-bound `SecureString` reaches `SecureString.UnmarshalText`
  (`pkg/config/config_struct.go:319`), which runs the value through `fromRaw` (`:280`) and
  `resolveKey` (`:301`): a value prefixed `enc://` or `file://` goes through the credential
  resolver (`pkg/credential`, constructed from the security file's path), and a resolution
  failure fails the parse; every other value passes through unchanged. The four
  `SecureStrings:[]*SecureString` rows take the same split: caarlos0/env's `handleSlice`
  routes any element type implementing `encoding.TextUnmarshaler` through
  `parseTextUnmarshalers`, which runs `UnmarshalText` per element -- the same
  `fromRaw`/`resolveKey` path -- so a reference inside a list resolves per element too.
- Rust: `parse_value` writes the raw string into the document, so an `enc://` or `file://`
  env value lands in the loaded config as the literal reference. The four plural rows take
  the same path per element: `Ty::SecureStrings` parses through `split_comma`, which splits
  on `,` and keeps the raw elements as plain strings, unresolved.
- Why: the credential resolver is a port of its own (`pkg/credential` plus the security
  file's key material), and the conformance environment has no key for it -- no case in the
  fixture can pin a resolved value.
- Blast radius: an install whose secrets arrive as `enc://`/`file://` references through
  the environment loads a config whose token is the reference string rather than the
  secret; the marshaler masks it (`[NOT_HERE]`), so the file side looks right while the
  running config holds a string that resolves to nothing.
- Closes with: the `pkg/credential` port and an env-carrying corpus case (picoclaw#46)
  pinning a resolved secret.
- Recorded: 2026-12-19, this PR.

### `json.RawMessage` env bytes that are not JSON are refused at load time

- Go: `env.Parse` accepts any comma-separated `uint8` sequence into a `json.RawMessage`
  field -- `handleSlice` splits on `,` and runs every part, empties included, through
  `strconv.ParseUint(part, 10, 8)`, no trim and no sign -- and never looks at the bytes
  themselves. The concatenation's JSON validity surfaces at marshal time, so a value like
  `7` loads and fails at `SaveConfig`, and non-UTF-8 bytes inside a string (`34,228,34`)
  marshal verbatim. Measured at caarlos0/env v11.4.1 with a `json.RawMessage` field, one
  probe per shape.
- Rust: `parse_raw_message` accepts the same part sequence and parses the bytes into the
  `Doc` tree, refusing at load time what is not valid JSON -- including the non-UTF-8 case,
  which `Doc::String` cannot hold and Go would carry.
- Why: the port's document is the parsed `Doc`; there is no stage between load and save in
  which bytes that are not JSON could wait. The refusal is Go's marshal refusal moved one
  stage earlier, in the safe direction: the port refuses a load Go would load but never
  save.
- Blast radius: an operator setting `PICOCLAW_AGENTS_DEFAULTS_CONTEXT_MANAGER_CONFIG` -- the
  only `json.RawMessage` row -- to bytes that parse as `uint8` but are not valid JSON: Go
  loads (and fails to save), the port refuses the load. No conformance case carries an env
  value, so the corpus cannot grade it; `raw_message_accepts_what_go_accepts` pins the
  acceptance set measured above.
- Recorded: 2026-12-19, this PR.

### Non-UTF-8 env values read as unset

- Go: `env.Parse` builds its map with `toMap(os.Environ())` (caarlos0/env v11.4.1), which
  splits each entry on the first `=` without validating either side, so a `PICOCLAW_*`
  variable holding invalid UTF-8 reaches the field parser as raw bytes: measured, a `string`
  field bound to the bytes `ff fe` holds them, with no error. Go binds (or refuses the field,
  per the field's parser) the raw bytes.
- Rust: the injected lookup is `std::env::var(key).ok()` (`load` in lib.rs), and the `Lookup`
  type is `&dyn Fn(&str) -> Option<String>`: `std::env::var` fails on such a value with
  "environment variable was not valid unicode", `.ok()` turns the failure into `None`, and
  the port skips the field as unset -- measured through the lookup closure itself. The type
  cannot carry the bytes in the first place.
- Why: the port's environment boundary is UTF-8 text; a byte-carrying lookup is a change
  through the `Lookup` parameter into every parser, on a surface no corpus case can grade --
  a fixture env map is JSON text, and no JSON string carries invalid UTF-8, so the
  env-carrying family (picoclaw#46) cannot emit this shape either.
- Blast radius: an install that sets any `PICOCLAW_*` variable to invalid UTF-8 loads the
  field's default under the port, where Go binds the raw bytes (or refuses the load when the
  field's parser refuses them); nothing fails loudly. It needs an invalid byte in the
  environment.
- Closes with: a lookup carrying `OsString` through to the parser, so a non-UTF-8 value
  binds or fails as Go's does; the pin is an in-crate test, because the corpus cannot carry
  the bytes.
- Recorded: 2026-12-23, this PR.

### Float values in the `json.RawMessage` env row re-render through f64 on save

- Go: a `json.RawMessage` field holds the recorded bytes opaquely and the marshaler writes
  them verbatim: measured at caarlos0/env v11.4.1 through `load`/`save`, the bytes for `4.10`
  load with the field holding them and marshal as `4.10`; twenty `57`s marshal as
  `99999999999999999999`.
- Rust: `parse_raw_message` (D-0011) parses the same bytes into the `Doc` tree, so they
  become `Doc::Float(4.1)` and an f64 approximation of 1e20, and save re-renders them through
  the float formatter: measured through `load`/`save` at d5cdd29, the saved document holds
  `4.1` and `100000000000000000000`.
- Why: the `Doc` tree holds parsed values, not raw bytes -- there is no position in the
  document that can hold `4.10` as `4.10`. The same representation cause as the recorded
  non-UTF-8 case above: the port's value types hold UTF-8 text and parsed numbers, never the
  raw bytes Go's carry.
- Blast radius: the one `json.RawMessage` env row
  (`PICOCLAW_AGENTS_DEFAULTS_CONTEXT_MANAGER_CONFIG`): after a load binds such a value, the
  next save rewrites the number -- a trailing zero dropped, an integer beyond f64's exact
  range approximated. No case in the fixture carries an env value, so the divergence is
  ungraded until the env-carrying family (picoclaw#46) exists.
- Closes with: the env-carrying corpus family pinning the row's load+save bytes
  (picoclaw#46), then a `Doc` position that carries the raw bytes.
- Recorded: 2026-12-23, this PR.

### Env parse refusals name the variable, not the Go field

- Go: `env.Parse` refuses through caarlos0/env v11.4.1's own wording, and picoclaw
  returns it verbatim (`return nil, err` at the fixture pin, `pkg/config/config.go`).
  Every refusal carries the `env: ` prefix, a single failure included: `doParse`
  (`env.go`) collects every field failure and returns the aggregate whenever any
  field fails, and `AggregateError.Error` (module cache at
  `/home/aibot/go/pkg/mod/github.com/caarlos0/env/v11@v11.4.1/error.go`) writes
  `env:` then every error as `" %v;"` with the trailing `;` trimmed, so
  consecutive errors are joined by `; ` (each error prefixed by a space). Each
  field failure names the Go struct field and its reflect type (`ParseError.Error`),
  so one failure renders as `env: parse error on field "<field>" of type
  "<type>": <inner>` and several as `env: <first>; <second>`. Measured directly
  against the pinned library: `PICOCLAW_GATEWAY_PORT=not-a-number` alone refuses
  with `env: parse error on field "Port" of type "int": strconv.ParseInt: parsing
  "not-a-number": invalid syntax` -- the earlier picoclaw#42-review quote of
  `parse error on field "Port" of type "int"` was partial, dropping the prefix
  and the inner sentence.
- Rust: `apply_root_pass` (`crates/crab-config/src/env.rs`) collects one
  `VAR: reason` line per failing variable and joins the lines with newlines;
  `Error::Env` (`crates/crab-config/src/lib.rs`) renders the payload verbatim -- the
  fabricated wrapper D-0009 refused is not carried. The inner sentence matches Go's
  where the parser does (`strconv.ParseInt: parsing "not-a-number": invalid syntax`
  on both sides); the name does not: the port names the environment variable it
  read, Go names the struct field. Pinned by `root_pass_writes_and_refuses`, which
  asserts the refusal names the variable.
- Why: Go's sentence needs the Go field name and the reflect type on each row, and
  the generated table carries neither in renderable form: the field name rides in a
  `go` key on every row that the port's `EnvRow` does not parse, and the `type`
  column carries the parser's target type -- which equals the reflect type's string
  for the basic kinds, `[]string` and `json.RawMessage`, but reports `Name:underlying`
  for the three named types (35 rows), where Go renders the reflect type
  (`config.SecureString` and kin). Inventing the missing halves from the paths would
  be the fabricated-wrapper failure one layer deeper, and no corpus case could catch
  it: a failing case records `error_op_index` and no text at all. The recorded
  position (D-0009, D-0018) is that the port surfaces its own aggregate as-is.
- Blast radius: an install that sets an unparseable `PICOCLAW_*` value sees a
  different refusal sentence under the port at every failure count: the port names
  the variable and carries no `env: ` prefix, where Go names the field and its type
  behind the prefix, and several failures join with newlines under the port where
  Go joins with `; `. The refusal itself agrees: the load fails and no bytes are
  written on either side. The corpus cannot grade the sentence, so no case moves
  whichever way the wording goes.
- Closes with: the dump carrying the reflect type's string for the named-type rows
  (the picoclaw#42 addition picoclaw#46's body already asks for; the field-name half
  is carried today), then the port's wording pass -- parsing `go` and rendering the
  sentence -- graded by the env-carrying corpus family (picoclaw#46), whose cases
  must record the error text.
- Recorded: 2027-01-01, this PR; corrected the same day twice -- once after the
  branch's adversarial review round (the row shape) and once after the review on
  PR #57 at `ce32a0a` (the `; ` separator and the always-present `env: ` prefix;
  D-0018's correction paragraphs carry the measurements).
