//! The `agents.defaults.model` → `model_name` rename, measured against Go before pinning.
//!
//! rusty-crab#44. The legacy key lives on one side of a version boundary: Go's migration renames
//! it (`migrateLegacyAgentDefaultsModel`, `pkg/config/migration.go:64`), the call sits in **every**
//! step of the ladder below the current version, and the v2→v3 step runs it unconditionally after
//! its own version probe, so a document that skips versions still meets it (`pkg/config/config.go`,
//! the `case 0`/`case 1`/`case 2` arms). The port carries the same function
//! (`migrate_legacy_agent_defaults_model`, `src/lib.rs`) from the same two steps.
//!
//! Measured one process per shape against Go picoclaw `f2ba0c75` -- the commit the conformance
//! fixture is pinned to, and whose `pkg/config` is byte-identical to main head (the intervening
//! diff touches only `cmd/oracle`), so the numbers are valid against the pinned corpus. The probe
//! pins the environment the way `cmd/oracle` does (`HOME` sentinel, every `PICOCLAW_*` cleared)
//! and snapshots the directory after each load, because on this key a load is not just a value:
//! it is a rewrite.
//!
//! ```text
//! shape                              Go's LoadConfig                     directory afterwards
//! v0 / v0 explicit, model            loads; model_name "llama-3"         config.json(v3) + .bak + .security.yml
//! v1, model                          loads; model_name "llama-3"         same
//! v2, model                          loads; model_name "llama-3"         same
//! v0 / v2, both keys                 loads; model_name "kept-name"       same
//! v2, model null                     loads; model_name ""                same
//! v2, model 42                       refuses: expected string, number    config.json only
//! v2, model object                   refuses: expected string, object    config.json only
//! v2, defaults 42                    refuses (legacy diagnostic)         config.json only
//! v2, agents 42                      refuses (legacy diagnostic)         config.json only
//! v3, model                          refuses: unknown field              config.json only
//! v2, no agents / no defaults        loads (the rename is a no-op)       config.json(v3) + .bak + .security.yml
//! ```
//!
//! The refusals are worth a word. Go validates the legacy document against
//! `legacyDiagnosticConfig` **before** the ladder, and that struct types the field as a `string`,
//! so a non-string model is refused there; the port has no such pre-pass and refuses the same
//! documents in the post-migration typed walk instead. The corpus cannot tell the two apart -- a
//! refusal is recorded by op index and directory state alone, and both implementations leave the
//! directory untouched on every shape above -- so the pins hold on both sides of the difference,
//! and the difference itself is documented here rather than left to surface as a mystery the
//! first time the two error sentences are compared.
//!
//! No corpus case mentions `agents.defaults.model` (0 of 219, scanned through every op's
//! content), so nothing on the fixture grades any of these shapes; these in-crate tests are the
//! only pins until the config-fixture bump carries scripted documents for the key. That bump
//! needs picoclaw-side oracle work first -- `cmd/oracle` has no case family that emits the shape
//! -- and the gap is filed as an issue rather than left to be discovered.

use std::collections::BTreeMap;
use std::fs;

use crab_config::Doc;

/// What one load left behind: the refusal, if there was one, the loaded value, if there was one,
/// and every file in the scratch dir afterwards with the backup date masked.
struct Observed {
    error: Option<String>,
    loaded: Option<crab_config::Config>,
    files: BTreeMap<String, String>,
}

/// Loads `body` the way the corpus does (`HOME` pinned so no `$HOME` expansion leaks in), and
/// records the verdict and the directory state afterwards.
///
/// The directory is half the verdict: a migrated document comes back with `config.json`
/// rewritten to version 3, the original bytes in `config.json.<date>.bak`, and `.security.yml`
/// written; a refused document comes back with nothing written at all. A test that reads only
/// the loaded value cannot see either half.
fn observe(body: &str) -> Observed {
    let dir = tempfile::tempdir().expect("tempdir");
    let config_path = dir.path().join("config.json");
    fs::write(&config_path, body).expect("write config.json");

    let result = crab_config::load(&config_path, "/home/oracle");
    let mut observed = Observed {
        error: result.as_ref().err().map(ToString::to_string),
        loaded: result.ok(),
        files: BTreeMap::new(),
    };

    for entry in fs::read_dir(dir.path()).expect("read the scratch dir") {
        let entry = entry.expect("dir entry");
        let name = mask_backup_date(&entry.file_name().to_string_lossy());
        let text = fs::read_to_string(entry.path()).unwrap_or_else(|_| "<binary>".to_string());
        observed.files.insert(name, text);
    }
    observed
}

/// The mask the conformance harness applies: `MakeBackup` appends a `.20060102.bak` suffix, and
/// a test that recorded the real date would disagree with itself after midnight.
fn mask_backup_date(name: &str) -> String {
    const SUFFIX: &str = ".bak";
    let Some(stem) = name.strip_suffix(SUFFIX) else {
        return name.to_string();
    };
    let digits = stem.rsplit('.').next().unwrap_or_default();
    if digits.len() == 8 && digits.bytes().all(|b| b.is_ascii_digit()) {
        let head = &stem[..stem.len() - 9];
        return format!("{head}.<date>{SUFFIX}");
    }
    name.to_string()
}

/// `agents.defaults.<key>` of a config, rendered compactly; `<absent>` when the key is not
/// there, so "the old key is gone" and "the new key is empty" read differently.
fn defaults_of(config: &crab_config::Config, key: &str) -> String {
    config
        .document
        .path(&["agents", "defaults", key])
        .map_or_else(|| "<absent>".to_string(), Doc::to_compact_json)
}

/// The rewritten `config.json`, parsed, so the assertions are about structure and not about the
/// indentation of a dump.
fn saved(obs: &Observed) -> Doc {
    let text = obs
        .files
        .get("config.json")
        .expect("config.json is on disk");
    let parsed = crab_config::from_json(text);
    assert!(
        parsed.error.is_none(),
        "the saved file must parse: {:?}",
        parsed.error
    );
    parsed.doc
}

/// The assertions every load that survives the rename shares: the new name carries the value,
/// the old key is gone, the file on disk is version 3 with the same two facts, the original
/// bytes are in the backup, and the security half was written.
fn assert_renamed(obs: &Observed, body: &str, expected_name: &str) {
    assert_eq!(
        obs.error, None,
        "the rename must not refuse: {:?}",
        obs.error
    );

    let config = obs.loaded.as_ref().expect("the load succeeded");
    assert_eq!(
        defaults_of(config, "model_name"),
        format!("{expected_name:?}"),
        "the loaded value carries the new name"
    );
    assert_eq!(
        defaults_of(config, "model"),
        "<absent>",
        "the loaded value no longer carries the legacy key"
    );

    let document = saved(obs);
    assert_eq!(
        document.path(&["version"]).and_then(Doc::as_i64),
        Some(3),
        "the file is rewritten to the current version"
    );
    assert_eq!(
        document
            .path(&["agents", "defaults", "model_name"])
            .map(Doc::to_compact_json),
        Some(format!("{expected_name:?}")),
        "the file carries the new name"
    );
    assert!(
        document.path(&["agents", "defaults", "model"]).is_none(),
        "the file no longer carries the legacy key"
    );

    assert_eq!(
        obs.files.get("config.json.<date>.bak").map(String::as_str),
        Some(body),
        "the backup holds the original bytes"
    );
    assert!(
        obs.files.contains_key(".security.yml"),
        "the migration's deferred save writes both halves: {:?}",
        obs.files.keys().collect::<Vec<_>>()
    );
}

/// The assertions every refusal shares: the load fails, and the directory is exactly what it
/// was -- no backup, no security file, and `config.json` holding the original bytes. Go's
/// refusals land before `MakeBackup`; the port's land before any write; the corpus records a
/// refusal as index plus directory state, and both halves agree.
fn assert_refused_untouched(obs: &Observed, body: &str) {
    assert!(
        obs.error.is_some(),
        "Go refuses this shape, the port must too: {body}"
    );
    assert_eq!(
        obs.files.len(),
        1,
        "only config.json may exist, got {:?}",
        obs.files.keys().collect::<Vec<_>>()
    );
    assert_eq!(
        obs.files.get("config.json").map(String::as_str),
        Some(body),
        "config.json must hold the original bytes"
    );
}

#[test]
fn a_v2_document_renames_the_legacy_key_and_rewrites_the_file() {
    assert_renamed(
        &observe(r#"{"version":2,"agents":{"defaults":{"model":"llama-3"}}}"#),
        r#"{"version":2,"agents":{"defaults":{"model":"llama-3"}}}"#,
        "llama-3",
    );
}

#[test]
fn a_v0_document_meets_the_alias_at_every_step() {
    // The alias runs in the v0 step and again in the v2 step, so a v0 document meets it twice;
    // the second trip sees the new name already present and deletes only the legacy key. Both
    // spellings of "version 0" -- the key absent and the key explicit -- take the same arm, so
    // both are measured rather than assumed identical.
    for body in [
        r#"{"agents":{"defaults":{"model":"llama-3"}}}"#,
        r#"{"version":0,"agents":{"defaults":{"model":"llama-3"}}}"#,
    ] {
        assert_renamed(&observe(body), body, "llama-3");
    }
}

#[test]
fn a_v1_document_renames_the_key_in_the_v2_step() {
    // Go's v1 arm does not call the alias; the v2 step does, unconditionally, so a v1 document
    // is renamed exactly once -- one step later than a v0 document's first trip.
    assert_renamed(
        &observe(r#"{"version":1,"agents":{"defaults":{"model":"llama-3"}}}"#),
        r#"{"version":1,"agents":{"defaults":{"model":"llama-3"}}}"#,
        "llama-3",
    );
}

#[test]
fn both_keys_present_keeps_the_stored_name_and_deletes_the_legacy_one() {
    // The measured answer to "both keys, which one wins": the stored `model_name` survives and
    // the legacy value is deleted, at both a v2 and a v0 document. A port that overwrote the
    // stored name with the legacy one would load and would not refuse -- it would silently
    // repoint the agent at the old model, which is why the value is pinned and not just the
    // verdict.
    for body in [
        r#"{"version":2,"agents":{"defaults":{"model":"old-model","model_name":"kept-name"}}}"#,
        r#"{"agents":{"defaults":{"model":"old-model","model_name":"kept-name"}}}"#,
    ] {
        assert_renamed(&observe(body), body, "kept-name");
    }
}

#[test]
fn a_null_model_loads_and_names_nothing() {
    // Go's legacy diagnostic types the field as a string, and a null decodes into it as the
    // zero value without complaint; the migration renames the null and the typed decode turns
    // it back into "". A port that treated null as a type error here would refuse a file Go
    // loads. The saved file agrees: `model_name` present and empty -- the field carries no
    // omitempty -- and `model` gone.
    // The empty name is a value, not an absence: `model_name` is pinned to the empty string
    // and `model` to `<absent>`, the two spellings the corpus keeps distinct.
    let body = r#"{"version":2,"agents":{"defaults":{"model":null}}}"#;
    assert_renamed(&observe(body), body, "");
}

#[test]
fn siblings_of_the_renamed_key_survive_it() {
    // The rename touches one key; everything else the defaults object carried must come through
    // the migration and the rewrite untouched.
    let body = r#"{"version":2,"agents":{"defaults":{"model":"llama-3","max_tokens":99}}}"#;
    let obs = observe(body);
    assert_renamed(&obs, body, "llama-3");

    let document = saved(&obs);
    assert_eq!(
        document
            .path(&["agents", "defaults", "max_tokens"])
            .and_then(Doc::as_i64),
        Some(99),
        "the sibling survives the rename"
    );
}

#[test]
fn a_document_without_the_key_migrates_past_it_untouched() {
    // The rename is a no-op with nothing to rename, and the no-op shapes still migrate and
    // rewrite like any other document below the line -- the backup and both written files are
    // part of what a no-op leaves behind.
    for body in [r#"{"version":2}"#, r#"{"version":2,"agents":{"list":[]}}"#] {
        let obs = observe(body);
        assert_eq!(
            obs.error, None,
            "the no-op must not refuse: {:?}",
            obs.error
        );

        let config = obs.loaded.as_ref().expect("the load succeeded");
        assert_eq!(
            defaults_of(config, "model"),
            "<absent>",
            "the rename invented no legacy key"
        );

        let document = saved(&obs);
        assert_eq!(
            document.path(&["version"]).and_then(Doc::as_i64),
            Some(3),
            "the file is still rewritten to the current version"
        );
        assert_eq!(
            obs.files.get("config.json.<date>.bak").map(String::as_str),
            Some(body),
            "the backup holds the original bytes"
        );
    }
}

#[test]
fn a_number_or_object_model_is_refused_and_writes_nothing() {
    // Go refuses these in the legacy diagnostic, before the ladder: the diagnostic struct types
    // the field as a string. The port refuses them in the post-migration typed walk instead.
    // The corpus records refusals by index and directory state alone, and both implementations
    // leave the directory untouched, so the pin is the verdict plus the untouched directory --
    // not the sentence.
    for body in [
        r#"{"version":2,"agents":{"defaults":{"model":42}}}"#,
        r#"{"version":2,"agents":{"defaults":{"model":{"primary":"gpt-4"}}}}"#,
    ] {
        assert_refused_untouched(&observe(body), body);
    }
}

#[test]
fn a_non_object_defaults_or_agents_is_refused_and_writes_nothing() {
    // The same refusal, one level up: the legacy diagnostic types `agents` and `defaults` as
    // structs, so a number where a section belongs is refused before anything is written. The
    // port's alias skips a section that is not an object, and the typed walk refuses the shape.
    for body in [
        r#"{"version":2,"agents":{"defaults":42}}"#,
        r#"{"version":2,"agents":42}"#,
    ] {
        assert_refused_untouched(&observe(body), body);
    }
}

#[test]
fn a_current_version_document_carrying_the_legacy_key_is_refused() {
    // The other side of the one-way door: the alias only runs below the current version, so a
    // v3 document carrying `model` reaches the strict validator as the unknown field it is.
    // The corpus has no case for this shape, and without this test the door would be unpinned
    // on both sides.
    let body = r#"{"version":3,"agents":{"defaults":{"model":"llama-3"}}}"#;
    assert_refused_untouched(&observe(body), body);
}
