use std::fs;
use std::path::Path;

use crate::specbook::config::SpecConfig;
use crate::specbook::feature::{Feature, FeatureStatus, FeatureType, VerifiedBy};
use crate::specbook::project::ProjectSpec;

const CONFIG_FILE: &str = "spec.yaml";

/// Execute the scan command
pub fn execute(path: &str) {
    let root = Path::new(path);
    let config_path = root.join(CONFIG_FILE);

    // 1. Read spec.yaml
    let config = match fs::read_to_string(&config_path) {
        Ok(content) => match serde_yaml::from_str::<SpecConfig>(&content) {
            Ok(cfg) => {
                println!("✓ Loaded config for project '{}'", cfg.project);
                cfg
            }
            Err(e) => {
                eprintln!("✗ Failed to parse {}: {}", config_path.display(), e);
                return;
            }
        },
        Err(_) => {
            eprintln!(
                "✗ No {} found at '{}'. Create one to get started.",
                CONFIG_FILE,
                root.display()
            );
            return;
        }
    };

    // 2. Prepare output directory
    let output_dir = root.join(&config.output_dir);
    if let Err(e) = fs::create_dir_all(&output_dir) {
        eprintln!("✗ Failed to create output dir '{}': {}", output_dir.display(), e);
        return;
    }

    // 3. Build project spec (placeholder — real scanning logic goes here)
    let project_spec = ProjectSpec {
        project: config.project.clone(),
        version: Some("0.1.0".to_string()),
        description: Some(format!("Spec document for {}", config.project)),
        features: vec![placeholder_feature()],
    };

    // 4. Write project.yaml
    let project_yaml_path = output_dir.join("project.yaml");
    match serde_yaml::to_string(&project_spec) {
        Ok(yaml) => {
            if let Err(e) = fs::write(&project_yaml_path, &yaml) {
                eprintln!("✗ Failed to write {}: {}", project_yaml_path.display(), e);
                return;
            }
            println!("✓ Generated {}", project_yaml_path.display());
        }
        Err(e) => {
            eprintln!("✗ Failed to serialize project spec: {}", e);
            return;
        }
    }

    println!(
        "✓ Scan complete — {} feature(s) in '{}'",
        project_spec.features.len(),
        output_dir.display()
    );
}

/// Returns a placeholder feature for demonstration purposes.
fn placeholder_feature() -> Feature {
    Feature {
        id: "ORD-REFUND".to_string(),
        name: "订单退款流程".to_string(),
        feature_type: FeatureType::Workflow,
        status: FeatureStatus::New,
        description: Some(
            "处理用户发起的退款请求，包含状态校验和资金原路返回。".to_string(),
        ),
        related_files: Some(vec!["src/domains/order/OrderService.ts".to_string()]),
        verified_by: Some(vec![VerifiedBy {
            test_case: "should refund successfully".to_string(),
            file: "tests/order.test.ts".to_string(),
        }]),
    }
}
