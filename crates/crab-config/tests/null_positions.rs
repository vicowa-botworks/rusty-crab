//! An explicit `null` at a struct, map or slice position -- measured against Go before pinning.
//!
//! rusty-crab#46, decision D-0008 (extends D-0006's scalar guard). Go's decoder ignores a null
//! at a scalar position and at a value-struct position, nils a null into a pointer, map or
//! slice, and hands the two maps with a custom decoder their own rule
//! (`src/encoding/json/decode.go:93-95`, the store arm at `:904-908`; `ChannelsConfig`'s
//! `UnmarshalJSON` copies zero entries for a null document, so the default map survives).
//! The port's `merge_over` wrote the null through at every non-scalar position, which loaded a
//! document Go loads and then rendered `null` (or dropped the key) where Go carries the default.
//!
//! Measured one process per shape, both sides, environment pinned the way `cmd/oracle` pins it
//! (`HOME` sentinel, every `PICOCLAW_*` cleared): Go picoclaw `f2ba0c75` -- the commit the
//! conformance fixture is pinned to, whose `pkg/config` is byte-identical to main head -- and
//! the port through the same `load` + `loaded_value` pair the replay grades. 29 shapes; the
//! loaded value is what each side renders, re-marshaled the way the oracle re-marshals it:
//!
//! ```text
//! position class                     shapes                                   Go's loaded value
//! value struct (root + nested)       agents, gateway, tools, heartbeat,       the default stands
//!                                     devices, voice, session, isolation,
//!                                     events, hooks, evolution, build_info,
//!                                     subturn, tools.web
//! pointer struct                     agents.dispatch,                         nil; absent from the
//!                                     agents.defaults.routing                  rendered value
//! channel map                        channel_list                             the sixteen defaults stand
//! other maps (omitempty or no        hooks.processes, session.                nil; absent (omitempty)
//!   default in the tree)              identity_links, tools.mcp.servers        or the default
//! registries slice                   tools.skills.registries                  the defaults rebuilt
//!                                     (whole node null)
//!                                     tools.skills.registries.clawhub         the default entry cloned
//!                                       (null entry under a struct-elem slice)
//! slices                             model_list, tools.allow_read_paths,      nil; rendered per omitempty
//!                                     session.dimensions, agents.list
//! scalars                            agents.defaults.max_tokens,              the default stands (D-0006)
//!                                     agents.defaults.temperature
//! map entry                          channel_list.telegram                    the entry drops;
//!                                       the defaults around it stand
//! ```
//!
//! The pointer-struct row is worth a word: the schema dump carries no pointer-ness, and every
//! pointer-struct default in the tree is nil (`agents.dispatch` and `agents.defaults.routing`
//! are absent from the default document), so the no-op the value structs need renders
//! identically to the nil the pointer positions get -- absent either way. Measured on both
//! shapes before the fix: Go omits them, the port rendered `null`.
//!
//! No corpus case carries a null in a config.json (0 of 219, scanned through every op's
//! content), and the oracle that authors corpus cases has no null-shape family -- the gap is
//! filed as vicowa-botworks/picoclaw#45, following D-0007's deferral for the migration key.
//! These in-crate tests are the only pins until the fixture bump carries scripted documents.

use std::fs;
use std::path::Path;

use crab_config::Doc;

/// Shapes whose loaded value must come back exactly the default rendering: every value-struct
/// position (Go no-ops the null, the default stands), the two pointer-struct positions (Go nils
/// them and both are absent from the defaults), the channel map (its custom decoder copies zero
/// entries), the omitempty maps and the no-default map position (Go nils, the port's null drops
/// through `omitzero`/`omitempty` exactly as Go's nil does), the registries slice (rebuilt from
/// the baseline by the skills pass), the remaining slices, and the scalar controls (D-0006).
/// Every one measured equal to the default rendering on the Go side.
const DEFAULT_STANDS: &[(&str, &str)] = &[
    // The issue's own four measured shapes.
    ("agents null", r#"{"version":3,"agents":null}"#),
    ("gateway null", r#"{"version":3,"gateway":null}"#),
    ("session null", r#"{"version":3,"session":null}"#),
    ("channel_list null", r#"{"version":3,"channel_list":null}"#),
    // The same class at every other value-struct root.
    ("tools null", r#"{"version":3,"tools":null}"#),
    ("heartbeat null", r#"{"version":3,"heartbeat":null}"#),
    ("devices null", r#"{"version":3,"devices":null}"#),
    ("voice null", r#"{"version":3,"voice":null}"#),
    ("isolation null", r#"{"version":3,"isolation":null}"#),
    ("events null", r#"{"version":3,"events":null}"#),
    ("hooks null", r#"{"version":3,"hooks":null}"#),
    ("evolution null", r#"{"version":3,"evolution":null}"#),
    ("build_info null", r#"{"version":3,"build_info":null}"#),
    // Nested value structs, reached through an object overlay.
    (
        "subturn null",
        r#"{"version":3,"agents":{"defaults":{"subturn":null}}}"#,
    ),
    ("tools.web null", r#"{"version":3,"tools":{"web":null}}"#),
    // Pointer structs: Go nils, both defaults nil, absent either way.
    (
        "agents.dispatch null",
        r#"{"version":3,"agents":{"dispatch":null}}"#,
    ),
    (
        "agents.defaults.routing null",
        r#"{"version":3,"agents":{"defaults":{"routing":null}}}"#,
    ),
    // The custom-decoder map and the map positions whose defaults are empty or absent.
    (
        "hooks.processes null",
        r#"{"version":3,"hooks":{"processes":null}}"#,
    ),
    (
        "session.identity_links null",
        r#"{"version":3,"session":{"identity_links":null}}"#,
    ),
    (
        "tools.mcp.servers null",
        r#"{"version":3,"tools":{"mcp":{"servers":null}}}"#,
    ),
    // The registries slice, both spellings: the whole node null and a null entry under it.
    (
        "registries null",
        r#"{"version":3,"tools":{"skills":{"registries":null}}}"#,
    ),
    (
        "registries.clawhub null",
        r#"{"version":3,"tools":{"skills":{"registries":{"clawhub":null}}}}"#,
    ),
    // Slices: nil like Go, rendered per omitempty (or dropped with their struct).
    (
        "tools.allow_read_paths null",
        r#"{"version":3,"tools":{"allow_read_paths":null}}"#,
    ),
    (
        "agents.list null",
        r#"{"version":3,"agents":{"list":null}}"#,
    ),
    // The scalar controls, D-0006.
    (
        "max_tokens null",
        r#"{"version":3,"agents":{"defaults":{"max_tokens":null}}}"#,
    ),
    (
        "temperature null",
        r#"{"version":3,"agents":{"defaults":{"temperature":null}}}"#,
    ),
];

/// Loads `body` the way the corpus does (`HOME` pinned so no `$HOME` expansion leaks in) and
/// returns the loaded value the way the oracle renders it: `load` + `loaded_value`, the same
/// pair the conformance replay grades. One fresh directory per shape: a load that rewrote the
/// document would otherwise leak its backup into the next shape's view.
fn rendered(dir: &Path, body: &str) -> String {
    let config_path = dir.join("config.json");
    fs::write(&config_path, body).expect("write config.json");
    let config = crab_config::load(&config_path, "/home/oracle").expect("the shape must load");
    crab_config::loaded_value(&config.document, &crab_config::config_schema())
}

/// The default rendering: a v3 document that says nothing, loaded in the same process.
fn baseline(dir: &Path) -> String {
    rendered(dir, r#"{"version":3}"#)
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

#[test]
fn a_null_at_a_struct_or_preserving_map_position_keeps_the_default() {
    let dir = tempfile::tempdir().expect("tempdir");
    let baseline = baseline(dir.path());
    for (name, body) in DEFAULT_STANDS {
        let now = rendered(dir.path(), body);
        assert_eq!(
            now, baseline,
            "shape `{name}` must load exactly the default config, as Go loads it"
        );
    }
}

#[test]
fn a_null_slice_at_model_list_renders_the_null_go_renders() {
    // `model_list` carries no omitempty, so Go's nil comes back as the literal null --
    // measured, and the port matched it before the fix; the fix must not regress it.
    let dir = tempfile::tempdir().expect("tempdir");
    let now = rendered(dir.path(), r#"{"version":3,"model_list":null}"#);
    let doc = parsed(&now);
    assert_eq!(
        doc.path(&["model_list"])
            .map(Doc::to_compact_json)
            .as_deref(),
        Some("null"),
        "`model_list:null` must render the null, not the thirty default models"
    );
}

#[test]
fn a_null_slice_under_a_struct_drops_with_the_struct_it_sits_in() {
    // `session.dimensions:null` nils the slice; the session then renders empty and `omitempty`
    // drops the whole key -- measured on both sides, and unchanged by the fix.
    let dir = tempfile::tempdir().expect("tempdir");
    let now = rendered(dir.path(), r#"{"version":3,"session":{"dimensions":null}}"#);
    let doc = parsed(&now);
    assert!(
        doc.path(&["session"]).is_none(),
        "the emptied session must drop with omitempty, as Go renders it"
    );
}

#[test]
fn a_null_map_entry_drops_the_entry_and_leaves_the_map_alone() {
    // A null *entry* under the channel map is not the map position: measured, both sides
    // render the loaded value without the key -- the null entry does not come back as a
    // channel, and the fifteen defaults around it stand. The port matched this through the
    // wholesale assign before the fix; the fix must not regress it.
    let dir = tempfile::tempdir().expect("tempdir");
    let now = rendered(
        dir.path(),
        r#"{"version":3,"channel_list":{"telegram":null}}"#,
    );
    let doc = parsed(&now);
    assert!(
        doc.path(&["channel_list", "telegram"]).is_none(),
        "the null entry must drop the channel, as Go renders it"
    );
    // The other channels stand at their defaults -- the entry is replaced whole, the
    // map around it is not.
    let baseline_doc = parsed(&baseline(dir.path()));
    for name in ["deltachat", "discord", "slack", "whatsapp"] {
        assert_eq!(
            doc.path(&["channel_list", name]),
            baseline_doc.path(&["channel_list", name]),
            "channel `{name}` must keep its default entry"
        );
    }
}
