use serde::{Deserialize, Serialize};

use super::feature::Feature;

/// The full project specification — serialized as `project.yaml` in the output directory.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSpec {
    /// Project name (mirrors SpecConfig.project)
    pub project: String,

    /// Project version (e.g. from package.json / Cargo.toml)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,

    /// Brief project description
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// All discovered / declared features
    #[serde(default)]
    pub features: Vec<Feature>,
}
