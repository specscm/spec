use serde::{Deserialize, Serialize};
use std::fmt;

/// A feature specification describing a functional unit of the project.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Feature {
    /// Unique identifier, e.g. "ORD-REFUND"
    pub id: String,

    /// Human-readable name
    pub name: String,

    /// Feature type
    #[serde(rename = "type")]
    pub feature_type: FeatureType,

    /// Current lifecycle status
    pub status: FeatureStatus,

    /// Detailed description of the feature
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Source files related to this feature
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub related_files: Option<Vec<String>>,

    /// Test cases that verify this feature
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verified_by: Option<Vec<VerifiedBy>>,
}

/// How a feature is verified — links to a specific test case.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerifiedBy {
    /// Test case name / description
    pub test_case: String,

    /// Path to the test file
    pub file: String,
}

/// Categorisation of a feature.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FeatureType {
    /// A multi-step business workflow
    Workflow,
    /// A bounded-context / domain module
    Module,
    /// An API endpoint or service interface
    Api,
    /// A background job or scheduled task
    Job,
    /// Catch-all for other types
    Other,
}

impl fmt::Display for FeatureType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FeatureType::Workflow => write!(f, "WORKFLOW"),
            FeatureType::Module => write!(f, "MODULE"),
            FeatureType::Api => write!(f, "API"),
            FeatureType::Job => write!(f, "JOB"),
            FeatureType::Other => write!(f, "OTHER"),
        }
    }
}

/// Lifecycle status of a feature.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FeatureStatus {
    /// Newly discovered / not yet reviewed
    New,
    /// Actively maintained
    Active,
    /// Marked for removal
    Deprecated,
    /// Archived / no longer in use
    Archived,
}

impl fmt::Display for FeatureStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FeatureStatus::New => write!(f, "NEW"),
            FeatureStatus::Active => write!(f, "ACTIVE"),
            FeatureStatus::Deprecated => write!(f, "DEPRECATED"),
            FeatureStatus::Archived => write!(f, "ARCHIVED"),
        }
    }
}
