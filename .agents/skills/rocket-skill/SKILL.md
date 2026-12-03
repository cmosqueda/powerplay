---
name: rocket-skill
description: Initialize, recover, and maintain repository-local technical documentation as shared project context for any AI agent working across agile iterations. Use when starting a new project, mapping an existing codebase, recovering context after a handoff or compaction, or keeping architecture, feature flows, permissions, APIs, and design-system references aligned with project changes.
---

# Rocket Skill

Use the repository's technical documentation as durable project memory. Keep an entry point small enough to reread often and put detailed evidence in linked documents. The workflow requires ordinary file access and search. Use source-control information and native agent integrations when available.

## Phase 1 — Set up project memory

When asked to initialize a repository, read [Setup](references/setup.md) and the [Documentation blueprint](references/blueprint.md). Start with the setup choices in that guide. Technical documentation is the default. For an existing project, survey the full first-party codebase and trace how the product works. For a new project, inspect what exists and seed the documentation from confirmed decisions and the first planned workflows. Default to `docs/technical-documentation/`. Reuse an equivalent existing directory such as `docs/technical-docs/` or honor a requested path.

Once the entry point exists, follow Phase 2 to reinforce it. On a repeat setup, reconcile the existing documentation and instruction files in place.

## Phase 2 — Reinforce project context every iteration

For setup or explicit reinforcement, use [Reinforcement and maintenance](references/reinforcement.md) to connect the documentation to the project's existing agent entry points. Keep the core workflow usable as plain instructions for agents that take an explicit task prompt.

For every task under Rocket Skill:

1. **Start or resume.** Read the technical documentation `README.md`, then open only the pages linked for the task. Do this again on handoff, after a context reset or compaction when execution resumes, or when widening scope into a new subsystem. Recover active work from the latest task input, any applicable checkpoint, and the current working tree.
2. **Check for drift.** Inspect relevant working changes and compare source anchors against the documentation. Trace the affected workflow from its active entry point and check effects on audiences, permissions, data, contracts, and design. Use the [workflow verification guidance](references/reinforcement.md#verify-the-active-workflow) when reviewing existing behavior or changing a workflow. Use accepted decisions for intent, and record discrepancies, partial rollout, or uncertainty explicitly.
3. **Keep the docs current.** For changes in scope, update affected pages and source anchors in the same iteration. Update the index only when navigation, ownership, or a cross-cutting fact changes. Before finishing, check the updated links and source references, then record the documentation impact in the existing PR, handoff, or task summary.

Project memory holds durable context. Current user instructions govern task intent, and the working tree shows work already performed. Use all three when resuming.

The QA and code graph companions are opt-in. Load one only when the user selects it for setup or explicitly requests it for the current task. Ordinary workflow verification can still use the project's existing source, tests, and tools.
