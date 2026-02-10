---
name: spec
description: Scan a project and extract feature specifications in specbook YAML format following DDD principles. Use when the user wants to analyze an existing codebase, identify bounded contexts and features, and generate or update spec YAML files (project.yaml + feature entries). Triggers on requests like "scan this project for specs", "extract features from code", "generate specbook", or when working with the specscan workflow.
---

# Spec — Project Feature Extraction

Extract feature specifications from a project's source code, organized by DDD bounded contexts, and output them in specbook YAML format.

## Workflow

### 1. Load Configuration

Read `spec.yaml` from the project root to determine project name, scan scope, and output directory.

```yaml
# spec.yaml
project: "my-app"
output_dir: ".spec"
includes: ["src/**"]
excludes: ["node_modules", "dist", "target"]
```

If `spec.yaml` does not exist, prompt the user to create one.

### 2. Analyze Project Structure

Scan files matching `includes` (excluding `excludes`) and identify:

- **Bounded Contexts** — top-level domain modules (e.g., `src/domains/order/`, `src/contexts/payment/`)
- **Features** — functional units within each context (services, workflows, API endpoints, jobs)
- **Test Coverage** — test files referencing each feature

Use directory structure, file names, class/function names, and module exports to infer feature boundaries. When the project uses DDD-style organization, map directories to contexts directly.

### 3. Classify Features

Assign each feature a `type` and `status`:

| Type       | When to use                                  |
|------------|----------------------------------------------|
| `WORKFLOW` | Multi-step business process                  |
| `MODULE`   | Bounded context / domain module              |
| `API`      | HTTP/gRPC endpoint or service interface      |
| `JOB`      | Background job, cron, scheduled task         |
| `OTHER`    | Anything that does not fit the above         |

| Status       | When to use                                |
|--------------|--------------------------------------------|
| `NEW`        | First time this feature is scanned         |
| `ACTIVE`     | Actively maintained                        |
| `DEPRECATED` | Marked for removal in code                 |
| `ARCHIVED`   | No longer in use                           |

### 4. Generate Feature ID

Use the pattern `{CONTEXT}-{FEATURE}` in SCREAMING_SNAKE_CASE:

- `ORD-REFUND` — Order context, refund feature
- `PAY-CHECKOUT` — Payment context, checkout feature
- `USR-REGISTRATION` — User context, registration feature

### 5. Map Test Coverage

For each feature, search for test files that exercise it. Record as `verified_by` entries:

```yaml
verified_by:
  - test_case: "should refund successfully"
    file: "tests/order.test.ts"
```

### 6. Output specbook YAML

Write `project.yaml` to the configured `output_dir`. Format reference: see [specbook-format.md](references/specbook-format.md).

```yaml
project: "my-app"
version: "1.0.0"
description: "E-commerce platform"
features:
  - id: "ORD-REFUND"
    name: "订单退款流程"
    type: "WORKFLOW"
    status: "NEW"
    description: "处理用户发起的退款请求"
    related_files:
      - "src/domains/order/OrderService.ts"
    verified_by:
      - test_case: "should refund successfully"
        file: "tests/order.test.ts"
```

### 7. Review with User

Present the generated features to the user for review before finalizing. The user may:

- Adjust feature names or descriptions
- Merge or split features
- Change type / status
- Add missing features manually

## DDD Heuristics

When the project does **not** use explicit DDD directory structure, infer bounded contexts from:

1. **Module grouping** — directories under `src/`, `lib/`, `app/`, `packages/`
2. **Naming conventions** — `*Service`, `*Controller`, `*Repository`, `*Handler` suffixes
3. **Import graphs** — clusters of files that import from each other
4. **Database models** — entity / schema files that define aggregate roots

When uncertain about boundaries, ask the user for clarification rather than guessing.
