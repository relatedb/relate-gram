//! `settings` of a case to the library's settings (ADR-015 section 2.2): lowerCamelCase keys, an
//! absent key means the library's default, an unknown or ill-typed key fails.
use super::case::Setting;
use relate_gram::fix::{Direction, FixOptions, OctalAs};
use relate_gram::normalize::NormalizeOptions;
use relate_gram::settings::{ExportSettings, Extensions, IdentityMode, LoadSettings};
use std::collections::BTreeMap;

type Settings = BTreeMap<String, Setting>;

fn string(s: &Settings, key: &str) -> Result<Option<String>, String> {
    match s.get(key) {
        None => Ok(None),
        Some(Setting::Str(v)) => Ok(Some(v.clone())),
        Some(other) => Err(format!("setting `{key}` must be a string, found {other:?}")),
    }
}

/// The `extensions` setting: extension names in one string, separated by commas (ADR-019
/// section 2.1); absent means none.
fn extensions(s: &Settings) -> Result<Extensions, String> {
    let names = string(s, "extensions")?.unwrap_or_default();
    Extensions::from_names(names.split(',').map(str::trim).filter(|n| !n.is_empty()))
        .map_err(|d| d.message)
}

fn check_keys(s: &Settings, allowed: &[&str], operation: &str) -> Result<(), String> {
    for k in s.keys() {
        if !allowed.contains(&k.as_str()) {
            return Err(format!("`{k}` is not a setting of {operation}"));
        }
    }
    Ok(())
}

pub fn load_settings(s: &Settings) -> Result<LoadSettings, String> {
    check_keys(
        s,
        &[
            "nodeIdProperty",
            "relationshipIdProperty",
            "maxDiagnostics",
            "fileName",
            "extensions",
        ],
        "a load",
    )?;
    let mut out = LoadSettings {
        node_id_property: string(s, "nodeIdProperty")?,
        relationship_id_property: string(s, "relationshipIdProperty")?,
        file_name: string(s, "fileName")?,
        extensions: extensions(s)?,
        ..LoadSettings::default()
    };
    match s.get("maxDiagnostics") {
        None => {}
        Some(Setting::Int(i)) if *i >= 0 => out.max_diagnostics = *i as usize,
        Some(other) => {
            return Err(format!(
                "setting `maxDiagnostics` must be a non-negative integer, found {other:?}"
            ))
        }
    }
    Ok(out)
}

pub fn export_settings(s: &Settings) -> Result<ExportSettings, String> {
    check_keys(
        s,
        &[
            "identity",
            "nodeIdProperty",
            "relationshipIdProperty",
            "extensions",
            "format",
        ],
        "an export",
    )?;
    let mut out = ExportSettings {
        node_id_property: string(s, "nodeIdProperty")?,
        relationship_id_property: string(s, "relationshipIdProperty")?,
        extensions: extensions(s)?,
        ..ExportSettings::default()
    };
    if let Some(f) = string(s, "format")? {
        out.form = match f.as_str() {
            "multiline" => relate_gram::canonical::OutputForm::Multiline,
            "lines" => relate_gram::canonical::OutputForm::Lines,
            other => {
                return Err(format!(
                    "setting `format` is `multiline` or `lines`, found `{other}`"
                ))
            }
        };
    }
    if let Some(i) = string(s, "identity")? {
        out.identity = match i.as_str() {
            "auto" => IdentityMode::Auto,
            "generate" => IdentityMode::Generate,
            "property" => IdentityMode::Property,
            other => {
                return Err(format!(
                    "setting `identity` is `auto`, `generate` or `property`, found `{other}`"
                ))
            }
        };
    }
    Ok(out)
}

pub fn fix_options(s: &Settings) -> Result<FixOptions, String> {
    check_keys(s, &["relType", "direction", "octal", "annotate"], "a fix")?;
    let mut out = FixOptions {
        rel_type: string(s, "relType")?,
        ..FixOptions::default()
    };
    if let Some(d) = string(s, "direction")? {
        out.direction = Some(match d.as_str() {
            "right" => Direction::Right,
            "left" => Direction::Left,
            other => {
                return Err(format!(
                    "setting `direction` is `right` or `left`, found `{other}`"
                ))
            }
        });
    }
    if let Some(o) = string(s, "octal")? {
        out.octal = Some(match o.as_str() {
            "decimal" => OctalAs::Decimal,
            "octal" => OctalAs::Octal,
            other => {
                return Err(format!(
                    "setting `octal` is `decimal` or `octal`, found `{other}`"
                ))
            }
        });
    }
    match s.get("annotate") {
        None => {}
        Some(Setting::Bool(b)) => out.annotate = *b,
        Some(other) => {
            return Err(format!(
                "setting `annotate` must be a boolean, found {other:?}"
            ))
        }
    }
    Ok(out)
}

/// The settings of an `identify` case: `prefix`, `start`, `generate` and `all`.
pub struct IdentifySettings {
    pub prefix: String,
    pub start: u64,
    pub generator: relate_gram::identify::Generator,
    pub all: bool,
}

pub fn identify_settings(s: &Settings) -> Result<IdentifySettings, String> {
    check_keys(
        s,
        &["prefix", "start", "generate", "all"],
        "an identify case",
    )?;
    let prefix = string(s, "prefix")?.unwrap_or_else(|| "w4k2m7qxa3c".to_string());
    let start = match s.get("start") {
        None => 1,
        Some(Setting::Int(i)) if *i >= 0 => *i as u64,
        Some(other) => {
            return Err(format!(
                "setting `start` must be a non-negative integer, found {other:?}"
            ))
        }
    };
    let generator = match string(s, "generate")? {
        None => relate_gram::identify::Generator::PrefixCounter,
        Some(g) => relate_gram::identify::Generator::parse(&g)?,
    };
    let all = match s.get("all") {
        None => false,
        Some(Setting::Bool(b)) => *b,
        Some(other) => return Err(format!("setting `all` must be a boolean, found {other:?}")),
    };
    Ok(IdentifySettings {
        prefix,
        start,
        generator,
        all,
    })
}

/// The settings of a `sum`, `merge` or `part` case: `files` of `part`, the number of partition
/// files (4,096 when not given).
pub fn compose_settings(s: &Settings, kind: super::case::Kind) -> Result<u32, String> {
    let part = kind == super::case::Kind::Part;
    check_keys(
        s,
        if part { &["files"] } else { &[] },
        "a sum, merge or part case",
    )?;
    match s.get("files") {
        None => Ok(relate_gram::layout::DEFAULT_FILES),
        Some(Setting::Int(i)) if *i > 0 && relate_gram::layout::valid_files(*i as u64) => {
            Ok(*i as u32)
        }
        Some(other) => Err(format!(
            "setting `files` must be a power of two, found {other:?}"
        )),
    }
}

/// The settings of a `normalize` case: `format`, `stripComments` and `extensions`.
pub fn normalize_options(s: &Settings) -> Result<NormalizeOptions, String> {
    check_keys(
        s,
        &["format", "stripComments", "extensions"],
        "a normalize case",
    )?;
    let format = match string(s, "format")? {
        None => None,
        Some(f) => Some(
            relate_gram::canonical::TextFormat::from_name(&f).ok_or_else(|| {
                format!("setting `format` is `multiline` or `lines`, found `{f}`")
            })?,
        ),
    };
    let strip_comments = match s.get("stripComments") {
        None => false,
        Some(Setting::Bool(b)) => *b,
        Some(other) => {
            return Err(format!(
                "setting `stripComments` must be a boolean, found {other:?}"
            ))
        }
    };
    Ok(NormalizeOptions {
        format,
        strip_comments,
        join: false,
        load: LoadSettings {
            extensions: extensions(s)?,
            ..LoadSettings::default()
        },
    })
}
