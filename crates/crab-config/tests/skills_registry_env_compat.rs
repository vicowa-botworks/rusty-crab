//! The skills-registry env compat shim, end to end through the public
//! `load`/`save` pair -- the D-0007 pattern: picoclaw#46 (the env-carrying
//! corpus family) is open with no PR in flight, so the oracle cannot grade
//! this surface yet and the measured behaviour is pinned here instead. When
//! the family lands it grades the same shapes through the fixture, with the
//! harness half (rusty-crab#43's `with_env` in `tests/conformance.rs`)
//! already merged; that dependency is recorded on the PR rather than
//! reimplemented here -- this file's environment guard is the pin's own
//! fixture, not the replay mechanism, and the two are deliberately separate
//! (rusty-crab#43 owns replay hermeticity).
//!
//! Every expected value was measured against picoclaw `614f35c7` under the
//! oracle's own environment contract (`cmd/oracle`'s `pinConfigEnv`: `$HOME`
//! pinned to the `/home/oracle` sentinel, every `PICOCLAW_*` variable cleared,
//! then the shape's variables set), one process per shape. The probe lives in
//! the tick's scratch tree (`/tmp/plock-unclaimed-49-6VB9eI/probe`); its
//! shapes are cited here by the s-numbers D-0014's table carries.
//! `pkg/config` is byte-identical between the fixture pin `f2ba0c75` and the
//! checkout the probe ran against, so the numbers are valid against the
//! pinned corpus.
//!
//! The unit-level half of the pin -- the binding table, the parse semantics,
//! the credential bookkeeping, and the arms the load path cannot reach -- is
//! in `src/skills.rs`, which cites the same s-numbers.

use std::fs;
use std::sync::{Mutex, MutexGuard};

use crab_config::Doc;

/// The env guard for one pin: every `PICOCLAW_*` variable is removed for the
/// duration and the shape's variables are set, then everything is put back --
/// both directions, for the same reason `conformance.rs`'s guard does it: the
/// recorded bytes have to come out of a known-empty environment, and a pin
/// must not leak its variables into the next one.
///
/// The lock exists because `cargo test` runs the tests of one binary on
/// parallel threads and the environment is process-wide.
fn with_env<R>(vars: &[(&str, &str)], f: impl FnOnce() -> R) -> R {
    const PREFIX: &str = "PICOCLAW_";
    static ENV_LOCK: Mutex<()> = Mutex::new(());
    let _guard: MutexGuard<()> = ENV_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    // `vars_os` rather than `vars`: the latter panics on any non-Unicode
    // entry, which would let an unrelated variable in a runner's shell abort
    // the whole file.
    let saved: Vec<(std::ffi::OsString, std::ffi::OsString)> = std::env::vars_os()
        .filter(|(name, _)| name.to_string_lossy().starts_with(PREFIX))
        .collect();
    for (name, _) in &saved {
        std::env::remove_var(name);
    }
    let names: Vec<&str> = vars.iter().map(|(name, _)| *name).collect();
    for (name, value) in vars {
        std::env::set_var(name, value);
    }

    let out = f();

    for name in &names {
        std::env::remove_var(name);
    }
    for (name, value) in saved {
        std::env::set_var(name, value);
    }
    out
}

const V3: &str = r#"{"version":3}"#;

/// Loads `body` under `vars` and hands back the loaded config. The load runs
/// inside the guard: the shim reads the process environment, so the variables
/// have to be in place for the whole call.
fn load_with(vars: &[(&str, &str)], body: &str) -> crab_config::Config {
    with_env(vars, || {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.json");
        fs::write(&path, body).expect("write config.json");
        crab_config::load(&path, "/home/oracle").expect("the document must load")
    })
}

/// Loads, saves, and hands back the config plus the two files the save wrote.
fn save_with(vars: &[(&str, &str)], body: &str) -> (crab_config::Config, String, String) {
    with_env(vars, || {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.json");
        fs::write(&path, body).expect("write config.json");
        let mut cfg = crab_config::load(&path, "/home/oracle").expect("the document must load");
        crab_config::save(&path, &mut cfg, "/home/oracle").expect("the save must succeed");
        (
            cfg,
            fs::read_to_string(&path).expect("config.json"),
            fs::read_to_string(dir.path().join(".security.yml")).expect(".security.yml"),
        )
    })
}

/// The loaded value's `tools.skills.registries`, in the same compact JSON the
/// corpus records -- the port's own renderer, so the comparison grades the
/// bytes a fixture case would record, not an intermediate document.
fn registries_of(cfg: &crab_config::Config) -> serde_json::Value {
    let value = crab_config::loaded_value(&cfg.document, &crab_config::config_schema());
    let parsed: serde_json::Value = serde_json::from_str(&value).expect("the loaded value is JSON");
    parsed["tools"]["skills"]["registries"].clone()
}

/// The `skills:` section of a saved `.security.yml`, to the end of the file.
/// The section is where an env-bound token can land; the rest of the file is
/// pinned by `security_golden.rs` and is not this pin's surface.
fn skills_tail(security: &str) -> &str {
    security
        .find("\nskills:\n")
        .map(|at| &security[at + 1..])
        .unwrap_or_else(|| panic!("no skills section in the security file: {security}"))
}

#[test]
fn s01_a_cleared_environment_materialises_both_builtins() {
    // The neutrality shape: Go's `DefaultConfig` materialises both registries,
    // so the shim under a cleared environment writes back what the document
    // already held. This is also the shape the 219-case replay grades with the
    // environment cleared, which is why the port can carry the shim while the
    // corpus is blind to it (D-0014).
    let cfg = load_with(&[], V3);
    assert_eq!(
        registries_of(&cfg),
        serde_json::json!({
            "clawhub": {"base_url": "https://clawhub.ai", "enabled": true},
            "github": {"base_url": "https://github.com", "enabled": true}
        }),
        "the cleared environment must leave the defaults standing"
    );
}

#[test]
fn s02_enabled_zero_binds_false() {
    let cfg = load_with(&[("PICOCLAW_SKILLS_REGISTRIES_CLAWHUB_ENABLED", "0")], V3);
    assert_eq!(
        registries_of(&cfg),
        serde_json::json!({
            "clawhub": {"base_url": "https://clawhub.ai", "enabled": false},
            "github": {"base_url": "https://github.com", "enabled": true}
        }),
    );
}

#[test]
fn s20_enabled_trimmed_false_binds() {
    // The trim is what separates this from s04: untrimmed, `" 0 "` is a parse
    // failure and the field would keep its default.
    let cfg = load_with(&[("PICOCLAW_SKILLS_REGISTRIES_CLAWHUB_ENABLED", " 0 ")], V3);
    assert_eq!(
        registries_of(&cfg)["clawhub"]["enabled"],
        serde_json::json!(false),
    );
}

#[test]
fn s03_enabled_trimmed_true_binds() {
    // True is also the default, so this shape cannot be told apart from s01 by
    // the value alone -- the unit pin in `src/skills.rs` is what separates the
    // trim-true arm from the ignore arm.
    let cfg = load_with(&[("PICOCLAW_SKILLS_REGISTRIES_CLAWHUB_ENABLED", " t ")], V3);
    assert_eq!(
        registries_of(&cfg)["clawhub"]["enabled"],
        serde_json::json!(true),
    );
}

#[test]
fn s04_enabled_unparseable_keeps_the_prior_value() {
    let cfg = load_with(&[("PICOCLAW_SKILLS_REGISTRIES_CLAWHUB_ENABLED", "yes")], V3);
    assert_eq!(
        registries_of(&cfg)["clawhub"]["enabled"],
        serde_json::json!(true),
        "the parse failure is ignored silently, in Go and here"
    );
}

#[test]
fn s05_base_url_binds_verbatim() {
    let cfg = load_with(
        &[(
            "PICOCLAW_SKILLS_REGISTRIES_CLAWHUB_BASE_URL",
            " https://example.test/ ",
        )],
        V3,
    );
    assert_eq!(
        registries_of(&cfg)["clawhub"]["base_url"],
        serde_json::json!(" https://example.test/ "),
        "the string rows carry no trim: the spaces are part of the value"
    );
}

#[test]
fn s08_timeout_trimmed_binds_the_number() {
    let cfg = load_with(
        &[("PICOCLAW_SKILLS_REGISTRIES_CLAWHUB_TIMEOUT", " 45 ")],
        V3,
    );
    assert_eq!(
        registries_of(&cfg)["clawhub"]["timeout"],
        serde_json::json!(45)
    );
}

#[test]
fn s09_timeout_unparseable_leaves_no_key() {
    let cfg = load_with(&[("PICOCLAW_SKILLS_REGISTRIES_CLAWHUB_TIMEOUT", "abc")], V3);
    assert_eq!(registries_of(&cfg)["clawhub"].get("timeout"), None);
}

#[test]
fn s10_timeout_carries_the_sign() {
    let cfg = load_with(&[("PICOCLAW_SKILLS_REGISTRIES_CLAWHUB_TIMEOUT", "+7")], V3);
    assert_eq!(
        registries_of(&cfg)["clawhub"]["timeout"],
        serde_json::json!(7)
    );
}

#[test]
fn s11_timeout_overflow_leaves_no_key() {
    let cfg = load_with(
        &[(
            "PICOCLAW_SKILLS_REGISTRIES_CLAWHUB_TIMEOUT",
            "99999999999999999999",
        )],
        V3,
    );
    assert_eq!(
        registries_of(&cfg)["clawhub"].get("timeout"),
        None,
        "the overflow is a failure, and the shim ignores failures"
    );
}

#[test]
fn s12_github_enabled_binds() {
    let cfg = load_with(&[("PICOCLAW_SKILLS_REGISTRIES_GITHUB_ENABLED", "TRUE")], V3);
    assert_eq!(
        registries_of(&cfg)["github"]["enabled"],
        serde_json::json!(true)
    );
}

#[test]
fn s13_github_proxy_binds_the_param() {
    let cfg = load_with(
        &[(
            "PICOCLAW_SKILLS_REGISTRIES_GITHUB_PROXY",
            "http://proxy.test",
        )],
        V3,
    );
    assert_eq!(
        registries_of(&cfg)["github"]["proxy"],
        serde_json::json!("http://proxy.test")
    );
}

#[test]
fn s15_the_path_rows_bind_their_params() {
    let cfg = load_with(
        &[
            ("PICOCLAW_SKILLS_REGISTRIES_CLAWHUB_SEARCH_PATH", "/sp"),
            ("PICOCLAW_SKILLS_REGISTRIES_CLAWHUB_SKILLS_PATH", "/kp"),
            ("PICOCLAW_SKILLS_REGISTRIES_CLAWHUB_DOWNLOAD_PATH", "/dp"),
        ],
        V3,
    );
    assert_eq!(
        registries_of(&cfg)["clawhub"],
        serde_json::json!({
            "base_url": "https://clawhub.ai",
            "download_path": "/dp",
            "enabled": true,
            "search_path": "/sp",
            "skills_path": "/kp"
        }),
    );
}

#[test]
fn s16_github_base_url_replaces() {
    let cfg = load_with(
        &[(
            "PICOCLAW_SKILLS_REGISTRIES_GITHUB_BASE_URL",
            "https://github.example.test",
        )],
        V3,
    );
    assert_eq!(
        registries_of(&cfg)["github"]["base_url"],
        serde_json::json!("https://github.example.test")
    );
}

#[test]
fn s19_the_size_rows_trim_and_ignore() {
    let cfg = load_with(
        &[
            ("PICOCLAW_SKILLS_REGISTRIES_CLAWHUB_MAX_ZIP_SIZE", " 1024 "),
            (
                "PICOCLAW_SKILLS_REGISTRIES_CLAWHUB_MAX_RESPONSE_SIZE",
                "notanumber",
            ),
        ],
        V3,
    );
    let clawhub = &registries_of(&cfg)["clawhub"];
    assert_eq!(clawhub["max_zip_size"], serde_json::json!(1024));
    assert_eq!(
        clawhub.get("max_response_size"),
        None,
        "the unparseable row leaves no key"
    );
}

#[test]
fn s17_the_null_wipe_stands_and_the_bind_lands_on_the_defaults() {
    // The document's `registries: null` is the D-0006/D-0008 no-op -- the
    // baseline's names at their defaults -- and the shim binds over what
    // remains. The two passes do not interfere.
    let cfg = load_with(
        &[("PICOCLAW_SKILLS_REGISTRIES_CLAWHUB_ENABLED", "0")],
        r#"{"version":3,"tools":{"skills":{"registries":null}}}"#,
    );
    assert_eq!(
        registries_of(&cfg),
        serde_json::json!({
            "clawhub": {"base_url": "https://clawhub.ai", "enabled": false},
            "github": {"base_url": "https://github.com", "enabled": true}
        }),
    );
}

#[test]
fn s18_a_custom_registry_stands_and_the_keys_render_sorted() {
    let cfg = load_with(
        &[
            (
                "PICOCLAW_SKILLS_REGISTRIES_CLAWHUB_BASE_URL",
                "https://clawhub.test",
            ),
            ("PICOCLAW_SKILLS_REGISTRIES_GITHUB_ENABLED", "f"),
        ],
        r#"{"version":3,"tools":{"skills":{"registries":{"custom":{"enabled":true}}}}}"#,
    );
    assert_eq!(
        registries_of(&cfg),
        serde_json::json!({
            "clawhub": {"base_url": "https://clawhub.test", "enabled": true},
            "custom": {"base_url": "", "enabled": true},
            "github": {"base_url": "https://github.com", "enabled": false}
        }),
    );
    // The sort is the shim's, not the renderer's: this position's schema is a
    // slice that is not a JSON array, so the marshal walks it through as it
    // stands. Grade the document order and the rendered order.
    let Doc::Object(entries) = cfg
        .document
        .path(&["tools", "skills", "registries"])
        .expect("the node")
    else {
        panic!("the registries node must be an object");
    };
    let names: Vec<&str> = entries.iter().map(|(key, _)| key.as_str()).collect();
    assert_eq!(
        names,
        vec!["clawhub", "custom", "github"],
        "the object sorts"
    );
    let value = crab_config::loaded_value(&cfg.document, &crab_config::config_schema());
    let clawhub = value.find("\"clawhub\"").expect("clawhub");
    let custom = value.find("\"custom\"").expect("custom");
    let github = value.find("\"github\"").expect("github");
    assert!(
        clawhub < custom && custom < github,
        "the rendering keeps the document's order: {value}"
    );
}

#[test]
fn s06_a_new_token_lands_masked_in_the_document_and_real_in_the_security_file() {
    // The split the `secure_tokens` contract names: the document carries the
    // mask, the list carries the real bytes, and only the security file renders
    // them.
    let (cfg, config, security) = save_with(
        &[(
            "PICOCLAW_SKILLS_REGISTRIES_CLAWHUB_AUTH_TOKEN",
            "ghp_probe1",
        )],
        V3,
    );
    assert_eq!(
        cfg.secure_tokens(),
        &[("clawhub".to_string(), "ghp_probe1".to_string())][..],
        "the list holds the real bytes the document cannot"
    );
    let parsed: serde_json::Value = serde_json::from_str(&config).expect("config.json");
    assert_eq!(
        parsed["tools"]["skills"]["registries"]["clawhub"]["auth_token"],
        serde_json::json!("[NOT_HERE]"),
        "the document carries the mask: {parsed}"
    );
    assert_eq!(
        skills_tail(&security),
        "skills:\n  registries:\n    clawhub:\n      auth_token: ghp_probe1\n",
        "the security file carries the real bytes"
    );
}

#[test]
fn s07_an_empty_token_wipes_the_key_and_the_security_entry() {
    // The document's own credential is replaced by the empty binding, and the
    // save side shows it: no key in config.json, an empty registries map in
    // `.security.yml`. The list entry has to go with the key -- see the unit
    // pin in `src/skills.rs`.
    let (cfg, config, security) = save_with(
        &[("PICOCLAW_SKILLS_REGISTRIES_CLAWHUB_AUTH_TOKEN", "")],
        r#"{"version":3,"tools":{"skills":{"registries":{"clawhub":{"enabled":true,"auth_token":"ghp_doc"}}}}}"#,
    );
    assert!(
        cfg.secure_tokens().is_empty(),
        "the list must not keep the wiped credential: {:?}",
        cfg.secure_tokens()
    );
    let parsed: serde_json::Value = serde_json::from_str(&config).expect("config.json");
    assert_eq!(
        parsed["tools"]["skills"]["registries"]["clawhub"].get("auth_token"),
        None,
        "the key must be gone: {parsed}"
    );
    assert_eq!(
        skills_tail(&security),
        "skills:\n  registries: {}\n",
        "the security file renders the empty registries"
    );
}

#[test]
fn s14_the_github_token_splits_the_same_way() {
    let (cfg, config, security) = save_with(
        &[("PICOCLAW_SKILLS_REGISTRIES_GITHUB_AUTH_TOKEN", "ghp_probe2")],
        V3,
    );
    assert_eq!(
        cfg.secure_tokens(),
        &[("github".to_string(), "ghp_probe2".to_string())][..],
    );
    let parsed: serde_json::Value = serde_json::from_str(&config).expect("config.json");
    assert_eq!(
        parsed["tools"]["skills"]["registries"]["github"]["auth_token"],
        serde_json::json!("[NOT_HERE]"),
    );
    assert_eq!(
        skills_tail(&security),
        "skills:\n  registries:\n    github:\n      auth_token: ghp_probe2\n",
    );
}
