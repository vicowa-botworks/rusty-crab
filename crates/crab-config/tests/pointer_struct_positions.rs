//! Pointer-struct positions the defaults leave nil materialise Go's allocation -- measured before pinning.
//!
//! rusty-crab#53, decision D-0017. `agents.defaults.routing` is a Go pointer
//! (`Routing *RoutingConfig`, `config.go:439`, `omitempty`) whose three fields carry no
//! omit option, and the defaults table has no position for it: a document that supplies
//! `{"routing":{}}` meets Go's decoder allocating a fresh element and decoding the
//! document's bytes into it, so the loaded value carries
//! `{"enabled":false,"light_model":"","threshold":0}`. The port's zero-fill walk adopted
//! only map and slice entries (D-0015), so the struct position rendered the document's
//! object as-is. `src/zerofill.rs`'s pointer-struct arm now adopts a document object at a
//! struct position the defaults document leaves nil, keyed on the defaults table rather
//! than on a hand-kept list of pointer fields.
//!
//! Measured one process per shape at Go picoclaw `f2ba0c75` -- the commit the conformance
//! fixture is pinned to -- environment pinned the way `cmd/oracle` pins it (`HOME` sentinel,
//! every `PICOCLAW_*` cleared), through `config.LoadConfig` and a re-marshal of the loaded
//! value, so field order follows the struct declarations. The port side is the same
//! `load` + `loaded_value` pair the replay grades.
//!
//! ```text
//! shape   document                                  Go's answer                                        the port before the fix
//! t1      defaults.routing = {}                     {"enabled":false,"light_model":"","threshold":0}   {} -- the issue's shape
//! t2      defaults.routing = {enabled:true}         {"enabled":true,"light_model":"",...}              {"enabled":true}
//! t3      defaults.routing = {threshold,light}      declaration order                                  document order
//! t4      defaults.routing = {threshold,light,enabled} declaration order                               document order
//! t5      t1's document, then save                  the saved file carries the materialised struct     {} -- the save side
//! t6      defaults.routing = 42                     refused                                            refused (agreement)
//! t7      tools.web.gemini.api_key = "sk-x"         api_key absent from the loaded value               absent (agreement)
//! t8      tools.web.gemini.api_key = {"bog":1}      refused                                            refused (agreement)
//! ```
//!
//! The corpus grades none of these positions: it carries zero routing cases, and the
//! oracle cannot emit one today -- the family tracker is picoclaw#47, so these pins are
//! the only statement of the behaviour until the fixture carries the shapes (D-0007's
//! deferral pattern, as #46's null pins and #50's entry pins before it). The dispatch
//! controls (`zerofill_entries`' s7/s8) are the regression controls for the new arm:
//! `agents.dispatch` is a defaults-nil struct position too, and those pins grade that the
//! arm rebuilds the complete entry to the same value.
//!
//! The class as corrected by the adversarial reviews (D-0017's correction paragraph): 38
//! *struct* positions are absent from the defaults document -- the two pointers
//! (`agents.defaults.routing`, `agents.dispatch`), six `SecureString` positions
//! (`tools.skills.github.token`, `tools.web.{baidu_search,gemini,glm_search}.api_key`,
//! and the two `tools.skills.registries[*].auth_token`, whose list-form element the
//! name-keyed defaults expand), and the 30 `model_list[*].streaming` positions. The arm's
//! firing set is the two pointers: the `SecureString` positions are excluded by the
//! `OWNED_ELEM` guard and refused before the walk runs in any case, and the walk never
//! visits the `model_list` or `registries` entries at all (their elements, `ModelConfig`
//! and `SkillRegistryConfig`, are owned names, so the slice arm does not descend). t7/t8
//! are agreement controls on the pre-walk refusals -- they do not observe the arm's
//! exclusion, which no reachable shape can exercise (mutation-proven: narrowing the
//! exclusion leaves the whole suite green).

use std::fs;
use std::path::Path;

use crab_config::Doc;

/// Loads `body` the way the corpus does (`HOME` pinned so no `$HOME` expansion leaks in) and
/// returns the loaded value the way the oracle renders it: `load` + `loaded_value`, the same
/// pair the conformance replay grades. One fresh directory per shape, as in `zerofill_entries`.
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

#[test]
fn the_issue_shape_renders_go_s_zero_filled_routing() {
    // t1: the issue's own measured shape, byte for byte. Go's decoder allocated a fresh
    // RoutingConfig and zero-filled it -- all three fields carry no omit option, so all
    // three render, in declaration order.
    let dir = tempfile::tempdir().expect("tempdir");
    let now = rendered(
        dir.path(),
        r#"{"version":3,"agents":{"defaults":{"routing":{}}}}"#,
    );
    assert_eq!(
        subtree(&now, &["agents", "defaults", "routing"]),
        r#"{"enabled":false,"light_model":"","threshold":0}"#,
        "the empty routing must render Go's zero-filled struct"
    );
}

#[test]
fn a_partial_routing_renders_the_fields_the_document_omitted() {
    // t2/t3: the document spells one or two fields; the omitted ones come back at Go's
    // zero, and the rendering follows the struct declarations, not the document's order.
    let dir = tempfile::tempdir().expect("tempdir");
    let enabled = rendered(
        dir.path(),
        r#"{"version":3,"agents":{"defaults":{"routing":{"enabled":true}}}}"#,
    );
    assert_eq!(
        subtree(&enabled, &["agents", "defaults", "routing"]),
        r#"{"enabled":true,"light_model":"","threshold":0}"#,
        "the omitted light_model and threshold must render at Go's zero"
    );

    let dir = tempfile::tempdir().expect("tempdir");
    let partial = rendered(
        dir.path(),
        r#"{"version":3,"agents":{"defaults":{"routing":{"threshold":0.5,"light_model":"m"}}}}"#,
    );
    assert_eq!(
        subtree(&partial, &["agents", "defaults", "routing"]),
        r#"{"enabled":false,"light_model":"m","threshold":0.5}"#,
        "the rendering must follow Go's declaration order"
    );
}

#[test]
fn a_full_routing_renders_in_declaration_order() {
    // t4: a complete entry spelled out of order rebuilds to the same value in declaration
    // order -- the walk's idempotence at the struct position.
    let dir = tempfile::tempdir().expect("tempdir");
    let now = rendered(
        dir.path(),
        r#"{"version":3,"agents":{"defaults":{"routing":{"threshold":0.25,"light_model":"m","enabled":true}}}}"#,
    );
    assert_eq!(
        subtree(&now, &["agents", "defaults", "routing"]),
        r#"{"enabled":true,"light_model":"m","threshold":0.25}"#,
        "the complete routing must render in Go's declaration order"
    );
}

#[test]
fn a_non_object_routing_is_refused_and_writes_nothing() {
    // t6: the refusal control. Go refuses a number at the pointer position with its typed
    // decoder; the port refuses it in the post-decode typed walk. The corpus records
    // refusals by verdict and directory state alone, and both implementations leave the
    // directory untouched, so the pin is the verdict plus the untouched directory -- not
    // the sentence.
    let dir = tempfile::tempdir().expect("tempdir");
    let body = r#"{"version":3,"agents":{"defaults":{"routing":42}}}"#;
    let config_path = dir.path().join("config.json");
    fs::write(&config_path, body).expect("write config.json");

    let err = crab_config::load(&config_path, "/home/oracle")
        .expect_err("Go refuses this shape, the port must too");
    assert!(
        matches!(err, crab_config::Error::TypeMismatch(_)),
        "the refusal must be a type mismatch, got {err:?}"
    );
    assert_eq!(
        fs::read_to_string(&config_path).expect("read config.json back"),
        body,
        "config.json must hold the original bytes"
    );
    assert_eq!(
        fs::read_dir(dir.path()).expect("readdir").count(),
        1,
        "only config.json may exist"
    );
}

#[test]
fn secure_string_positions_are_not_materialised() {
    // t7/t8: the exclusion control. The six `SecureString` struct positions are absent
    // from the defaults too, but they belong to the credential path: a string loads and
    // renders absent (Go masks it out of the JSON value), and an object is refused before
    // the walk runs -- the unknown-field pass for keyed objects, `misplaced_typed_values`
    // for empty ones. These pins grade the refusals; the walk's owned-name exclusion is
    // defense-in-depth behind them, and no reachable shape exercises it.
    let dir = tempfile::tempdir().expect("tempdir");
    let now = rendered(
        dir.path(),
        r#"{"version":3,"tools":{"web":{"gemini":{"api_key":"sk-x"}}}}"#,
    );
    assert_eq!(
        subtree(&now, &["tools", "web", "gemini", "api_key"]),
        "<absent>",
        "the credential must not render in the loaded value"
    );

    let dir = tempfile::tempdir().expect("tempdir");
    let body = r#"{"version":3,"tools":{"web":{"gemini":{"api_key":{"bog":1}}}}}"#;
    let config_path = dir.path().join("config.json");
    fs::write(&config_path, body).expect("write config.json");
    let err = crab_config::load(&config_path, "/home/oracle")
        .expect_err("Go refuses an object at a SecureString position, the port must too");
    assert!(
        matches!(err, crab_config::Error::UnknownField(_)),
        "the refusal must name the unknown field, got {err:?}"
    );
}

#[test]
fn a_saved_routing_carries_the_materialised_struct() {
    // t5: the save side of the issue's shape. The loaded value and a save of it carry the
    // same entry -- the walk runs before the save-side serialisation, so the file the
    // user's next start reads carries the materialised struct, not the document's `{}`.
    let dir = tempfile::tempdir().expect("tempdir");
    let config_path = dir.path().join("config.json");
    fs::write(
        &config_path,
        r#"{"version":3,"agents":{"defaults":{"routing":{}}}}"#,
    )
    .expect("write config.json");

    let mut config = crab_config::load(&config_path, "/home/oracle").expect("the shape must load");
    crab_config::save(&config_path, &mut config, "/home/oracle").expect("save must succeed");
    let saved = fs::read_to_string(&config_path).expect("read config.json back");

    assert_eq!(
        subtree(&saved, &["agents", "defaults", "routing"]),
        r#"{"enabled":false,"light_model":"","threshold":0}"#,
        "the saved file must carry Go's zero-filled routing"
    );
}
