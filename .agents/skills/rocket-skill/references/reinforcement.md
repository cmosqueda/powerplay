# Reinforcement and maintenance

## Connect the entry point

Find the project's existing entry points for agent instructions or task dispatch. On setup or explicit reinforcement, add this small block to the applicable project instructions, substituting the actual repository-relative doc path. Merge it into existing guidance in place. For repositories without an agent entry point, use a root `AGENTS.md` as the shared instruction file. For agents that read a different file, link to the shared instructions from the project's existing agent-specific file or supply this block in the agent's task prompt. Add an adapter only when it is needed for an agent or runner the project actually uses.

```markdown
## Project context and technical documentation

At task start, on handoff or resume after context compaction, and when entering a new subsystem, read [the technical documentation index](docs/technical-documentation/README.md). Follow its links for the affected roles, architecture, data flow, access rules, contracts, and UI design system. Use current user instructions and working changes to recover the active task.

Before editing and again before finishing, trace affected workflows from their active entry points and check behavior for the relevant role and environment. If implementations overlap or you suspect a regression, use available change history to explain the difference and verify which path is active. Update affected technical docs in the same iteration if behavior, architecture, permissions, workflows, contracts, operations, or design changes. Verify relevant source anchors and report any verification gaps. Read-only tasks use the docs for context and can report drift for follow-up.
```

Use a link relative to the instruction file, with the actual path visible or stated when the file is passed as a prompt. Keep a single shared copy of the workflow where practical. Verify that the instruction and index are reachable from the way the agent is actually launched. If that integration cannot be inspected, record which file or prompt should be supplied. The portable fallback is to pass the block and repository path with the task.

## Watch for changes during an iteration

1. **At entry or resume** read the index and task-relevant pages. Compare their revision and source anchors against relevant committed changes, the current diff including staged changes, and new files. With no usable revision or version control, compare documented claims directly to the route, contract, policy, or component source. Check the effects that matter to the current task.
2. **As scope changes** revisit the index and newly affected pages. If the project already provides change notifications, use them to trigger this check. Task-boundary comparisons are the portable watch mechanism.
3. **Before handoff or completion** map actual changes to the rows below. Update affected docs alongside authorized changes, even when the code was written by another contributor and the task is to reconcile the docs. Inspect the resulting code and doc diff together. If a page is partly verified, update the verification marker for the section you checked and preserve the provenance of the rest.

| Change | Where to look or update |
| --- | --- |
| Audience, screen, route, or workflow | Feature reference and its use cases, plus the index if readers need a new entry point |
| Identity, role, capability, or data access boundary | Security reference and affected audience pages. Check tenant isolation only where the project uses it. |
| Contract, lifecycle, validation, persistence, queue, or event | Data flow and affected feature references, with the actual interface linked |
| Token, component, navigation, interaction, accessibility, or platform behavior | Design system and affected feature or walkthrough references |
| Module, integration, environment, or architectural decision | Product overview, index, and applicable ADR or operational reference |

For internal changes with no documentation impact, leave the docs as they are. When a repository already has PR checks, guide-impact mapping, or release workflows, use the existing process to surface documentation impact. A changed path is a review signal. Verify actual behavior before updating a claim.

### Record documentation impact

In the existing PR description, handoff, or task summary, answer **What would the next developer need to know because of this change?** Link the updated reference and briefly name the changed behavior or decision. If there is no documentation impact, say so briefly. If a claim cannot be verified or its update is deferred, name the gap and affected page. Use the project's established process and link relevant specs and tests when they help the reader verify the change.

## Verify the active workflow

1. **Set the baseline.** Identify the relevant revision, working changes, and role, client, or environment. When the question concerns shipped behavior, use the deployed revision and configuration if available. Record any gaps in the baseline.
2. **Trace from entry points.** For UI changes, follow the relevant role's navigation and direct URL through route registration, redirects, guards, layouts, and the rendered screen. Follow the API, job, or other backend entry point through its handler and downstream behavior when it affects the task. Check feature flags, environment settings, and route precedence where they can select a different path. Record the conditions for reachable alternatives, including compatibility paths. If you cannot establish reachability, leave it unverified.
3. **Consult targeted history.** When paths overlap, docs conflict with the active flow, or a regression is suspected, inspect the relevant changes to route targets, imports, redirects, configuration, or contracts. Use commit dates to order changes and inspect the diffs to see what changed. For suspected regressions, compare with a known-good revision or release when available. Use the checked revision and configuration to establish reachability. If history is unavailable or incomplete, use the available source, configuration, and tests and note the gap.
4. **Verify before and after.** Capture the observed or source-verified behavior before editing, then check the same workflow after editing against the requested behavior. For affected UI routes, check navigation and direct access or refresh, the resulting screen, and relevant permissions or redirects. Use an existing test or running application when available. In the handoff, distinguish source inspection, tests run, and runtime observations, and state any remaining gap.

## Restore context after compaction or handoff

1. Read the shared project instructions, the index, and the smallest set of linked references that explain the current work.
2. Reconstruct task state from the latest user direction, any available task checkpoint, and a fresh view of the working tree and diffs. Reconfirm important assumptions and verify what remains. Preserve concurrent changes.
3. For long work where continuity is at risk, keep a small checkpoint in the task system or a permitted workspace location. Record the goal, confirmed decisions, relevant paths, completed work, test results, and next step. Keep temporary task state separate from durable technical docs and use a task-specific location if multiple agents are working.

This supports restoring context from durable files when called or instructed to do so. Automatic invocation depends on the host's instruction loading, task hooks, and ability to access the repository after resuming.
