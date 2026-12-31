//! Zero-fill materialisation for document-added entries -- rusty-crab#50.
//!
//! Go's decoder cannot produce a half-filled entry. Decoding into a fresh element
//! (`reflect.New(t.Elem())` for a map value, `reflect.New(rt.Elem())` for a slice slot,
//! `encoding/json/decode.go`'s object and array arms) leaves every field at its zero
//! value, and `json.Marshal` then writes every field the omit options cannot drop -- so
//! a document that spells only `command` in an MCP server entry still comes back with
//! `"enabled":false`. The port's `merge_over` adopted a document-added map entry or
//! slice item whole, so the fields the document omitted never rendered.
//!
//! # What Go actually does, measured
//!
//! One process per shape at picoclaw `f2ba0c75` (the commit the conformance fixture is
//! pinned to, whose `pkg/config` is byte-identical to the fork head), through a probe
//! module that `replace`s onto a clean `git archive` tree of the pin, built
//! `GOPROXY=off` with the go1.26.9 toolchain from the module cache; the loader's own
//! `LoadConfig` over a fresh `DefaultConfig()`, environment pinned the way `cmd/oracle`
//! pins it (`HOME` at the `/home/oracle` sentinel, every `PICOCLAW_*` cleared), the
//! loaded subtree re-marshaled by `encoding/json` so field order follows the struct
//! declarations. The twelve shapes that exercise every in-scope map/slice position, and
//! their LOADED subtrees -- re-measured cell for cell on 2026-12-24, because the first
//! table this module carried disagreed with the committed D-0015 measurement:
//!
//! | shape | document | Go's loaded subtree, measured |
//! |---|---|---|
//! | s1 | `tools.mcp.servers.s1 = {command:"c"}` | `{"s1":{"enabled":false,"command":"c"}}` |
//! | s2 | same + `url,enabled,args` spelled out of declaration order | `{"s1":{"enabled":true,"command":"c","args":["a"],"url":"u"}}` -- declaration order, not document order |
//! | s3 | `tools.mcp.servers = {}` | the `servers` key is absent -- an empty map renders through the field's own `omitempty`, as it does in picoclaw |
//! | s4 | `agents.list = [{id:"a1"}]` | `[{"id":"a1"}]` |
//! | s5 | `agents.list = [{id:"a1"},{name:"n2"}]` | `[{"id":"a1"},{"id":"","name":"n2"}]` -- `id` carries no omitempty, so the zero renders |
//! | s6 | `agents.list = [{id,model:{primary},subagents}]` | `[{"id":"a1","model":"m","subagents":{"allow_agents":["b"]}}]` -- nested structs decode into the fresh entry, and `model` collapses through its marshaller |
//! | s7 | `agents.dispatch.rules = [{agent:"x"}]` | `{"rules":[{"agent":"x","when":{}}]}` -- `when` is a value struct whose every field is omitempty, so its zero renders `{}` |
//! | s8 | `agents.dispatch = {}` | `{}` -- every field of DispatchConfig is omitempty |
//! | s9 | `agents.defaults.routing = {}` | `{"enabled":false,"light_model":"","threshold":0}` -- a *struct position*: the pointer-struct arm below materialises it (rusty-crab#53, D-0017) |
//! | s10 | `isolation.expose_paths = [{mode,source}]` | `[{"source":"s","mode":"m"}]` -- declaration order; `target` omitted at zero |
//! | s11 | `hooks.processes.p1 = {command:["c"]}` | `{"p1":{"enabled":false,"command":["c"]}}` |
//! | s12 | `hooks.builtins.b1 = {}` | `{"b1":{"enabled":false}}` |
//!
//! The corpus does not grade any of these positions today (no case adds an MCP server,
//! a hook, or an expose path; its `agents.list` and `dispatch.rules` entries are
//! complete), so this walk is graded only by the in-crate pins below -- the same
//! D-0007 situation as #49's env shim. The routing shape is the exception that proved
//! the rule: #53 extended the walk to struct positions and filed the corpus family
//! tracker on picoclaw, so its pins live in `tests/pointer_struct_positions.rs`.
//!
//! # The skip table
//!
//! Four element types carry entries that another path owns, and a walk that
//! reconstructed them would drop keys that path needs:
//!
//! * `Channel` (`channel_list`) -- rebuilt by the channels path; the typed walk reads
//!   `channel_list[*].settings` and the save side reads the settings schemas.
//! * `SkillRegistryConfig` (`tools.skills.registries`) -- the env compat shim and
//!   `Config::secure_tokens` read the `auth_token` key; the save-side unmask only
//!   writes registries that carry it (memory #2380).
//! * `ModelConfig` and `SecureString` (`model_list`, its `api_keys`, `tools.web.*.api_keys`)
//!   -- the model list is the defaults' own table (expand owns it, and
//!   `loadConfig` drops the default slice wholesale when the document provides one),
//!   and a SecureString entry is a string that the object guard already passes through.
//!
//! Selection is by the Go element type name the schema dump carries, the same arm the
//! `registry_elem` null table uses (memory #2006) -- not by field path.
//!
//! # Pointer-ness
//!
//! The dump carries kind/name/omit but no pointer-ness (memory #1970), so the walk
//! cannot know whether a struct field is a pointer, and treats every absent struct
//! field as a value struct to fill. The error direction is safe: a pointer field Go
//! leaves nil with omitempty renders nothing here (omitempty drops it), and a pointer
//! field without omitempty would render `null` in Go where this walk renders the
//! struct's zeros -- no position in the current dump combines the two (the nil-pointer
//! fields s5/s6 found, `Model` and `Subagents`, are both omitempty).
//!
//! # Pointer-struct positions
//!
//! A struct *position* the defaults document leaves out is a nil pointer in Go
//! (`Routing *RoutingConfig` at `config.go:439`, `Dispatch *DispatchConfig` at
//! `:272` -- both `omitempty`, so the nil renders nothing and the port's absent key
//! agrees), and a document object at such a position meets `encoding/json` allocating
//! a fresh element and decoding the document's bytes into it: the fields the document
//! omits come back at Go's zero, in declaration order. The walk therefore adopts a
//! document object at a defaults-nil struct position against the element schema --
//! the same rebuild a map entry gets (rusty-crab#53, D-0017).
//!
//! The rule is keyed on the defaults document, not on a hand-kept list of pointer
//! fields. Verified against the current dump and the Go structs before the arm was
//! trusted -- and re-verified after two adversarial review rounds (rusty-crab#53,
//! D-0017's correction): exactly 38 *struct* positions are absent from the
//! defaults document, and the arm's firing set is the two pointers. The 38 break
//! down as:
//!
//! * the two pointers above (`RoutingConfig`, `DispatchConfig`) -- the arm's;
//! * six `SecureString` positions: `tools.skills.github.token`, the three
//!   `tools.web.*.api_key` that carry no `api_keys` sibling, and the two
//!   `tools.skills.registries[*].auth_token` -- excluded by the `OWNED_ELEM`
//!   guard, and unreachable in practice anyway: a document object at a
//!   `SecureString` position is refused before the walk runs, the unknown-field
//!   pass for keyed objects (`Error::UnknownField`) and `misplaced_typed_values`
//!   for empty ones (`Error::TypeMismatch`);
//! * the 30 `model_list[*].streaming` positions -- one per default model entry,
//!   `ModelStreamingConfig`, a *value* struct carrying `json:"streaming,omitzero"`
//!   and an `IsZero()` method (`config.go:770-777`, `:807` at the pin). The walk
//!   never visits them: `model_list`'s element is `ModelConfig`, an owned name, so
//!   the slice arm's `materialisable` guard fails and the position falls through to
//!   the no-op arm -- the walk does not descend into model entries at all.
//!
//! The two list shapes count the same way: `model_list` carries list-form defaults
//! and `tools.skills.registries` name-keyed dict-form defaults, but the dump
//! generator documents the dict form as the slice's serialization
//! (`schema_dump.go:243-252`), so both expand into their element positions. The
//! first version of this record claimed six absent positions and the second 36 --
//! both undercounts: the six conflated walk reachability with schema positions, and
//! the 36 expanded `model_list` but skipped the dict-form `registries`. The claim
//! that `encoding/json` never omits a value-struct field is false too: the dump
//! itself carries `omit="omitzero"`, and the failure mode is real -- a
//! defaults-nil *value* struct with `omitzero` renders nothing in Go when the value
//! is zero, while the arm would render the document's subset. The arm is safe
//! today because of the ownership facts above, not the marshal behaviour -- a
//! future dump that adds a defaults-nil, non-owned struct position reachable by
//! struct descent must be re-checked against this paragraph before the arm is
//! trusted with it. The other absent positions are scalars, maps and slices: the
//! scalar needs no materialisation, and the map and slice positions are the entry
//! arms' own. The five nulls the defaults table does carry are list positions
//! whose element is a scalar -- the entry arms' guard admits struct elements only,
//! so those positions pass through the walk untouched and nothing consults the
//! defaults tree for them; a struct position carrying `null` in the defaults would
//! be the same nil pointer rendered without `omitempty`, and `defaults_nil` reads
//! it as nil too.

use crate::doc::Doc;
use crate::schema::Schema;

/// Element types whose entries belong to a typed path, not to this walk.
const OWNED_ELEM: &[&str] = &[
    "Channel",
    "SkillRegistryConfig",
    "ModelConfig",
    "SecureString",
];

/// Materialise every document-added entry the schema describes.
///
/// `document` is the post-merge, post-shim document, `schema` the crate's config
/// schema, and `defaults` the defaults document the merge started from: the walk
/// descends the document's own structure, adopting entries at the in-scope
/// map/slice positions and document objects at the struct positions the defaults
/// leave nil. Idempotent in effect: an entry the document already spells completely
/// is rebuilt to the same value, and a position the document does not mention is
/// untouched.
pub(crate) fn zero_fill(document: &mut Doc, schema: &Schema, defaults: &Doc) {
    fill(document, schema, Some(defaults));
}

/// Descend the document's own structure to the positions that hold entries.
fn fill(doc: &mut Doc, schema: &Schema, defaults: Option<&Doc>) {
    // `&mut *doc`, not `doc`: the pointer-struct arm below replaces the whole `Doc`
    // through the parameter, and a tuple scrutinee would have moved it.
    match (&mut *doc, schema) {
        // A struct position the defaults document leaves nil is a Go pointer: decoding
        // a document object into it allocates a fresh element and decodes the
        // document's bytes into it, so the object is adopted whole -- the same rebuild
        // a map entry gets, and the fields the document omitted come back at Go's zero
        // (rusty-crab#53, D-0017). The owned element types stay out, as above: their
        // positions belong to a typed path, and no position of one is reachable here
        // anyway -- a document object at a `SecureString` position is refused before
        // the walk runs, the unknown-field pass for keyed objects and
        // `misplaced_typed_values` for empty ones.
        (Doc::Object(_), Schema::Struct { name, .. })
            if defaults_nil(defaults) && !matches!(name, Some(n) if OWNED_ELEM.contains(n)) =>
        {
            let taken = std::mem::replace(doc, Doc::Null);
            *doc = adopt(taken, schema);
        }
        // A struct position: descend into the keys the document carries. A key the
        // document does not carry needs no work here -- merge_over has already put the
        // default in its place.
        (Doc::Object(entries), Schema::Struct { .. }) => {
            for (key, value) in entries.iter_mut() {
                if let Some(child) = schema.field(key) {
                    let child_defaults = defaults.and_then(|d| d.get(key));
                    fill(value, child, child_defaults);
                }
            }
        }
        // A map or slice position with materialisable entries: Go decoded every item
        // it was given into a fresh zero element, so the entry -- not the container --
        // is what gets adopted.
        (Doc::Object(entries), Schema::Map { elem, .. }) if materialisable(elem) => {
            for value in entries.iter_mut().map(|(_, v)| v) {
                let taken = std::mem::replace(value, Doc::Null);
                *value = adopt(taken, elem);
            }
        }
        (Doc::Array(items), Schema::Slice { elem, .. }) if materialisable(elem) => {
            for item in items.iter_mut() {
                let taken = std::mem::replace(item, Doc::Null);
                *item = adopt(taken, elem);
            }
        }
        // Scalars, and the owned positions, pass through.
        _ => {}
    }
}

/// Whether the defaults document leaves this position nil -- absent, or null.
///
/// A struct position renders nothing in the defaults when the Go field is a nil
/// pointer with `omitempty` -- both of today's are, routing and dispatch -- and
/// renders `null` when it is a nil pointer without one; either way Go allocates a
/// fresh element when the document supplies an object, so both readings are nil here.
fn defaults_nil(defaults: Option<&Doc>) -> bool {
    match defaults {
        None | Some(Doc::Null) => true,
        Some(_) => false,
    }
}

/// Whether this element type's entries are this walk's to materialise.
fn materialisable(elem: &Schema) -> bool {
    matches!(elem, Schema::Struct { .. })
        && !matches!(elem.name(), Some(n) if OWNED_ELEM.contains(&n))
}

/// The value Go's fresh allocation leaves for an entry the document supplied.
///
/// The document's own bytes stand for every key it spells; every struct field the omit
/// options cannot drop and the document omitted comes back at Go's zero, in the
/// schema's field order. A document-added entry is never merged into anything that
/// precedes it, so there is nothing to preserve but the document's own keys.
fn adopt(value: Doc, schema: &Schema) -> Doc {
    match (value, schema) {
        (Doc::Object(entries), Schema::Struct { .. }) => {
            let mut out = Vec::with_capacity(entries.len());
            for field in schema.json_fields() {
                let stored = entries
                    .iter()
                    .find(|(k, _)| k == field.json)
                    .map(|(_, v)| v);
                match stored {
                    Some(v) => {
                        let child = schema
                            .field(field.json)
                            .map(|child| adopt(v.clone(), child))
                            .unwrap_or_else(|| v.clone());
                        out.push((field.json.to_string(), child));
                    }
                    // No omit option can drop it, so Go writes the zero; the document
                    // did not spell it, so the zero is the whole value.
                    None if field.omit.is_none() => {
                        let zero = match schema.field(field.json) {
                            Some(child) => zero_for(child),
                            // A field the dump does not name is not one Go copies from
                            // here -- the same rule `multikey::zero_for` records.
                            None => Doc::Null,
                        };
                        out.push((field.json.to_string(), zero));
                    }
                    // omitempty and absent: Go drops it.
                    None => {}
                }
            }
            Doc::Object(out)
        }
        (Doc::Object(entries), Schema::Map { elem, .. }) => Doc::Object(
            entries
                .iter()
                .map(|(k, v)| (k.clone(), adopt(v.clone(), elem)))
                .collect(),
        ),
        (Doc::Array(items), Schema::Slice { elem, .. }) => {
            Doc::Array(items.iter().map(|item| adopt(item.clone(), elem)).collect())
        }
        // Strings and numbers pass through: a scalar entry carries no fields to fill.
        (other, _) => other,
    }
}

/// Go's zero value for a field the element struct always writes.
///
/// A value struct marshals every non-omitempty field of its zero form, so the zero is
/// built by recursing on the empty object. A map or slice position is nil at Go's zero,
/// and a nil marshals as `null`.
fn zero_for(schema: &Schema) -> Doc {
    match schema {
        Schema::Struct { .. } => adopt(Doc::Object(Vec::new()), schema),
        // A nil map or slice renders `null` -- the position is not omitempty here, or
        // the fill would never have been reached.
        Schema::Map { .. } | Schema::Slice { .. } => Doc::Null,
        Schema::Scalar { name, .. } => match name.as_deref() {
            Some("bool") => Doc::Bool(false),
            Some("int") | Some("int64") => Doc::Int(0),
            Some("float64") => Doc::Float(0.0),
            // A raw-byte or interface holder's zero is nil, which marshals as `null`.
            Some("RawNode") | Some("json.RawMessage") | Some("any") => Doc::Null,
            _ => Doc::String(String::new()),
        },
    }
}
