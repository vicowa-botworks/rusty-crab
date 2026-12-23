//! The `env.Parse` binding and the `PICOCLAW_*` compat shims.
//!
//! Go's `LoadConfig` reads the environment in two places and through compatibility shims.
//! This module ports the two `env.Parse` passes, the telegram streaming shim and the
//! gateway-host resolver; the skills-registry compat shim is the one piece not ported
//! (docs/DIVERGENCES.md records why), and it remains under issue #17. The two `env.Parse`
//! calls are driven by the `env_index`
//! table the analyzer emits (see `schema.json`): one row per `env:`-tagged field, carrying
//! the variable name, the JSON path the field occupies, the Go type the parser targets, and
//! -- for a channel field -- the channel types whose settings struct carries it. The port
//! does not reflect; it interprets the table, so the two agree by construction and a field
//! the Go struct gains shows up here the day the dump is refreshed.
//!
//! ## The two passes, and why they disagree
//!
//! `env.Parse(cfg)` in `LoadConfig` (config.go:1518) binds the root rows and **refuses the
//! load** on a value it cannot parse: Go returns the library's error verbatim -- `config.go:1519`
//! is `return nil, err`, and no wrapper sentence exists in picoclaw -- and nothing after it
//! runs. The port's own aggregate wording is not yet conformance-grade (issue #17). The
//! per-channel `env.Parse(target)` in `InitChannelList`
//! (config_channel.go:750) binds the channel rows and **swallows** the same error, so a bad
//! value leaves that one field at its decoded value and the load succeeds. The table's
//! `pass` column is the whole difference; [`apply_root_pass`] and [`apply_channel_pass`] are
//! the same walk with opposite failure policies.
//!
//! ## Empty means absent
//!
//! `caarlos0/env`'s `setField` only calls its setter when the resolved value is non-empty,
//! so a variable that is unset *and* one that is set to the empty string both leave the
//! field at whatever the file said. The passes here treat the two identically: they skip an
//! empty value. The shims are different -- they read `os.LookupEnv` and act on presence --
//! so [`apply_telegram_streaming_shim`] parses an empty value and lets the parse fail rather
//! than skipping it, which is what Go does.
//!
//! ## Hermeticity
//!
//! The functions take a `Lookup` rather than reading `std::env` themselves, so a unit test
//! can hand them a map and stay independent of the process environment. The loader wires the
//! real environment through; the conformance harness restricts every `PICOCLAW_*` name for
//! the duration of a load (PR #43's `with_env`), which is what makes a replay with no `env`
//! map inert rather than machine-dependent.

use crate::doc::Doc;
use std::sync::OnceLock;

/// How a variable is read: `Some(value)` when set (possibly to the empty string), `None`
/// when unset. This is Go's `os.LookupEnv` collapsed to an `Option`, which is all the passes
/// need -- they distinguish set-but-empty from unset only by the empty value itself.
pub type Lookup<'a> = &'a dyn Fn(&str) -> Option<String>;

/// Which of the two `env.Parse` calls binds a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pass {
    /// `env.Parse(cfg)` in `LoadConfig`: a bad value refuses the load.
    Root,
    /// The per-channel `env.Parse(target)` in `InitChannelList`: a bad value is swallowed.
    Channel,
}

/// The Go type a row's parser targets. The spelling is the dump's, so an unknown one is a
/// dump that moved and a refresh that was never done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ty {
    String,
    Bool,
    Int,
    Int64,
    Float64,
    /// `[]string`: split on the separator, each part a string verbatim.
    StrSlice,
    /// `FlexibleStringSlice`: its own `UnmarshalText`, which trims and drops empties.
    FlexSlice,
    /// `SecureString`: masked by its own marshaler, so the value never reaches the document.
    SecureString,
    /// `SecureStrings`: a comma-split list of masked values.
    SecureStrings,
    /// `json.RawMessage`: split on the separator, each part a `uint8` byte; the bytes are
    /// parsed as JSON (see [`parse_raw_message`]).
    RawMessage,
}

impl Ty {
    fn from_dump(s: &str) -> Ty {
        match s {
            "string" => Ty::String,
            "bool" => Ty::Bool,
            "int" => Ty::Int,
            "int64" => Ty::Int64,
            "float64" => Ty::Float64,
            "[]string" => Ty::StrSlice,
            "FlexibleStringSlice:[]string" => Ty::FlexSlice,
            "SecureString" => Ty::SecureString,
            "SecureStrings:[]*SecureString" => Ty::SecureStrings,
            "json.RawMessage" => Ty::RawMessage,
            other => panic!("unknown env type {other:?} in the schema dump; refresh it"),
        }
    }
}

/// One `env:`-tagged field, as the analyzer recorded it.
#[derive(Debug, Clone)]
pub struct EnvRow {
    pub pass: Pass,
    /// The fully resolved variable name: every ancestor's `envPrefix` included.
    pub var: String,
    /// The JSON key sequence from the document root to the field. For a channel row this is
    /// relative to the channel's `settings` object, because that is the struct the decode
    /// targets and the struct `env.Parse` walks.
    pub path: Vec<String>,
    pub ty: Ty,
    /// For a channel row: the channel types whose settings struct carries this field. Empty
    /// for a root row.
    pub channel_types: Vec<String>,
}

/// The whole `env_index`, parsed once per process.
#[derive(Debug, Clone)]
pub struct EnvTable {
    rows: Vec<EnvRow>,
}

const SCHEMA_JSON: &str = include_str!("schema.json");

impl EnvTable {
    #[must_use]
    pub fn rows(&self) -> &[EnvRow] {
        &self.rows
    }
}

/// The env table, parsed from the embedded dump and cached.
#[must_use]
pub fn env_table() -> &'static EnvTable {
    static TABLE: OnceLock<EnvTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        let value: serde_json::Value =
            serde_json::from_str(SCHEMA_JSON).expect("the embedded schema dump must be valid JSON");
        let mut rows = Vec::new();
        if let Some(items) = value.get("env_index").and_then(serde_json::Value::as_array) {
            for item in items {
                let pass = match item.get("pass").and_then(serde_json::Value::as_str) {
                    Some("root") => Pass::Root,
                    Some("channel") => Pass::Channel,
                    _ => continue,
                };
                let var = item
                    .get("var")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                let path = item
                    .get("path")
                    .and_then(serde_json::Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(serde_json::Value::as_str)
                            .map(str::to_string)
                            .collect()
                    })
                    .unwrap_or_default();
                let ty = Ty::from_dump(
                    item.get("type")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default(),
                );
                let channel_types = item
                    .get("channel_types")
                    .and_then(serde_json::Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(serde_json::Value::as_str)
                            .map(str::to_string)
                            .collect()
                    })
                    .unwrap_or_default();
                rows.push(EnvRow {
                    pass,
                    var,
                    path,
                    ty,
                    channel_types,
                });
            }
        }
        EnvTable { rows }
    })
}

// ---------------------------------------------------------------------------
// Per-type parsers. Each is the port of the parser `caarlos0/env` v11.4.1 runs for the
// field's type, error included in shape if not always in wording.
// ---------------------------------------------------------------------------

/// `strconv.ParseBool`. The accepted spellings are exactly Go's: the single characters and
/// the three casings of each word. Anything else -- including `"yes"`, `"2"`, `""` -- is an
/// error, which is what makes a bad bool a refusal on the root pass.
pub(crate) fn parse_bool(v: &str) -> Result<bool, String> {
    match v {
        "1" | "t" | "T" | "true" | "True" | "TRUE" => Ok(true),
        "0" | "f" | "F" | "false" | "False" | "FALSE" => Ok(false),
        _ => Err(format!("strconv.ParseBool: parsing {v:?}: invalid syntax")),
    }
}

/// `strconv.ParseInt(v, 10, 32)`. Base ten, optional sign, no underscores, and a value past
/// the 32-bit range is an error rather than a wrap.
fn parse_int32(v: &str) -> Result<i32, String> {
    v.parse::<i32>()
        .map_err(|_| format!("strconv.ParseInt: parsing {v:?}: invalid syntax"))
}

/// `strconv.ParseInt(v, 10, 64)`.
pub(crate) fn parse_int64(v: &str) -> Result<i64, String> {
    v.parse::<i64>()
        .map_err(|_| format!("strconv.ParseInt: parsing {v:?}: invalid syntax"))
}

/// `strconv.ParseFloat(v, 64)`. The common decimal and exponent forms agree with Go; the
/// exotic spellings (`0x1p-2`, the case variants of `inf`) are recorded in DIVERGENCES.md
/// rather than ported, because no field in the table is a float but `temperature`, and the
/// corpus sets it a decimal.
fn parse_float64(v: &str) -> Result<f64, String> {
    v.parse::<f64>()
        .map_err(|_| format!("strconv.ParseFloat: parsing {v:?}: invalid syntax"))
}

/// `handleSlice` for a `[]string` or `SecureStrings` with the default separator: split on
/// `,`, each part the element type verbatim. No trim, and empty parts are kept -- `"a,,b"`
/// is three elements, the middle one empty.
fn split_comma(value: &str) -> Doc {
    Doc::Array(
        value
            .split(',')
            .map(|part| Doc::String(part.to_string()))
            .collect(),
    )
}

/// `FlexibleStringSlice.UnmarshalText`: fold the Chinese comma into the English one, split,
/// trim each part, and drop the empties. `" a ， b "` is `["a", "b"]`; `","` is the empty
/// list, not a list with one empty string.
fn flex_slice(value: &str) -> Doc {
    let folded = value.replace('，', ",");
    Doc::Array(
        folded
            .split(',')
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .map(|part| Doc::String(part.to_string()))
            .collect(),
    )
}

/// `json.RawMessage`, which `handleSlice` treats as a `[]byte`: split on `,`, every part --
/// the empties included -- through `strconv.ParseUint(part, 10, 8)`, and the bytes handed to
/// `encoding/json`. Measured against caarlos0/env v11.4.1: base ten, no sign (`+49` is an
/// error, not 49), no trim, an empty part an error, `049` is 49. Go checks nothing about the
/// bytes themselves at `env.Parse`; the concatenation's JSON validity surfaces at marshal
/// time (`SaveConfig`). The port has no stage between load and save -- the value lands in the
/// `Doc` tree -- so it parses the bytes here and refuses what is not valid JSON: the same
/// refusal Go's marshal would make, one stage earlier. What stays divergent is recorded in
/// docs/DIVERGENCES.md.
fn parse_raw_message(value: &str) -> Result<Doc, String> {
    const REFUSED: &str = "json.RawMessage: the value does not marshal as JSON";
    let mut bytes = Vec::new();
    for part in value.split(',') {
        // strconv.ParseUint takes no sign; Rust's u8 parse would take "+49".
        if part.starts_with('+') {
            return Err(format!(
                "strconv.ParseUint: parsing {part:?}: invalid syntax"
            ));
        }
        let n = part
            .parse::<u8>()
            .map_err(|_| format!("strconv.ParseUint: parsing {part:?}: invalid syntax"))?;
        bytes.push(n);
    }
    let text = std::str::from_utf8(&bytes).map_err(|_| REFUSED.to_string())?;
    serde_json::from_str::<Doc>(text).map_err(|_| REFUSED.to_string())
}

/// Parse one env value into the `Doc` the field holds, or the reason it cannot be parsed.
fn parse_value(ty: Ty, value: &str) -> Result<Doc, String> {
    match ty {
        // A `SecureString` is written as the plain string; its marshaler masks it, so the
        // value never reaches the loaded document. An `enc://`/`file://` reference would be
        // resolved by Go's credential resolver, which the conformance environment has no
        // key for -- recorded in DIVERGENCES.md rather than ported.
        Ty::String | Ty::SecureString => Ok(Doc::String(value.to_string())),
        Ty::Bool => parse_bool(value).map(Doc::Bool),
        Ty::Int => parse_int32(value).map(|i| Doc::Int(i64::from(i))),
        Ty::Int64 => parse_int64(value).map(Doc::Int),
        Ty::Float64 => parse_float64(value).map(Doc::Float),
        Ty::StrSlice | Ty::SecureStrings => Ok(split_comma(value)),
        Ty::FlexSlice => Ok(flex_slice(value)),
        Ty::RawMessage => parse_raw_message(value),
    }
}

// ---------------------------------------------------------------------------
// Document plumbing.
// ---------------------------------------------------------------------------

/// The value at `path`, creating the objects on the way when they are missing. A Go struct
/// always has the field, so an env value for a key the file never wrote still has somewhere
/// to land; the key is appended, which for a complete document never happens.
fn path_mut<'a>(root: &'a mut Doc, path: &[&str]) -> Option<&'a mut Doc> {
    let Some((seg, rest)) = path.split_first() else {
        return Some(root);
    };
    if root.get(seg).is_none() {
        root.set(seg, Doc::Object(Vec::new()));
    }
    let child = root.get_mut_at(seg)?;
    path_mut(child, rest)
}

/// Write `value` at `path`, replacing what was there.
fn set_path(root: &mut Doc, path: &[&str], value: Doc) {
    if let Some(slot) = path_mut(root, path) {
        *slot = value;
    }
}

// ---------------------------------------------------------------------------
// The two passes.
// ---------------------------------------------------------------------------

/// `env.Parse(cfg)`: bind every root row whose variable is set to a non-empty value. A value
/// that cannot be parsed is collected, the walk continues -- Go applies the fields that do
/// parse before it reports the aggregate -- and a non-empty list is the refusal.
pub fn apply_root_pass(document: &mut Doc, table: &EnvTable, lookup: Lookup) -> Result<(), String> {
    let mut errors: Vec<String> = Vec::new();
    for row in table.rows().iter().filter(|r| r.pass == Pass::Root) {
        let Some(value) = lookup(row.var.as_str()) else {
            continue;
        };
        if value.is_empty() {
            continue;
        }
        let path: Vec<&str> = row.path.iter().map(String::as_str).collect();
        match parse_value(row.ty, &value) {
            Ok(doc) => set_path(document, &path, doc),
            Err(reason) => errors.push(format!("{}: {}", row.var, reason)),
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}

/// The per-channel `env.Parse(target)`: bind every channel row for `channel_type` whose
/// variable is set to a non-empty value. A value that cannot be parsed leaves the field at
/// its decoded value -- the error is swallowed, exactly as `InitChannelList`'s `Non-fatal`
/// comment says -- and the walk continues with the next row.
pub fn apply_channel_pass(
    settings: &mut Doc,
    channel_type: &str,
    table: &EnvTable,
    lookup: Lookup,
) {
    for row in table
        .rows()
        .iter()
        .filter(|r| r.pass == Pass::Channel && r.channel_types.iter().any(|t| t == channel_type))
    {
        let Some(value) = lookup(row.var.as_str()) else {
            continue;
        };
        if value.is_empty() {
            continue;
        }
        let path: Vec<&str> = row.path.iter().map(String::as_str).collect();
        if let Ok(doc) = parse_value(row.ty, &value) {
            set_path(settings, &path, doc);
        }
    }
}

/// `applyTelegramStreamingEnvCompat` (config_channel.go:768). It runs for every channel but
/// only acts on `*TelegramSettings`, and unlike the passes it reads `os.LookupEnv` and acts
/// on presence: an empty value is parsed and fails, which leaves the field alone rather than
/// skipping it. `Enabled` is a `ParseBool`; the two bounds are `strconv.Atoi`.
pub fn apply_telegram_streaming_shim(settings: &mut Doc, lookup: Lookup) {
    if let Some(raw) = lookup("PICOCLAW_CHANNELS_TELEGRAM_STREAMING_ENABLED") {
        if let Ok(value) = parse_bool(&raw) {
            set_path(settings, &["streaming", "enabled"], Doc::Bool(value));
        }
    }
    if let Some(raw) = lookup("PICOCLAW_CHANNELS_TELEGRAM_STREAMING_THROTTLE_SECONDS") {
        if let Ok(value) = parse_int64(&raw) {
            set_path(
                settings,
                &["streaming", "throttle_seconds"],
                Doc::Int(value),
            );
        }
    }
    if let Some(raw) = lookup("PICOCLAW_CHANNELS_TELEGRAM_STREAMING_MIN_GROWTH_CHARS") {
        if let Ok(value) = parse_int64(&raw) {
            set_path(
                settings,
                &["streaming", "min_growth_chars"],
                Doc::Int(value),
            );
        }
    }
}

// ---------------------------------------------------------------------------
// The gateway host shim.
// ---------------------------------------------------------------------------

/// `resolveGatewayHostFromEnv` (gateway.go:54), called with the host the file gave -- the
/// value before `env.Parse` had a chance to overwrite it. When `PICOCLAW_GATEWAY_HOST` is
/// set to something non-blank it wins; otherwise the file's host stands. Either way the
/// result is normalized, and a blank-after-normalize input falls back to the default host
/// and then to `localhost`.
pub fn resolve_gateway_host(base_host: &str, lookup: Lookup) -> Result<String, String> {
    let host: String = match lookup("PICOCLAW_GATEWAY_HOST") {
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                base_host.to_string()
            } else {
                trimmed.to_string()
            }
        }
        None => base_host.to_string(),
    };
    normalize_gateway_host_input(&host)
}

/// Write the resolver's answer at `gateway.host`, the path the Go struct field occupies.
/// `load` calls this with the resolved host, in Go's position: after the turn profile,
/// before the expansion (config.go:1529).
pub fn write_gateway_host(document: &mut Doc, host: &str) {
    set_path(document, &["gateway", "host"], Doc::String(host.into()));
}

/// `normalizeGatewayHostInput`: trim, fall back to the default host and then `localhost`,
/// then `netbind.NormalizeHostInput`.
fn normalize_gateway_host_input(host: &str) -> Result<String, String> {
    let mut host = host.trim();
    if host.is_empty() {
        // `DefaultConfig().Gateway.Host`, which the dump's default carries as `localhost`.
        host = "localhost";
    }
    normalize_host_input(host)
}

/// `netbind.NormalizeHostInput`: split on `,`, canonicalize each token, drop repeats by
/// case-folded key, and rejoin. A token that is `*` or `localhost` canonicalizes to that;
/// anything else is a name and passes through verbatim. An empty token is the one error --
/// it is what `"a,,b"` and a trailing comma produce.
///
/// The canonicalization of IP literals is *not* ported: Go runs `net.ParseIP` and writes
/// `ip.String()`, which collapses IPv6 and strips redundant IPv4 octets. A well-formed
/// dotted quad or a hostname is unchanged by either, which is every value the corpus carries,
/// so the gap is recorded in DIVERGENCES.md rather than guessed at here.
fn normalize_host_input(raw: &str) -> Result<String, String> {
    let mut canonical: Vec<&str> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for part in raw.split(',') {
        let token = part.trim();
        if token.is_empty() {
            return Err("host list contains an empty entry".to_string());
        }
        let (canon, key) = if token == "*" {
            ("*", "*".to_string())
        } else if token.eq_ignore_ascii_case("localhost") {
            ("localhost", "localhost".to_string())
        } else {
            (token, token.to_lowercase())
        };
        if !seen.contains(&key) {
            seen.push(key);
            canonical.push(canon);
        }
    }
    if canonical.is_empty() {
        return Err("host cannot be empty".to_string());
    }
    Ok(canonical.join(","))
}

// ---------------------------------------------------------------------------
// ---------------------------------------------------------------------------
// The home resolution the workspace default owes is NOT ported here: `load` resolves the
// workspace from the `$HOME` it is handed via `defaults::default_config`, matching Go's
// `GetHome()` when `PICOCLAW_HOME` is unset -- the state the conformance generator pins.
// Reading `PICOCLAW_HOME` at load time would make the replay machine-dependent, the failure
// `pinConfigEnv` exists to prevent. See docs/DIVERGENCES.md.
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn lookup_for<'a>(map: &'a HashMap<&'a str, &'a str>) -> impl Fn(&str) -> Option<String> + 'a {
        move |key: &str| map.get(key).map(|v| (*v).to_string())
    }

    fn table() -> &'static EnvTable {
        env_table()
    }

    #[test]
    fn bool_parsing_matches_go() {
        for ok in ["1", "t", "T", "true", "True", "TRUE"] {
            assert_eq!(parse_bool(ok), Ok(true), "{ok}");
        }
        for ok in ["0", "f", "F", "false", "False", "FALSE"] {
            assert_eq!(parse_bool(ok), Ok(false), "{ok}");
        }
        for bad in ["", "yes", "2", "-1", "TrUe", " true"] {
            assert!(parse_bool(bad).is_err(), "{bad:?} must not parse");
        }
    }

    #[test]
    fn int_parsing_respects_the_width() {
        assert_eq!(parse_int32("2147483647"), Ok(i32::MAX));
        assert!(parse_int32("2147483648").is_err(), "past the 32-bit range");
        assert!(
            parse_int32("1_000").is_err(),
            "base ten takes no underscores"
        );
        assert_eq!(parse_int32("-5"), Ok(-5));
        assert_eq!(parse_int64("9223372036854775807"), Ok(i64::MAX));
        assert!(parse_int64("9223372036854775808").is_err());
    }

    #[test]
    fn slice_splitting_keeps_empty_parts() {
        assert_eq!(
            split_comma("a,b,c"),
            Doc::Array(vec![
                Doc::String("a".into()),
                Doc::String("b".into()),
                Doc::String("c".into()),
            ])
        );
        // No trim, and the empty middle survives -- `[]string` is not `FlexibleStringSlice`.
        assert_eq!(
            split_comma("a, b"),
            Doc::Array(vec![Doc::String("a".into()), Doc::String(" b".into()),])
        );
        assert_eq!(
            split_comma("a,,b"),
            Doc::Array(vec![
                Doc::String("a".into()),
                Doc::String("".into()),
                Doc::String("b".into()),
            ])
        );
    }

    #[test]
    fn flexible_slice_trims_and_drops_empties() {
        assert_eq!(
            flex_slice(" a ， b "),
            Doc::Array(vec![Doc::String("a".into()), Doc::String("b".into()),])
        );
        assert_eq!(flex_slice(","), Doc::Array(vec![]));
        assert_eq!(
            flex_slice("a,,b"),
            Doc::Array(vec![Doc::String("a".into()), Doc::String("b".into()),])
        );
    }

    #[test]
    fn raw_message_accepts_what_go_accepts() {
        // The acceptance set measured against caarlos0/env v11.4.1 with a json.RawMessage
        // field: every part through strconv.ParseUint(part, 10, 8), then the bytes parsed
        // as JSON. Digits land as the number the byte spells.
        assert_eq!(parse_raw_message("49"), Ok(Doc::Int(1)));
        assert_eq!(parse_raw_message("49,50"), Ok(Doc::Int(12)));
        assert_eq!(parse_raw_message("49,50,51"), Ok(Doc::Int(123)));
        assert_eq!(
            parse_raw_message("049"),
            Ok(Doc::Int(1)),
            "a leading zero, as ParseUint"
        );
        // Quotes and letters land as the string the bytes spell.
        assert_eq!(parse_raw_message("34,34"), Ok(Doc::String("".into())));
        assert_eq!(parse_raw_message("34,97,34"), Ok(Doc::String("a".into())));
        // A whole object, and the leading space Go's compact drops.
        assert_eq!(
            parse_raw_message("123,34,97,34,58,49,125"),
            Ok(Doc::Object(vec![("a".into(), Doc::Int(1))]))
        );
        assert_eq!(
            parse_raw_message("32,49"),
            Ok(Doc::Int(1)),
            "a leading space is JSON whitespace"
        );
        // What Go's env.Parse also refuses: a signed part, an empty part, a space, an
        // underscore, a hex spelling, a value past uint8.
        assert!(parse_raw_message("+49").is_err(), "ParseUint takes no sign");
        assert!(parse_raw_message("-1").is_err());
        assert!(
            parse_raw_message("49,,50").is_err(),
            "empty parts are errors, not skips"
        );
        assert!(parse_raw_message(",").is_err());
        assert!(parse_raw_message(" 49").is_err(), "no trim");
        assert!(parse_raw_message("49, 50").is_err());
        assert!(parse_raw_message("4_9").is_err());
        assert!(parse_raw_message("0x31").is_err());
        assert!(parse_raw_message("256").is_err(), "past a uint8");
        // What Go accepts at env.Parse but its marshal refuses: bytes that are not JSON.
        // The port refuses at load time instead -- recorded in docs/DIVERGENCES.md.
        assert!(
            parse_raw_message("7").is_err(),
            "a control byte is not JSON"
        );
        assert!(
            parse_raw_message("97").is_err(),
            "'a' on its own is not JSON"
        );
        assert!(parse_raw_message("123,45").is_err(), "{{- is not JSON");
    }

    #[test]
    fn root_pass_writes_and_refuses() {
        let mut doc = Doc::Object(vec![(
            "agents".into(),
            Doc::Object(vec![(
                "defaults".into(),
                Doc::Object(vec![
                    ("max_tokens".into(), Doc::Int(50)),
                    ("provider".into(), Doc::String("old".into())),
                ]),
            )]),
        )]);
        let mut map = HashMap::new();
        map.insert("PICOCLAW_AGENTS_DEFAULTS_MAX_TOKENS", "100");
        map.insert("PICOCLAW_AGENTS_DEFAULTS_PROVIDER", "anthropic");
        let lookup = lookup_for(&map);
        assert!(apply_root_pass(&mut doc, table(), &lookup).is_ok());
        assert_eq!(
            doc.path(&["agents", "defaults", "max_tokens"]),
            Some(&Doc::Int(100))
        );
        assert_eq!(
            doc.path(&["agents", "defaults", "provider"]),
            Some(&Doc::String("anthropic".into()))
        );

        // A bad value refuses, and the refusal names the variable.
        let mut map = HashMap::new();
        map.insert("PICOCLAW_AGENTS_DEFAULTS_MAX_TOKENS", "not-a-number");
        let lookup = lookup_for(&map);
        let err = apply_root_pass(&mut doc, table(), &lookup).unwrap_err();
        assert!(err.contains("PICOCLAW_AGENTS_DEFAULTS_MAX_TOKENS"), "{err}");
    }

    #[test]
    fn root_pass_skips_unset_and_empty() {
        let mut doc = Doc::Object(vec![(
            "gateway".into(),
            Doc::Object(vec![("host".into(), Doc::String("fromfile".into()))]),
        )]);
        let map = HashMap::new();
        let lookup = lookup_for(&map);
        assert!(apply_root_pass(&mut doc, table(), &lookup).is_ok());
        assert_eq!(
            doc.path(&["gateway", "host"]),
            Some(&Doc::String("fromfile".into()))
        );

        let mut map = HashMap::new();
        map.insert("PICOCLAW_GATEWAY_HOST", "");
        let lookup = lookup_for(&map);
        assert!(apply_root_pass(&mut doc, table(), &lookup).is_ok());
        assert_eq!(
            doc.path(&["gateway", "host"]),
            Some(&Doc::String("fromfile".into()))
        );
    }

    #[test]
    fn channel_pass_swallows_bad_values() {
        let mut settings = Doc::Object(vec![
            ("token".into(), Doc::String("file-token".into())),
            ("media_group_delay_ms".into(), Doc::Int(5)),
        ]);
        let mut map = HashMap::new();
        // A good value lands; a bad one is swallowed and leaves the file value.
        map.insert("PICOCLAW_CHANNELS_TELEGRAM_BASE_URL", "https://example.com");
        map.insert("PICOCLAW_CHANNELS_TELEGRAM_MEDIA_GROUP_DELAY_MS", "oops");
        let lookup = lookup_for(&map);
        apply_channel_pass(&mut settings, "telegram", table(), &lookup);
        assert_eq!(
            settings.get("base_url"),
            Some(&Doc::String("https://example.com".into()))
        );
        assert_eq!(settings.get("media_group_delay_ms"), Some(&Doc::Int(5)));
    }

    #[test]
    fn channel_pass_only_touches_its_own_type() {
        let mut settings = Doc::Object(vec![("token".into(), Doc::String("x".into()))]);
        let mut map = HashMap::new();
        map.insert("PICOCLAW_CHANNELS_TELEGRAM_TOKEN", "tele");
        let lookup = lookup_for(&map);
        // A discord channel does not carry the telegram row, so its token is untouched.
        apply_channel_pass(&mut settings, "discord", table(), &lookup);
        assert_eq!(settings.get("token"), Some(&Doc::String("x".into())));
        apply_channel_pass(&mut settings, "telegram", table(), &lookup);
        assert_eq!(settings.get("token"), Some(&Doc::String("tele".into())));
    }

    #[test]
    fn telegram_shim_parses_presence_not_emptiness() {
        let mut settings = Doc::Object(vec![(
            "streaming".into(),
            Doc::Object(vec![
                ("enabled".into(), Doc::Bool(false)),
                ("throttle_seconds".into(), Doc::Int(0)),
            ]),
        )]);
        let mut map = HashMap::new();
        map.insert("PICOCLAW_CHANNELS_TELEGRAM_STREAMING_ENABLED", "true");
        map.insert("PICOCLAW_CHANNELS_TELEGRAM_STREAMING_THROTTLE_SECONDS", "3");
        let lookup = lookup_for(&map);
        apply_telegram_streaming_shim(&mut settings, &lookup);
        assert_eq!(
            settings.path(&["streaming", "enabled"]),
            Some(&Doc::Bool(true))
        );
        assert_eq!(
            settings.path(&["streaming", "throttle_seconds"]),
            Some(&Doc::Int(3))
        );

        // An empty value is parsed and fails, leaving the field alone.
        let mut settings = Doc::Object(vec![(
            "streaming".into(),
            Doc::Object(vec![("enabled".into(), Doc::Bool(true))]),
        )]);
        let mut map = HashMap::new();
        map.insert("PICOCLAW_CHANNELS_TELEGRAM_STREAMING_ENABLED", "");
        let lookup = lookup_for(&map);
        apply_telegram_streaming_shim(&mut settings, &lookup);
        assert_eq!(
            settings.path(&["streaming", "enabled"]),
            Some(&Doc::Bool(true))
        );
    }

    #[test]
    fn gateway_host_normalizes_and_refuses() {
        let empty = HashMap::new();
        let lookup = lookup_for(&empty);
        // Unset: the file's host stands, normalized. `localhost` is already canonical.
        assert_eq!(
            resolve_gateway_host("localhost", &lookup).unwrap(),
            "localhost"
        );
        assert_eq!(
            resolve_gateway_host("  LocalHost  ", &lookup).unwrap(),
            "localhost"
        );

        let mut map = HashMap::new();
        map.insert("PICOCLAW_GATEWAY_HOST", "0.0.0.0");
        let lookup = lookup_for(&map);
        assert_eq!(
            resolve_gateway_host("localhost", &lookup).unwrap(),
            "0.0.0.0"
        );

        // A blank env value falls back to the file's host.
        let mut map = HashMap::new();
        map.insert("PICOCLAW_GATEWAY_HOST", "   ");
        let lookup = lookup_for(&map);
        assert_eq!(
            resolve_gateway_host("example.com", &lookup).unwrap(),
            "example.com"
        );

        // Duplicates collapse by case-folded key, order preserved.
        let mut map = HashMap::new();
        map.insert("PICOCLAW_GATEWAY_HOST", "a,LocalHost,a,localhost");
        let lookup = lookup_for(&map);
        assert_eq!(resolve_gateway_host("", &lookup).unwrap(), "a,localhost");

        // An empty entry is the refusal.
        let mut map = HashMap::new();
        map.insert("PICOCLAW_GATEWAY_HOST", "a,,b");
        let lookup = lookup_for(&map);
        assert!(resolve_gateway_host("localhost", &lookup).is_err());
    }

    #[test]
    fn the_table_carries_the_channel_types_the_wecom_rows_need() {
        // WeCom's rows are the ones without a `PICOCLAW_CHANNELS_` prefix; they still have
        // to route to the wecom settings struct, which is what `channel_types` is for.
        let wecom: Vec<&EnvRow> = table()
            .rows()
            .iter()
            .filter(|r| r.pass == Pass::Channel && r.channel_types.iter().any(|t| t == "wecom"))
            .collect();
        assert!(!wecom.is_empty(), "the wecom rows must be present");
        let vars: Vec<&str> = wecom.iter().map(|r| r.var.as_str()).collect();
        assert!(vars.contains(&"BOT_ID"), "{vars:?}");
        assert!(vars.contains(&"SEND_THINKING_MESSAGE"), "{vars:?}");
    }
}
