# Validation Report — mcp-trailbase

- **PRD:** `_bmad-output/planning-artifacts/prds/prd-mcp-trailbase-2026-06-21/prd.md`
- **Rubric:** `assets/prd-validation-checklist.md`
- **Run at:** 2026-06-21
- **Grade:** Fair

## Overall verdict

This PRD is strong on structure, strategic coherence, and scope honesty — the security-model-as-thesis is well-articulated, trade-offs are surfaced, and the feature set follows a unified arc. All seven rubric dimensions rate **strong** or **adequate**: no dimension is thin or broken. However, three critical findings (missing Glossary, two FRs with untestable testable consequences) and substantive adversarial findings (contradiction between "no raw SQL" and `propose_migration` accepting SQL, OAuth ambiguity, RLS identity ambiguity) mean the PRD needs a focused cleanup pass before it is build-ready. The adversarial and edge-case reviewers surfaced 77 additional findings, largely about unhandled boundary conditions — typical for a v1 draft and mostly resolvable during implementation or as Open Questions.

Grade **Fair** reflects the presence of critical-severity findings. Addressing the Glossary gap and the two unclear FRs would move this to **Good**; resolving the SQL contradiction and OAuth ambiguity would make it **Excellent**.

## Dimension verdicts

- Decision-readiness — strong
- Substance over theater — strong
- Strategic coherence — strong
- Done-ness clarity — adequate
- Scope honesty — strong
- Downstream usability — adequate
- Shape fit — strong

## Findings by severity

### Critical (5)

**[Rubric: Done-ness clarity] — FR-3 testable consequence not testable (§5.1 FR-3)**
"Format directement utilisable par l'agent" is undefined.
Fix: Specify exact shape (e.g., "Returns a JSON array of tool names matching the MCP ListTools response format for the current mode").

**[Rubric: Done-ness clarity] — FR-10 testable consequence subjective (§5.3 FR-10)**
"Guide l'agent dans une proposition complète" has no verifiable threshold.
Fix: Replace with concrete conditions (output must contain three sections with minimum lengths).

**[Rubric: Downstream usability] — Missing Glossary (cross-cutting)**
No single source of truth for domain nouns (mode, guard, policy, audit, resource, tool, prompt, RLS, rédaction, budget, session, token).
Fix: Add a Glossary section with 1–2 sentence definitions for each term.

**[Adversarial] — Contradiction: "No raw SQL" vs propose_migration accepts SQL (§9.2 / §5.2 FR-7)**
The PRD claims "no raw SQL" in §9.2, but FR-7 defines `propose_migration(description, sql_or_ddl)` which accepts SQL/DDL from the agent.
Fix: Either remove "no raw SQL" from §9.2, or replace `sql_or_ddl` with a typed migration DSL.

**[Adversarial] — OAuth: FR-4 promises it, Q-5 questions it (§5.2 FR-4 / §11 Q-5)**
FR-4 lists OAuth as supported, Q-5 asks if OAuth is in scope.
Fix: Either remove OAuth from FR-4 (email/password only for v1), or commit to OAuth in v1 and remove Q-5.

### High (8)

**[Rubric: Done-ness clarity] — FR-1 field-level contract unspecified (§5.1 FR-1)**
"Les champs diffèrent selon le mode" without specifying which fields per mode.
Fix: Add table mapping mode → field set.

**[Rubric: Decision-readiness] — [NOTE FOR PM] callouts absent at real tensions (§5.4)**
Guard budgets delegated to implementer without tagged callout.
Fix: Add `[NOTE FOR PM — validate guard budgets against real usage]`.

**[Rubric: Downstream usability] — CU protagonists inconsistent (§4.4 CU-1–5)**
"L'agent" and "Le développeur" alternate without consistency.
Fix: Standardize on human protagonist.

**[Adversarial] — Mode "admin" in v1 cannot administer anything (§9.3)**
Admin in v1 is essentially "auditor" — the name creates misleading expectations.
Fix: Either rename mode or add explicit warning.

**[Adversarial] — RLS identity ambiguity (§5.2 FR-5 / §7.1)**
No specification of which identity RLS is evaluated against (service account vs end-user).
Fix: Specify RLS identity model.

**[Adversarial] — Volume budgets bypassed via process restart (§5.4)**
Budgets reset on "reconnexion" — agent can crash/restart process to reset all budgets.
Fix: Specify server-side rate limiting with persistence.

**[Adversarial] — Dependency risk on rmcp crate (§10.1)**
No maturity analysis of rmcp vs official mcp-sdk-rust.
Fix: Add risk assessment to decisions.md or risk register.

**[Edge Case] — Budget exceeded: no error type (§5.4, NFR-3)**
"Guard déclenché" is the only description. No BudgetExceeded or RateLimit in error types.
Fix: Add error type to NFR-3.

**[Edge Case] — Token expiry mid-session: no auto-refresh (FR-4)**
No auto-refresh; agent must call refresh_session manually.
Fix: Specify auto-refresh or document manual requirement.

**[Edge Case] — Budget counter race condition (§5.4)**
Concurrent requests can both pass budget check before counter updates.
Fix: Specify atomic counter semantics.

### Medium (13)

**[Rubric]** Open Q-3 conflates two concerns (§11 Q-3)
**[Rubric]** FR-4 "durée à définir" is a dangling parameter (§5.2 FR-4)
**[Rubric]** SM-5 sits among operational SMs (§8 SM-5)
**[Rubric]** FR-6 "types de champs validés" — against what? (§5.2 FR-6)
**[Rubric]** NFR-3 error types not mapped to FRs (§6 NFR-3)
**[Rubric]** Guard budgets delegated without resolution (§5.4)
**[Adversarial]** propose_migration without apply_migration: half-shipped feature (FR-7)
**[Adversarial]** Migration risk heuristic is security theater (§5.4)
**[Adversarial]** Implementation rule presented as product requirement (§7.2)
**[Adversarial]** Time-to-first-query <5min vs reality of setup (§8 SM-1)
**[Adversarial]** Data exfiltration in read-only: risk under-assessed (§7.1, §9.4 R-3)
**[Adversarial]** No format spec for `data` field in CRUD tools (FR-6)
**[Edge Case]** Proposals lost on session end (FR-7)
+ 5 medium from edge case hunter (pagination defaults, migration heuristic completeness, confirmation timeout, audit storage unspecified, schema failure modes)

### Low (6)

**[Rubric]** No explicit "Differentiation" subsection (§1–2)
**[Rubric]** "Boom du self-hosted" claim unsourced (§2)
**[Rubric]** Untagged assumption on read-only data access (§7.1)
**[Rubric]** "Conséquences (testables)" naming misleading for prompts (§5.3)
**[Rubric]** No existing-code references to TrailBase API (§10/decisions.md)
**[Adversarial]** Endpoint classification mechanism unspecified (Q-2)
**[Adversarial]** No security testing criteria in success metrics (§8)
+ 4 low from edge case hunter (config validation, graceful shutdown, startup behavior, large dataset performance)

## Mechanical notes

- **Glossary drift:** No dedicated Glossary. Terms used consistently within body but without canonical source.
- **ID continuity:** All IDs contiguous. No gaps, no duplicates. All cross-references resolve.
- **Assumptions Index roundtrip:** A-1 through A-7 all appear inline and indexed. No orphaned assumptions.
- **CU protagonist naming:** CU-1–5 use mixed protagonists — inconsistent.
- **Required sections:** All expected sections present.

## Reviewer files

- `review-rubric.md`
- `review-adversarial-general.md`
- `review-edge-case-hunter.md`
