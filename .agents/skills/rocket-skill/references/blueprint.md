# Technical documentation blueprint

Use the roles, portals, and domain names people can find in the actual product. Keep the following coverage even if the project merges or splits files as it grows.

| Page | Coverage |
| --- | --- |
| `README.md` | A **Start here** section, documentation map, a module-to-code lookup, first reads for common tasks, and links to verification or coverage notes. Record documentation conventions and how it is maintained. |
| `product-overview.md` | Product purpose and boundaries, audiences, modules, architecture, stack, environments, integrations, glossary, and repo map. Link to existing ADRs where decisions explain current behavior. |
| `features-<audience>.md` | Role or portal contract, navigation or entry points, common use cases, actual feature behavior, permission and data scope, relevant endpoints, side effects, channel parity, and verified gaps. Use separate pages for cross-role capabilities when that improves lookup. |
| `security-and-rbac.md` or `security.md` | The project's actual access model, enforcement points, public and integration boundaries, data protection, and evidence from relevant tests. Use `security.md` when starting a reference for a project without role-based access control. Preserve an established filename and inbound links. |
| `data-flow.md` | System context and lifecycles. Trace requests through validation, authorization, services, storage, jobs, events, and client updates. Include failure and retry paths, state transitions, or cross-system boundaries where they affect behavior. |
| `design-system.md` | UI principles, foundations and design tokens, components and patterns, accessibility, theming, responsive behavior, platform variations, and implementation references. Link to an existing design system if it owns the details. |

## Start here for newcomers

State the product's purpose and intended users in a few sentences. Map the major domains to their documentation and code entry points so readers can find the area they will work in first. Link one representative workflow and show the reading order from user or caller action to the rule that governs it, the implementation, and the tests that cover it. For a new project, link the first planned workflow and label it as planned until implementation is available.

## Feature reference

Use this sequence where it fits the audience:

1. **Role or audience at a glance.** Identify how access is granted, the landing surface, and the context the role can operate in.
2. **Navigation and entry points.** Map a visible label or API capability to its route, handler or component, and applicable gate. Include direct URLs, redirects, and compatibility paths where they affect the workflow. For background or API-only capabilities, use the real entry point.
3. **Use cases.** For recurring workflows, keep stable IDs and record goal, trigger, main steps, and result. A sequence diagram can show where multiple actors, services, or states meet. Link related use cases across audiences when they participate in the same workflow.
4. **Feature details and boundaries.** Cover rules, data scope, state changes, background work, and platform parity where relevant. Link cross-cutting rules in the security or data-flow reference. Point to concrete route declarations, policies, contracts, and tests.

## Security and access model

Describe who or what can perform each important action, which resources it can reach, and where the rule is enforced. Use the scopes supported by the implementation. Include authentication, roles, capabilities, sessions, and an access matrix where they apply.

| Project model | What to document |
| --- | --- |
| Multi-tenant application | How tenant context is established, where data is isolated, and which operations can cross tenant boundaries. |
| Single-tenant application | Which actions or resources are shared across the deployment, limited to an administrator, or scoped to a user or resource owner. Include team or project boundaries if the application enforces them. |
| Local or single-user tool | The operating-system identity, file and process permissions, access to credentials, and any external calls that affect the trust boundary. |
| Public application or service | Anonymous access, any separate privileged operations, and applicable publishing, integration, or request controls. |

A project can combine these models. Keep the reference proportional to its actual boundaries. For a small tool, an access section in the product overview can serve as the canonical reference, with a link from the index.

## UI and UX design system

- Anchor foundations to their sources. Cover color and semantic states, typography, spacing, layout and breakpoints, elevation, iconography, and motion where present. Identify token definitions and theme overrides, including brand, portal, and platform variants.
- Map common components to implementation and examples. Cover variants and states that shape behavior, such as loading, empty, error, success, disabled, focused, and permission-gated states. Include navigation, forms, dialogs, tables, and feedback patterns where the product uses them.
- Document responsive and mobile behavior, localization, keyboard navigation and focus, contrast, and reduced motion to the extent evidenced by code, tests, or observation. Label measured results and unverified expectations accurately.
- Link source paths for tokens and components, representative screens, existing design files or stories, and visual or accessibility tests. Record deliberate deviations where they matter to future changes. Treat examples and screenshots as evidence with a source and revision, and use sample data for captures.

## Evidence and scope

- Use repository-relative paths plus symbols, route names, contract identifiers, test names, or ADR IDs. Keep endpoint syntax, configuration keys, data scopes, and defaults exact. Protect credentials and real private data.
- Give behavior a clear status when relevant, such as source-verified, observed at runtime, feature-gated, retained for compatibility, deprecated, proposed, or awaiting verification. Where paths differ, record the role, client, or environment and the revision checked. Use reachable implementation to describe behavior and accepted decisions to describe intent. Link a historical commit when it explains why a path exists or how a regression occurred.
- Link existing specs for intent and relevant tests for executable evidence. Summarize the durable behavior in the technical reference and keep scope details and assertions in their source documents. Follow the project's current spec and test practices.
- Prefer a small linked reference for each distinct question. Split an oversized page by domain or audience while preserving inbound links and use-case identifiers. Avoid duplicating full permission matrices, route catalogs, or token lists across pages.

## Interactive companion

For a maintained walkthrough, keep an index that connects each stable use-case ID to its audience, module, and technical reference. Prefer capturing the running application with seeded sample data when the guide represents shipped behavior. Label simulated screens and actions as prototype examples. Document the guide's revision, build or capture commands, and release process. When a project already runs change-impact checks or packages the guide for releases, keep those mappings and artifacts aligned within the requested scope.
