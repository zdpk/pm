use crate::planning::model::{PlanningProviderKind, ProductKind, ProductStage, ProductStatus};
use serde::{Deserialize, Deserializer, Serialize};
use std::fmt;
use std::path::{Component, Path};

pub const PRODUCT_DESCRIPTOR_LIMIT: usize = 64 * 1024;
pub const PRODUCT_NAME_LIMIT: usize = 120;
pub const PRODUCT_SUMMARY_LIMIT: usize = 500;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProductConfigV1 {
    pub schema_version: u32,
    pub name: String,
    pub kind: ProductKind,
    pub summary: String,
    pub status: ProductStatus,
    pub stage: ProductStage,
    pub prd: SafeRelativePath,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub planning: Option<ProductPlanningConfig>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProductPlanningConfig {
    pub provider: PlanningProviderKind,
    #[serde(default = "default_planning_root")]
    pub root: SafeRelativePath,
}

fn default_planning_root() -> SafeRelativePath {
    SafeRelativePath("openspec".to_string())
}

/// A normalized POSIX-style path that is syntactically confined to a project.
///
/// Existing paths still require canonical containment checks in `root`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct SafeRelativePath(String);

impl SafeRelativePath {
    pub fn parse(value: impl Into<String>) -> Result<Self, RelativePathError> {
        let value = value.into();
        if value.is_empty() {
            return Err(RelativePathError::Empty);
        }
        if value.contains('\0') {
            return Err(RelativePathError::NullByte);
        }
        if value.contains('\\') {
            return Err(RelativePathError::Backslash);
        }
        if Path::new(&value).is_absolute()
            || value.starts_with('/')
            || has_windows_drive_prefix(&value)
        {
            return Err(RelativePathError::Absolute);
        }
        if value
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
        {
            return Err(RelativePathError::UnsafeComponent);
        }
        if Path::new(&value)
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
        {
            return Err(RelativePathError::UnsafeComponent);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn as_path(&self) -> &Path {
        Path::new(&self.0)
    }
}

impl fmt::Display for SafeRelativePath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for SafeRelativePath {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Self::parse(value).map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelativePathError {
    Empty,
    Absolute,
    UnsafeComponent,
    Backslash,
    NullByte,
}

impl fmt::Display for RelativePathError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::Empty => "path must not be empty",
            Self::Absolute => "path must be project-relative",
            Self::UnsafeComponent => "path contains an unsafe component",
            Self::Backslash => "path must use '/' separators",
            Self::NullByte => "path contains a null byte",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for RelativePathError {}

fn has_windows_drive_prefix(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

#[derive(Debug)]
pub enum ProductConfigError {
    UnsupportedVersion { found: i64 },
    InvalidPrdPath,
    Invalid { detail: String },
}

impl fmt::Display for ProductConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedVersion { found } => {
                write!(formatter, "unsupported product descriptor version {found}")
            }
            Self::InvalidPrdPath => {
                formatter.write_str("product descriptor contains an unsafe PRD path")
            }
            Self::Invalid { detail } => write!(formatter, "invalid product descriptor: {detail}"),
        }
    }
}

impl std::error::Error for ProductConfigError {}

pub(crate) fn parse_product_config(bytes: &[u8]) -> Result<ProductConfigV1, ProductConfigError> {
    let source = std::str::from_utf8(bytes).map_err(|_| ProductConfigError::Invalid {
        detail: "input is not UTF-8".to_string(),
    })?;

    let probe: serde_yaml::Value =
        serde_yaml::from_str(source).map_err(|error| ProductConfigError::Invalid {
            detail: error.to_string(),
        })?;
    let version = probe
        .get("schema_version")
        .and_then(serde_yaml::Value::as_i64)
        .ok_or_else(|| ProductConfigError::Invalid {
            detail: "schema_version must be an integer".to_string(),
        })?;
    if version != 1 {
        return Err(ProductConfigError::UnsupportedVersion { found: version });
    }

    let has_unsafe_prd_path = probe
        .get("prd")
        .and_then(serde_yaml::Value::as_str)
        .is_some_and(|value| SafeRelativePath::parse(value.to_string()).is_err());
    let config: ProductConfigV1 = serde_yaml::from_str(source).map_err(|error| {
        if has_unsafe_prd_path {
            ProductConfigError::InvalidPrdPath
        } else {
            ProductConfigError::Invalid {
                detail: error.to_string(),
            }
        }
    })?;
    validate_product_config(&config)?;
    Ok(config)
}

fn validate_product_config(config: &ProductConfigV1) -> Result<(), ProductConfigError> {
    validate_bounded_string("name", &config.name, PRODUCT_NAME_LIMIT)?;
    validate_bounded_string("summary", &config.summary, PRODUCT_SUMMARY_LIMIT)?;
    let extension = config
        .prd
        .as_path()
        .extension()
        .and_then(|value| value.to_str());
    if !extension.is_some_and(|value| {
        value.eq_ignore_ascii_case("md") || value.eq_ignore_ascii_case("markdown")
    }) {
        return Err(ProductConfigError::Invalid {
            detail: "prd must point to a Markdown file".to_string(),
        });
    }
    Ok(())
}

fn validate_bounded_string(
    field: &str,
    value: &str,
    limit: usize,
) -> Result<(), ProductConfigError> {
    if value.trim().is_empty() {
        return Err(ProductConfigError::Invalid {
            detail: format!("{field} must not be empty"),
        });
    }
    if value.chars().count() > limit {
        return Err(ProductConfigError::Invalid {
            detail: format!("{field} exceeds {limit} Unicode scalar values"),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn valid_yaml() -> String {
        r#"
schema_version: 1
name: Example
kind: application
summary: A bounded example
status: active
stage: build
prd: docs/product/PRD.md
planning:
  provider: openspec
"#
        .trim_start()
        .to_string()
    }

    fn parse_path(path: &Path) -> Result<ProductConfigV1, ProductConfigError> {
        parse_product_config(&fs::read(path).unwrap())
    }

    #[test]
    fn strict_descriptor_applies_defaults() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("product.yaml");
        fs::write(&path, valid_yaml()).unwrap();

        let parsed = parse_path(&path).unwrap();
        assert_eq!(parsed.kind, ProductKind::Application);
        assert_eq!(
            parsed.planning.unwrap().root.to_string(),
            "openspec",
            "planning root should default"
        );
    }

    #[test]
    fn descriptor_serialization_omits_absent_planning_provider() {
        let mut yaml = valid_yaml();
        yaml.truncate(yaml.find("planning:").unwrap());
        let parsed = parse_product_config(yaml.as_bytes()).unwrap();
        let serialized = serde_yaml::to_string(&parsed).unwrap();

        assert!(!serialized.contains("planning:"));
    }

    #[test]
    fn unknown_field_is_rejected() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("product.yaml");
        fs::write(&path, format!("{}mispelled: true\n", valid_yaml())).unwrap();

        assert!(matches!(
            parse_path(&path),
            Err(ProductConfigError::Invalid { .. })
        ));
    }

    #[test]
    fn unsupported_version_is_distinct() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("product.yaml");
        fs::write(
            &path,
            valid_yaml().replace("schema_version: 1", "schema_version: 2"),
        )
        .unwrap();

        assert!(matches!(
            parse_path(&path),
            Err(ProductConfigError::UnsupportedVersion { found: 2 })
        ));
    }

    #[test]
    fn descriptor_limit_is_fixed_at_64_kib() {
        assert_eq!(PRODUCT_DESCRIPTOR_LIMIT, 64 * 1024);
    }

    #[test]
    fn unicode_bounds_count_scalars_not_bytes() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("product.yaml");
        let name = "한".repeat(PRODUCT_NAME_LIMIT);
        fs::write(
            &path,
            valid_yaml().replace("name: Example", &format!("name: {name}")),
        )
        .unwrap();
        assert!(parse_path(&path).is_ok());

        let too_long = "한".repeat(PRODUCT_NAME_LIMIT + 1);
        fs::write(
            &path,
            valid_yaml().replace("name: Example", &format!("name: {too_long}")),
        )
        .unwrap();
        assert!(matches!(
            parse_path(&path),
            Err(ProductConfigError::Invalid { .. })
        ));
    }

    #[test]
    fn prd_requires_a_markdown_extension_case_insensitively() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("product.yaml");
        fs::write(&path, valid_yaml().replace("PRD.md", "PRD.txt")).unwrap();
        assert!(matches!(
            parse_path(&path),
            Err(ProductConfigError::Invalid { .. })
        ));

        fs::write(&path, valid_yaml().replace("PRD.md", "PRD.MARKDOWN")).unwrap();
        assert!(parse_path(&path).is_ok());
    }

    #[test]
    fn unsafe_prd_path_is_classified_separately() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("product.yaml");
        for unsafe_path in ["../private.md", "/tmp/private.md", r"docs\PRD.md"] {
            fs::write(
                &path,
                valid_yaml().replace("docs/product/PRD.md", unsafe_path),
            )
            .unwrap();
            assert!(matches!(
                parse_path(&path),
                Err(ProductConfigError::InvalidPrdPath)
            ));
        }
    }

    #[test]
    fn safe_relative_paths_reject_escape_and_platform_prefixes() {
        for invalid in [
            "",
            ".",
            "..",
            "../secret",
            "docs/../secret",
            "/tmp/secret",
            "C:/secret",
            "docs\\secret",
            "docs//secret",
        ] {
            assert!(
                SafeRelativePath::parse(invalid).is_err(),
                "{invalid:?} should be rejected"
            );
        }
        assert!(SafeRelativePath::parse("docs/product/PRD.md").is_ok());
    }
}
