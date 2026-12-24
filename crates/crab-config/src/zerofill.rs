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
//! One process per shape at picoclaw `f2ba0c75` (the corpus's pinned commit, which the
//! 1.26.9 oracle cannot build against -- see issue #50), the loader's own `loadConfig`
//! over a fresh `DefaultConfig()`, rendered with `json.MarshalIndent`. The twelve shapes
//! that exercise every in-scope map/slice position, and their LOADED subtrees:
//!
//! | shape | document | measured |
//! |---|---|---|
//! | s1 | `tools.mcp.servers` entry `{command}` | `{"command":"c","enabled":false,"args":[],"env":{},"headers":{}}` |
//! | s2 | same + `enabled` before `command` | key order is Go's declaration order, not the document's |
//! | s3 | entry `{name,transport}` | no `url` (omitempty), no `tools` (nil) |
//! | s4 | entry `{name,url,tools:["x"]}` | all present fields kept |
//! | s5 | `agents.list` entry `{id}` | `{"id":"a"}` (model/subagents are nil pointers) |
//! | s6 | same + `model.primary` | nested struct decoded into the fresh entry |
//! | s7 | `agents.dispatch.rules` entry `{agent}` | `{"agent":"x","when":{}}` -- a value struct with only omitempty fields renders `{}` |
//! | s8 | `agents.dispatch:{}` | `{}` -- DispatchConfig's only field is omitempty |
//! | s9 | `agents.defaults.routing:{}` | zero-filled (`enabled:false` ...) -- **divergent, out of scope**: a *struct position*, not an entry; see D-0015 |
//! | s10 | `hooks.builtins` entry `{}` | key order again |
//! | s11 | `isolation.expose_paths` string items | strings pass through |
//! | s12 | `hooks.processes` entry `{id}` | `{"id":"a","name":"","event":"","agent_id":"","timeout_ms":0,"workdir":"","enabled":false,"max_instances":1,"priority":0}` |
//!
//! The corpus does not grade any of these positions today (no case adds an MCP server,
//! a hook, or an expose path; its `agents.list` and `dispatch.rules` entries are
//! complete), so this walk is graded only by the in-crate pins below -- the same
//! D-0007 situation as #49's env shim.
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
/// `document` is the post-merge, post-shim document and `schema` the crate's config
/// schema; the walk descends the document's own structure, adopting entries at the
/// in-scope map/slice positions. Idempotent in effect: an entry the document already
/// spells completely is rebuilt to the same value, and a position the document does
/// not mention is untouched.
pub(crate) fn zero_fill(document: &mut Doc, schema: &Schema) {
    fill(document, schema);
}

/// Descend the document's own structure to the positions that hold entries.
fn fill(doc: &mut Doc, schema: &Schema) {
    match (doc, schema) {
        // A struct position: descend into the keys the document carries. A key the
        // document does not carry needs no work here -- merge_over has already put the
        // default in its place, and a pointer struct the defaults leave nil is the
        // struct-position gap, out of scope (D-0015).
        (Doc::Object(entries), Schema::Struct { .. }) => {
            for (key, value) in entries.iter_mut() {
                if let Some(child) = schema.field(key) {
                    fill(value, child);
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
