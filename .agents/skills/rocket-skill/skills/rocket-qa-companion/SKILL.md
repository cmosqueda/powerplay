---
name: rocket-qa-companion
description: An opt-in companion for automated functional and regression checks. Use when the user selects QA during Rocket Skill setup or explicitly requests this companion to verify a UI workflow, route, API, or backend change with Playwright, Selenium, or the project's tests. Works with or without Rocket Skill workflow maps.
---

# Rocket QA Companion

Use this companion for the selected setup or explicitly requested task. For setup, identify the existing runner and a representative smoke check. Run it if the project has a suitable test target.

## Choose the checks

1. Identify the requested mode, target revision and environment, and affected workflows, roles, and clients. For a run or investigation, reuse available checks and report gaps. For requested test authoring, follow the project's test conventions and add coverage for the behavior at risk.
2. Read relevant application instructions, test configuration, fixtures, and project scripts or CI jobs. If Rocket Skill documentation exists, use its workflow IDs and entry points to find the affected paths. Verify the map against routes, guards, feature flags, and actual callers. When behavior differs by release or environment, record which one you are checking.
3. Establish expected outcomes from acceptance criteria, an agreed behavior, existing contracts, or a known-good revision. Capture what the target actually does when a regression is suspected. If the expected path is disputed or unclear, report the observed behavior and open question before making it a test assertion.

## Choose and run the tooling

- Prefer the project's existing runner and documented commands. Use Playwright, Selenium/WebDriver, Cypress, or another configured browser runner for user-visible navigation and interactions. Use the project's API, integration, or unit runner for contracts and backend rules that can be exercised directly. Combine layers when they cover distinct failure modes.
- If the host exposes a relevant browser automation skill or tool, use it for one-off browser checks, reproduction, or finding stable locators. Run the project's test suite through its configured runner and track a browser session as a separate result. If the project has no runner, use available browser tooling for a requested one-off check. For new persistent coverage, choose a tool that fits the stack and use the project's dependency workflow.
- Start with the smallest relevant test selection and expand to neighboring workflows when they share changed routes, guards, or contracts. Use the designated test environment, test accounts, and isolated fixtures. Follow repository guidance for starting services, resetting data, and managing credentials. Keep sensitive values and private data out of reports and artifacts. For a live environment, limit checks to non-mutating actions unless the user has authorized a specific state change.
- If setup or execution is blocked, capture the failing command and prerequisite. Run any independent checks that remain available, and record blocked coverage separately.

## Cover the regression

- For a UI or routing regression, use the relevant role's normal navigation and test direct entry or refresh if supported. Assert the destination URL or redirect and a visible outcome that identifies the intended screen. Include applicable permission checks, feature-flag variants, or legacy redirects when they are part of the expected behavior. A successful response alone can miss a route that renders an outdated screen.
- For an API or backend regression, exercise the actual client or registered endpoint, job, or handler at the level that exposes the failure. Assert the relevant response, persisted state, event, or side effect, including error or permission cases when they are in scope.
- Reuse test fixtures and helpers. Prefer stable user-facing locators and wait for observable outcomes. Keep test data independent of run order. When a buggy revision is available and can be used safely, confirm a new regression check fails for the expected reason there and passes on the fixed revision.
- For a failure, inspect the available trace, screenshot, logs, or response, then rerun a focused check if it helps distinguish a product failure from a test, fixture, or environment issue. Report inconsistent results and preserve the original failure evidence.

## Report the result

Record the revision, target environment, role and browser where relevant, commands or browser steps, and the workflows covered. List pass, fail, skipped, and blocked checks separately. For failures, include expected and observed behavior, minimal reproduction steps, and links or paths to available evidence. Call out any coverage inferred from source inspection. When adding lasting coverage in a Rocket Skill project, link the test from the affected workflow reference if it helps future maintainers verify the behavior.
