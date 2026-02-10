# Specbook YAML Format Reference

This document defines the YAML schema for specbook output files, corresponding to the Rust domain models in `src/specbook/`.

## spec.yaml (Input Configuration)

Located at project root. Read by the `spec scan` command.

```yaml
project: "my-app"           # Required. Project name.
output_dir: ".spec"          # Optional. Default: ".spec"
includes:                    # Optional. Glob patterns to include.
  - "src/**"
excludes:                    # Optional. Glob patterns to exclude.
  - "node_modules"
  - "dist"
```

## project.yaml (Scan Output)

Generated in `output_dir`. Contains project metadata and all features.

```yaml
project: "my-app"            # Required. Matches spec.yaml.
version: "1.0.0"             # Optional. Project version.
description: "Description"   # Optional. Brief summary.
features:                    # List of Feature entries.
  - id: "ORD-REFUND"
    name: "订单退款流程"
    type: "WORKFLOW"
    status: "NEW"
    description: "..."
    related_files: [...]
    verified_by: [...]
```

## Feature Entry

| Field          | Type             | Required | Description                              |
|----------------|------------------|----------|------------------------------------------|
| `id`           | string           | ✅        | Unique ID, `{CONTEXT}-{FEATURE}` format  |
| `name`         | string           | ✅        | Human-readable name                      |
| `type`         | FeatureType      | ✅        | `WORKFLOW` / `MODULE` / `API` / `JOB` / `OTHER` |
| `status`       | FeatureStatus    | ✅        | `NEW` / `ACTIVE` / `DEPRECATED` / `ARCHIVED` |
| `description`  | string           | ❌        | Detailed description                     |
| `related_files`| list\<string\>   | ❌        | Source file paths relative to project root |
| `verified_by`  | list\<VerifiedBy\>| ❌       | Test cases verifying this feature         |

## VerifiedBy Entry

| Field       | Type   | Required | Description             |
|-------------|--------|----------|-------------------------|
| `test_case` | string | ✅        | Test case name          |
| `file`      | string | ✅        | Path to the test file   |
