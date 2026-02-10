use serde::{Deserialize, Serialize};

/// Project-level configuration read from `spec.yaml` in the project root.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecConfig {
    /// Project name
    pub project: String,

    /// Directory to store scan output (default: ".spec")
    #[serde(default = "default_output_dir")]
    pub output_dir: String,

    /// Glob patterns for files/directories to include in scan
    #[serde(default)]
    pub includes: Vec<String>,

    /// Glob patterns for files/directories to exclude from scan
    #[serde(default)]
    pub excludes: Vec<String>,
}

fn default_output_dir() -> String {
    ".spec".to_string()
}
