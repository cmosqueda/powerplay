# Rocket Skill

Rocket Skill is an agent-agnostic workflow for turning a project's technical documentation into shared context. It works with new and existing repositories. Agents write the first reference, consult it as they work, and update it alongside changes to the project.

## Quick start

### Install with `npx`

With Node.js and `npx` available, run this from the root of the project you want to document. Select your agent when prompted. [Skills CLI reference](https://github.com/vercel-labs/skills/blob/main/docs/commands.md)

```bash
npx skills@latest add cmosqueda/rocket-skill --skill rocket-skill
```

### Initialize your project

The installer makes Rocket Skill available to your agent. Start a separate task to create or update the project documentation and connect its index to your project instructions.

```text
Use Rocket Skill to initialize this project's technical documentation and
connect its index to the project agent instructions. Reconcile any existing
technical docs in place.
```

Technical documentation is the default. During initial setup, choose **Documentation only**, **Documentation + QA**, **Documentation + code graph**, or **Documentation + both**. You can name the option in your prompt. If you make no selection, setup produces the technical documentation and links it from the project instructions.

For a new project, give the agent the brief and any confirmed product or design decisions. For an existing project, point it at the repository root so it can inspect the first-party code and existing docs.

### Use a local copy

Clone the repository or download and extract the ZIP from GitHub's **Code** menu. Keep `SKILL.md` and `references/` together. Give the agent access to that folder and your target project, then add `Follow the instructions at <rocket-skill-folder>/SKILL.md` to the initialization prompt.

## What it creates

The default location is `docs/technical-documentation/` in the target project. Rocket Skill reuses an equivalent directory, such as `docs/technical-docs/`, when one already exists. The index links to the product and architecture overview, role or audience workflows, security and access rules, system and data flows, and the UI/UX design system where applicable. The new-project workflow starts with an index and confirmed decisions, then grows the reference as features ship.

The index gives newcomers a **Start here** path from a representative workflow to its implementation and tests. A cold-start exercise checks whether someone with no project background can find the governing rule, locate the code, and identify what a change might affect.

## Use it in later iterations

The setup connects the documentation index to the project's agent instructions. Agents use it at task start, after a handoff or context compaction, and when a task moves into another subsystem. Before finishing a change, the agent checks for documentation drift, updates the affected pages alongside the code, and records the documentation impact in the existing PR, handoff, or task summary. The docs link to existing specs and tests so teams can keep using their established development workflows.

If your agent needs an explicit prompt each time, start with this one and append your task.

```text
Use Rocket Skill for this task. Read the project's technical documentation
index and the linked pages for this work. Check them against the current
source and update affected docs as part of the task.
```

Rocket Skill makes project context recoverable from files. Automatic reloading depends on the agent host's instruction loading and access to the repository. The workflow uses Markdown and has no runtime dependencies.

## Optional companions

Select either companion during setup or add it later without rerunning documentation setup. Both are invoked on demand, so a routine Rocket Skill task does not load them. From your target project, run the install command for the companion you want, using your local copy of this repository. [Skills CLI reference](https://github.com/vercel-labs/skills/blob/main/docs/commands.md)

### Automated QA

Use the QA companion to run automated checks or add regression coverage with the project's Playwright, Selenium, or other test runner. [QA companion](skills/rocket-qa-companion/SKILL.md)

```bash
npx skills@latest add "/path/to/rocket-skill/skills/rocket-qa-companion"
```

Enter this prompt in your agent after installation, or point it directly to the companion file.

```text
Use $rocket-qa-companion to verify that the staff dashboard opens the
current screen from the menu and its direct URL. Run the project's
existing automated checks and report failures and coverage gaps.
```

### Code knowledge graph

Use the code graph companion to build or query a graph for a particular module or workflow. It can reuse an existing graph or use Graphify for local code-only indexing. Scoped queries cap the graph output sent to the agent. Model-assisted indexing is a separate opt-in. [Code graph companion](skills/rocket-code-graph/SKILL.md)

```bash
npx skills@latest add "/path/to/rocket-skill/skills/rocket-code-graph"
```

If you choose Graphify and its CLI is missing, install it separately. [Graphify installation](https://github.com/Graphify-Labs/graphify#install)

```bash
uv tool install graphifyy
```

Enter a prompt like this in your agent.

```text
Use $rocket-code-graph to build a local code-only graph for src/billing.
Use it to find the callers of InvoiceController and verify them in source.
```

## Skill files

- [SKILL.md](SKILL.md) contains the instructions agents start with.
- [Setup](references/setup.md) covers new projects and existing codebases.
- [Documentation blueprint](references/blueprint.md) defines the references each project can grow into.
- [Reinforcement and maintenance](references/reinforcement.md) covers agent instruction hooks, ongoing updates, and context recovery.

## License

[MIT](LICENSE)
