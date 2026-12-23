//! Settings for load and export (contracts/library-api.md).

use crate::diagnostics::{code, Diagnostic};

/// What a load does with a tag on a tagged string (ADR-006 section 2.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TagPolicy {
    /// Drop the tag and report it as a warning.
    #[default]
    Warn,
    /// Report every tagged string as an error.
    Error,
}

/// The extensions a caller turns on (ADR-019 section 2.1). The set is empty by default, and an
/// empty set leaves every behavior of the strict loader unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Extensions {
    annotations: bool,
}

impl Extensions {
    /// The names a caller may give.
    pub const KNOWN: &'static [&'static str] = &["annotations"];

    /// The set with only the named extensions. An unknown name is `extension.unknown`, listing
    /// the known names.
    pub fn from_names<'a>(names: impl IntoIterator<Item = &'a str>) -> Result<Self, Diagnostic> {
        let mut set = Extensions::default();
        for name in names {
            match name {
                "annotations" => set.annotations = true,
                other => {
                    return Err(Diagnostic::error_without_span(
                        code::EXTENSION_UNKNOWN,
                        format!(
                            "`{other}` is not a known extension; the known extensions are: {}",
                            Self::KNOWN.join(", ")
                        ),
                    ))
                }
            }
        }
        Ok(set)
    }

    /// Whether the `annotations` extension is on.
    pub fn annotations(&self) -> bool {
        self.annotations
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadSettings {
    /// Property whose value is a node's identity (ADR-001 section 2.10).
    pub node_id_property: Option<String>,
    /// Property whose value is a relationship's identity.
    pub relationship_id_property: Option<String>,
    pub tags: TagPolicy,
    /// Cap on the errors and positions a report lists (ADR-007 section 2.2).
    pub max_diagnostics: usize,
    /// The file's name, used only to check its kind (ADR-003 section 2.1).
    pub file_name: Option<String>,
    /// The extensions that are on (ADR-019).
    pub extensions: Extensions,
}

impl Default for LoadSettings {
    fn default() -> Self {
        LoadSettings {
            node_id_property: None,
            relationship_id_property: None,
            tags: TagPolicy::Warn,
            max_diagnostics: 100,
            file_name: None,
            extensions: Extensions::default(),
        }
    }
}

/// How an export chooses element identifiers (ADR-002 section 2.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum IdentityMode {
    #[default]
    Auto,
    Generate,
    Property,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ExportSettings {
    pub identity: IdentityMode,
    pub node_id_property: Option<String>,
    pub relationship_id_property: Option<String>,
    /// The extensions that are on (ADR-019).
    pub extensions: Extensions,
    /// The form of the text (ADR-021 section 2.6). The interchange form is the default.
    pub form: crate::canonical::OutputForm,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_defaults() {
        let s = LoadSettings::default();
        assert_eq!(s.node_id_property, None);
        assert_eq!(s.relationship_id_property, None);
        assert_eq!(s.tags, TagPolicy::Warn);
        assert_eq!(s.max_diagnostics, 100);
        assert_eq!(s.file_name, None);
        assert!(!s.extensions.annotations());
    }

    #[test]
    fn extensions_are_named_and_unknown_names_fail() {
        assert!(!Extensions::from_names([]).unwrap().annotations());
        assert!(Extensions::from_names(["annotations"])
            .unwrap()
            .annotations());
        let e = Extensions::from_names(["annotations", "gramdoc"]).unwrap_err();
        assert_eq!(e.code, "extension.unknown");
        assert!(e.message.contains("annotations"));
    }

    #[test]
    fn export_defaults() {
        let s = ExportSettings::default();
        assert_eq!(s.identity, IdentityMode::Auto);
        assert_eq!(s.node_id_property, None);
        assert_eq!(s.relationship_id_property, None);
    }
}
