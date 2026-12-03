# Initial repository setup

## Choose what to set up

On initial setup, honor any options already named in the request. If none were named and the host supports a setup choice, offer **Technical documentation only (default)**, **Documentation + QA**, **Documentation + code graph**, and **Documentation + QA + code graph**. Continue with documentation only when no selection is provided or setup runs unattended. A later request can add either companion without repeating documentation setup.

- **Technical documentation.** Follow the setup below and connect its index to the project instructions. This is the baseline for every initial setup option.
- **QA.** For an explicit selection, use `rocket-qa-companion` if available to identify the existing runner and the smallest useful smoke check. Run it when an appropriate test target is available. Use the chosen workflow if one was named. Test authoring, new runners, and CI changes depend on the requested QA scope.
- **Code graph.** For an explicit selection, use `rocket-code-graph` if available. Reuse a suitable graph or build a code-only graph scoped to the requested module. If scope is unspecified, use one representative workflow's module when it can be identified. If no useful scope can be identified, report what input is needed before indexing.

Initial setup is a one-time selection. Leave routine task instructions and hooks free of companion activation and refresh rules. If a selected companion is unavailable, finish the documentation setup and give the user the companion name and installation or invocation prompt. Report what was configured and what could be verified for each selected option.

## Starting a new project

If the repository is empty or contains only a scaffold, inspect the brief, existing decisions, and first-party files. Create `README.md` as the context entry point and a short `product-overview.md` if the brief has enough substance for a separate page. Record the goal, intended audience, first deliverable, confirmed constraints, accepted decisions, and open questions that affect the next iteration. Link existing product or design materials where available. Mark proposed workflows and architecture as planned, and note which scaffold behavior has been verified. Ask for missing input when it blocks the requested work.

Add the shared agent instructions at setup. Start a design-system page when the project has a UI direction, design source, or first reusable component. Capture confirmed principles, decisions and their sources, and any implemented tokens or components as they appear. Use the index to point to planned areas until there is enough evidence for dedicated feature, access-control, or data-flow pages.

With the first working end-to-end feature, document its actual entry point, the user workflow, relevant access rules, data lifecycle, and UI patterns. Link the source and available tests, and update each planned claim as it becomes implemented, changes direction, or is dropped. Use the cold-start check below once there is a working flow to trace. Split documentation into the [blueprint](blueprint.md) pages as the project takes on distinct audiences and subsystems.

## Mapping an existing project

### 1. Inventory the codebase

- Establish the project root, repository instructions, documentation conventions, and existing project docs. Record the branch and commit when available, plus material working-tree differences for the scope being documented.
- Enumerate the whole first-party tree before drafting. Include workspaces, entry points, routes, authorization, domain modules, persistence and migrations, background processing, integrations, configuration, deployment, tests, frontend and mobile code, and design assets. Inventory modules before deciding which deserve their own page.
- Read first-party code and relevant configuration in batches by subsystem. Cover the behavior and public boundaries of every first-party area, then trace representative workflows end to end through their real entry points. Exclude dependency trees, build output, caches, binaries, and secret values. Include generated contracts only when they define behavior consumers rely on, and cite their source when available.
- Verify the module map from registered entry points and their callers. Where implementations overlap, apply the [workflow verification guidance](reinforcement.md#verify-the-active-workflow) to determine which roles, clients, or environments reach each path. Use targeted history where reachability or intended behavior is unclear.
- Check claims against implementation, tests, and configuration defaults. Read product and design specs, ADRs, route registries, component catalogs, and operational references that exist in the project. Record external systems, inaccessible areas, and runtime-only or unverified behavior. If the repository exceeds a single context window, stage the survey and keep a short on-disk coverage record. Mark actual coverage and any gaps before calling setup complete.

### 2. Write the technical reference

- Use the [blueprint](blueprint.md), matching the repository's vocabulary and Markdown conventions. Put the entry point and living references in `docs/technical-documentation/` by default, or reuse the project's existing equivalent structure. Preserve established docs and cross-link to their canonical pages.
- Map actual audiences, code entry points, contracts, and ownership boundaries. Separate cross-cutting details from role-specific examples. Anchor meaningful claims to repository-relative paths and symbols so readers can confirm them after line numbers move.
- Give each substantive page, or each independently maintained section, a verification date and a commit or comparable revision when available. Record the evidence used and the limits of the review. If design or UI code is absent, record what the project has and identify where future UI guidance should live.
- Use tables for lookups and diagrams for flows with multiple participants, states, or boundaries. Add an interactive companion when requested or when the project already maintains one. Follow the blueprint for the distinction between captured behavior and simulated examples.

### 3. Verify and reinforce

- Run the cold-start check below to verify the path from the documentation index to the implementation.
- Verify links, source paths and symbols, role/capability names, routes, and diagram syntax using available repository tooling. Record whether the evidence came from source inspection, tests actually run, or observed runtime behavior.
- Connect the new entry point to project agent instructions using [Reinforcement and maintenance](reinforcement.md). Rerunning setup should refresh the existing map and preserve unrelated local instructions.

## Cold-start onboarding check

Pick a realistic starter task about an implemented workflow, such as finding where invitations expire and identifying what would be affected by changing the deadline. Give a newcomer or a fresh agent the repository, the documentation index, and the task. Ask them to return the workflow, the governing rule, the relevant implementation paths or symbols, test coverage or a coverage gap, and one downstream effect to verify. Have them start from the index and follow its links, then confirm their findings in source.

If an independent reader is unavailable, walk the same path yourself and record it as a self-check. Note where the reader needed an undocumented hint, followed a dead end, or found a stale claim. Fix the index or the linked reference that caused the gap, then recheck that path. Repeat when a major change alters where newcomers enter a domain or makes the representative workflow obsolete.
