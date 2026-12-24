//! Document-added entries materialise the zero fields Go writes -- measured before pinning.
//!
//! rusty-crab#50, decision D-0015. Go's decoder allocates a fresh element for every entry a
//! document provides (`reflect.New(t.Elem())` in `encoding/json/decode.go`'s object and array
//! arms) and marshals every field the omit options cannot drop, so an entry that spells only
//! `command` in `tools.mcp.servers` still comes back with `enabled:false`. The port's
//! `merge_over` adopted the entry as-is, and `src/zerofill.rs` now fills what the document left
//! unstated against the schema dump.
//!
//! Measured one process per shape at Go picoclaw `f2ba0c75` -- the commit the conformance
//! fixture is pinned to -- environment pinned the way `cmd/oracle` pins it (`HOME` sentinel,
//! every `PICOCLAW_*` cleared), through `config.LoadConfig` and a re-marshal of the loaded
//! subtree, so field order follows the struct declarations. The port side is the same
//! `load` + `loaded_value` pair the replay grades.
//!
//! ```text
//! shape                document                                   Go's loaded subtree
//! s1-mcp-add           servers.s1 = {command}                     {"enabled":false,"command":"c"}
//! s2-mcp-full          servers.s1 = {url,command,enabled,args}    declaration order, document order not
//! s3-mcp-empty         servers = {}                               wrapper artifact -- see below
//! s4-agents-list-one   list = [{id}]                               {"id":"a1"}
//! s5-agents-list-two   list = [{id},{name}]                       {"id":"a1"},{"id":"","name":"n2"}
//! s6-agents-list-nest  list = [{id,model,subagents}]              nested structs decoded into the entry
//! s7-dispatch-add      dispatch.rules = [{agent}]                 {"agent":"x","when":{}}
//! s8-dispatch-empty    dispatch = {}                               {} -- every field omitempty
//! s9-routing-empty     defaults.routing = {}                       zero-filled -- struct position, out of scope
//! s10-expose-paths     expose_paths = [{mode,source}]             {"source":"s","mode":"m"}
//! s11-hooks-processes  processes.p1 = {command}                   {"enabled":false,"command":["c"]}
//! s12-hooks-builtins   builtins.b1 = {}                            {"enabled":false}
//! ```
//!
//! Two shapes are deliberately not pinned. s3 measured `"servers":null` because the probe's
//! wrapper re-declares the field without `omitempty` and Go's nil map marshals as `null`;
//! picoclaw's own rendering omits the empty map, and so does the port -- nothing to grade.
//! s9 is a *struct position*, not an entry: Go allocates the pointer struct and zero-fills it
//! (`{"enabled":false,"light_model":"","threshold":0}`), the port renders `{}`. The issue
//! scopes the fix to map/slice entries, so the gap is filed apart and the pin would only
//! cement the divergence.
//!
//! The corpus does not grade these positions today -- no case adds an MCP server, a hook, an
//! expose path, and its `agents.list` and `dispatch.rules` entries are complete -- so these
//! pins are the only statement of the behaviour until the fixture carries the shapes
//! (D-0007's deferral pattern, as #46's null pins before it).

use std::fs;
use std::path::Path;

use crab_config::Doc;

/// Loads `body` the way the corpus does (`HOME` pinned so no `$HOME` expansion leaks in) and
/// returns the loaded value the way the oracle renders it: `load` + `loaded_value`, the same
/// pair the conformance replay grades. One fresh directory per shape, as in `null_positions`.
fn rendered(dir: &Path, body: &str) -> String {
    let config_path = dir.join("config.json");
    fs::write(&config_path, body).expect("write config.json");
    let config = crab_config::load(&config_path, "/home/oracle").expect("the shape must load");
    crab_config::loaded_value(&config.document, &crab_config::config_schema())
}

fn parsed(rendering: &str) -> Doc {
    let parsed = crab_config::from_json(rendering);
    assert!(
        parsed.error.is_none(),
        "the loaded value must parse: {:?}",
        parsed.error
    );
    parsed.doc
}

/// The compact rendering of the object at `path`, or `<absent>` when the key is not there --
/// a missing key is a divergence from the measured bytes, not a pass.
fn subtree(rendering: &str, path: &[&str]) -> String {
    parsed(rendering)
        .path(path)
        .map(Doc::to_compact_json)
        .unwrap_or_else(|| "<absent>".to_string())
}

/// The compact rendering of item `index` of the slice at `path`.
fn entry(rendering: &str, path: &[&str], index: usize) -> String {
    let doc = parsed(rendering);
    let node = doc
        .path(path)
        .unwrap_or_else(|| panic!("the position {path:?} must render"));
    let items = node
        .as_array()
        .unwrap_or_else(|| panic!("the position {path:?} must be a slice"));
    items
        .get(index)
        .unwrap_or_else(|| panic!("item {index} of {path:?} must exist"))
        .to_compact_json()
}

#[test]
fn the_issue_shape_renders_go_s_zero_filled_enabled() {
    // The issue's own measured shape, byte for byte: Go renders `enabled:false` for an entry
    // that never mentions it, and the port used to render the entry as the document spelled it.
    let dir = tempfile::tempdir().expect("tempdir");
    let now = rendered(
        dir.path(),
        r#"{"version":3,"tools":{"mcp":{"servers":{"s1":{"command":"c"}}}}}"#,
    );
    assert_eq!(
        subtree(&now, &["tools", "mcp", "servers", "s1"]),
        r#"{"enabled":false,"command":"c"}"#,
        "the document-added server entry must carry Go's zero-filled enabled"
    );
}

#[test]
fn a_full_entry_renders_in_go_s_field_order() {
    // s2: the document spells the keys out of declaration order; Go renders in declaration
    // order, and so must the port -- the walk rebuilds every adopted entry.
    let dir = tempfile::tempdir().expect("tempdir");
    let now = rendered(
        dir.path(),
        r#"{"version":3,"tools":{"mcp":{"servers":{"s1":{"url":"u","command":"c","enabled":true,"args":["a"]}}}}}"#,
    );
    assert_eq!(
        subtree(&now, &["tools", "mcp", "servers", "s1"]),
        r#"{"enabled":true,"command":"c","args":["a"],"url":"u"}"#,
        "the entry must render in Go's declaration order"
    );
}

#[test]
fn agent_entries_materialise_what_go_writes() {
    // s4/s5: `id` carries no omitempty, so a second entry that spells only `name` comes back
    // with the zero `id`. s6: nested structs decode into the fresh entry, and `model`
    // collapses through its marshaller exactly as Go's does.
    let dir = tempfile::tempdir().expect("tempdir");
    let one = rendered(
        dir.path(),
        r#"{"version":3,"agents":{"list":[{"id":"a1"}]}}"#,
    );
    assert_eq!(
        entry(&one, &["agents", "list"], 0),
        r#"{"id":"a1"}"#,
        "the complete entry must survive the walk unchanged"
    );

    let dir = tempfile::tempdir().expect("tempdir");
    let two = rendered(
        dir.path(),
        r#"{"version":3,"agents":{"list":[{"id":"a1"},{"name":"n2"}]}}"#,
    );
    assert_eq!(
        entry(&two, &["agents", "list"], 0),
        r#"{"id":"a1"}"#,
        "the first entry must survive the walk unchanged"
    );
    assert_eq!(
        entry(&two, &["agents", "list"], 1),
        r#"{"id":"","name":"n2"}"#,
        "the second entry must carry Go's zero-filled id"
    );

    let dir = tempfile::tempdir().expect("tempdir");
    let nested = rendered(
        dir.path(),
        r#"{"version":3,"agents":{"list":[{"id":"a1","model":{"primary":"m"},"subagents":{"allow_agents":["b"]}}]}}"#,
    );
    assert_eq!(
        entry(&nested, &["agents", "list"], 0),
        r#"{"id":"a1","model":"m","subagents":{"allow_agents":["b"]}}"#,
        "the nested structs must decode into the fresh entry as Go decodes them"
    );
}

#[test]
fn dispatch_rules_materialise_the_when_selector() {
    // s7: `when` carries no omitempty and is a value struct whose every field is omitempty,
    // so Go renders the zero selector as `{}`. s8: the empty dispatch itself -- every field
    // of DispatchConfig is omitempty, so `{}` is the whole rendering on both sides.
    let dir = tempfile::tempdir().expect("tempdir");
    let rules = rendered(
        dir.path(),
        r#"{"version":3,"agents":{"dispatch":{"rules":[{"agent":"x"}]}}}"#,
    );
    assert_eq!(
        entry(&rules, &["agents", "dispatch", "rules"], 0),
        r#"{"agent":"x","when":{}}"#,
        "the rule must carry Go's zero-filled when selector"
    );

    let dir = tempfile::tempdir().expect("tempdir");
    let empty = rendered(dir.path(), r#"{"version":3,"agents":{"dispatch":{}}}"#);
    assert_eq!(
        subtree(&empty, &["agents", "dispatch"]),
        "{}",
        "the empty dispatch must render as Go renders it"
    );
}

#[test]
fn expose_paths_rebuild_in_declaration_order() {
    // s10: the document spells `mode` before `source`; Go renders source, target, mode --
    // declaration order -- and the port's walk rebuilds the entry.
    let dir = tempfile::tempdir().expect("tempdir");
    let now = rendered(
        dir.path(),
        r#"{"version":3,"isolation":{"expose_paths":[{"mode":"m","source":"s"}]}}"#,
    );
    assert_eq!(
        entry(&now, &["isolation", "expose_paths"], 0),
        r#"{"source":"s","mode":"m"}"#,
        "the entry must render in Go's declaration order"
    );
}

#[test]
fn hook_entries_materialise_enabled() {
    // s11/s12: `enabled` carries no omitempty on both hook entry types, so a document-added
    // entry renders it at its zero whether the document mentions it or not.
    let dir = tempfile::tempdir().expect("tempdir");
    let processes = rendered(
        dir.path(),
        r#"{"version":3,"hooks":{"processes":{"p1":{"command":["c"]}}}}"#,
    );
    assert_eq!(
        subtree(&processes, &["hooks", "processes", "p1"]),
        r#"{"enabled":false,"command":["c"]}"#,
        "the process entry must carry Go's zero-filled enabled"
    );

    let dir = tempfile::tempdir().expect("tempdir");
    let builtins = rendered(
        dir.path(),
        r#"{"version":3,"hooks":{"builtins":{"b1":{}}}}"#,
    );
    assert_eq!(
        subtree(&builtins, &["hooks", "builtins", "b1"]),
        r#"{"enabled":false}"#,
        "the empty builtin entry must carry Go's zero-filled enabled"
    );
}
