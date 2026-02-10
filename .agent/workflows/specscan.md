---
description: Scan a project and generate specbook YAML files using the spec skill. Use when the user wants to extract feature specifications from an existing codebase.
---

# Specscan Workflow

Use the **spec** skill to scan a project and generate specbook-format YAML files.

## Prerequisites

- A `spec.yaml` file exists at the project root (see step 1 if not)

## Steps

### 1. Ensure spec.yaml exists

Check for `spec.yaml` in the project root. If it doesn't exist, create one with the user:

```yaml
project: "<project-name>"
output_dir: ".spec"
includes:
  - "src/**"
excludes:
  - "node_modules"
  - "dist"
  - "target"
```

Confirm `includes` / `excludes` patterns with the user.

### 2. Scan project structure

Analyze the files matching the configured `includes` patterns:

- List all source directories and files
- Identify the tech stack (language, framework, package manager)
- Identify DDD-style bounded contexts (domains, modules, contexts directories)

### 3. Extract features

For each bounded context or module, identify functional units:

- **Workflows**: multi-step business processes (services with state transitions)
- **APIs**: controller / route handler endpoints
- **Modules**: domain modules or aggregate roots
- **Jobs**: scheduled tasks, workers, background processors

For each feature, determine:
- `id`: `{CONTEXT}-{FEATURE}` in SCREAMING_SNAKE_CASE
- `name`: human-readable name (can be in the project's spoken language)
- `type`: WORKFLOW / MODULE / API / JOB / OTHER
- `status`: NEW for first scan
- `description`: one-sentence summary of what this feature does
- `related_files`: source files implementing this feature
- `verified_by`: test cases covering this feature (if found)

### 4. Present for review

Show the extracted features list to the user in a table format:

| ID | Name | Type | Status | Files | Tests |
|----|------|------|--------|-------|-------|

Ask the user to:
- Confirm, adjust, or remove entries
- Add any missed features
- Correct feature types or descriptions

### 5. Generate output

Write `project.yaml` to the configured `output_dir` (default: `.spec/`).

The YAML must conform to the specbook format defined in `src/specbook/`. Reference: `.agent/skills/spec/references/specbook-format.md`

### 6. Verify

// turbo
Run `cargo run -- scan <project-path>` to verify the generated YAML can be parsed by the spec CLI tool.
