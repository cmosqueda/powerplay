---
name: rocket-code-graph
description: An opt-in companion for scoped codebase retrieval with Graphify or an existing code knowledge graph. Use when the user selects code graph during Rocket Skill setup or explicitly asks this companion to build, query, or refresh a graph for a module or workflow.
---

# Rocket Code Graph

Use this companion for the selected setup or explicitly requested task. A graph narrows the source needed for a question about callers, dependencies, or routes. Confirm the answer in the relevant implementation.

## Scope and build

1. Identify the question, module boundaries, and working revision. Use the Rocket Skill module map if available. Start with one first-party module and include a nearby entry point or shared dependency only where needed. Keep secrets, private data, dependencies, and generated output outside the graph inputs. Honor existing ignore rules.
2. Reuse a graph that covers the scope when available. For a requested build, prefer the project's existing graph tooling. With Graphify, check the installed CLI flags and use local code-only extraction for the selected path. The local CLI is sufficient for this workflow. Use model-assisted indexing or wider corpora only when the user requests that scope.
3. Record the scan root, exclusions, source revision, material working-tree changes, and output path. Keep generated output local unless sharing is requested. If the tooling is unavailable, provide the setup command and use focused source search for any immediate question.

Graphify is a separate tool. Install its CLI with `uv tool install graphifyy` if needed. Example commands for a module named `src/billing` follow. Adjust the path and graph location to the actual project and CLI output. [Graphify CLI reference](https://docs.graphify.com/open-source/configuration/cli)

```bash
graphify extract src/billing --code-only --backend none
graphify query "InvoiceController" --graph src/billing/graphify-out/graph.json --depth 2 --budget 600
```

## Query and verify

- Select the graph for the worktree and module in scope. Ask a short question anchored to a known route, file, or symbol. Use a small query depth and output budget. Widen one boundary at a time only when the question requires it. Open the relevant source excerpts once the query identifies them.
- Treat inferred edges as leads. Confirm claims about active behavior using route registration, actual callers, flags, guards, or applicable tests. Report coverage gaps and unresolved links. A missing node can reflect scope, staleness, or parser limitations.
- If relevant code changed since indexing, verify against current source and label graph results as stale where applicable. Refresh the affected scope when requested. Keep queries, builds, and refreshes on demand. Any persistent hooks or agent configuration need a separate request.
