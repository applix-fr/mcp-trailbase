# PRD Quality Review — mcp-trailbase

## Overall verdict

This PRD is strong on structure, strategic coherence, and scope honesty — the security-model-as-thesis is well-articulated, trade-offs are surfaced, and the feature set follows a unified arc. It risks being **undercut by vague testable consequences in a few FRs and the absence of a Glossary**, which will force downstream story creation and architecture work to reverse-engineer domain definitions. With those gaps closed, this PRD is build-ready.

## Decision-readiness — strong

Trade-offs are named with what was ceded, not just what was chosen: tokens in memory vs disk (§5.2 FR-4, deferred to v1.1+), stdio vs HTTP transport (§9.1, deferred to v2), read-only seeing data vs not seeing it (§7.1, trade-off named explicitly). Open Questions (Q-1 through Q-6) are genuinely open — Q-5 "Support OAuth en v1 ou email/password seulement ?" has no planted answer. Admin mode limitations in v1 are explicitly stated (§9.3) rather than softened. The four-layer security model (Policy/Guard/Audit/External Hook) is decision-forward: each layer has a clear job and examples.

### Findings

- ****[high]** `[NOTE FOR PM]` callouts absent at real tensions** (§5.4) — "Paramètres de tuning, pas des exigences produit figées. À ajuster par l'implémenteur" delegates a PM-class decision (guard budgets) to the implementer without a tagged callout. *Fix:* Add `[NOTE FOR PM — validate guard budgets against real usage]` at the §5.4 header.
- ****[medium]** Open Q-3 conflates two concerns** (§11 Q-3) — "Persistance mémoire des tokens : acceptable pour des sessions > 24h ?" bundles UX (session length) with security (token lifetime in memory). *Fix:* Split into Q-3a (max session duration) and Q-3b (token persistence scope).
- ****[medium]** FR-4 "durée à définir" is a dangling parameter** (§5.2 FR-4, consequences) — `refresh_session` consequences say "durée à définir" without linking to Q-6 which asks the same question. *Fix:* Replace with "cf. Q-6" cross-reference.

## Substance over theater — strong

Three personas is the right count for a developer tool. The "Exécution — L'Agent IA" persona (§4.3) is unusual but earned: it explains why tool typing, resource contracts, and prompt structure matter — decisions that flow directly from that persona. The innovation claim (progressive introspection + three-mode deny-by-default security) is specific and differentiated from Supabase/PocketBase/Appwrite MCP proxies. NFRs have product-specific thresholds (200ms local reads, 10 concurrent ops, 3 retries exponential backoff) rather than boilerplate. The vision statement (§1 tagline) would not swap into another project unchanged.

### Findings

- ****[low]** No explicit "Differentiation" subsection** — the competitive gap is argued inline in §1 but a reader skimming for "how is this different from Supabase MCP" has to extract it. *Fix:* Add a 2-paragraph "Positioning" subsection to §2 referencing the three gaps (self-hosted, progressive introspection, deny-by-default).
- ****[low]** "Boom du self-hosted" claim is unsourced** (§2, third bullet). *Fix:* Add a footnote or citation, or soften to "observed trend."

## Strategic coherence — strong

The PRD has a clear thesis: a self-hosted-first MCP server for TrailBase with progressive introspection and a three-mode security model. Feature prioritization follows: read-only before builder before admin, resources before tools, stdio first, tokens in memory. Success Metrics validate the thesis (SM-1: time-to-query tests distribution; SM-3: zero unconfirmed destructive mutation tests the security model; SM-4: schema inference quality tests introspection). Counter-metrics are explicitly named (SM-1: "Ne pas sacrifier la sécurité") — this is rare and good practice. The MVP scope kind is a platform/security-capability play, not a feature list.

### Findings

- ****[medium]** SM-5 (GitHub stars) sits among operational SMs** (§8 SM-5) — it is self-described as "métrique de traction, pas un critère d'acceptation pour la v1" but its position in the SM table implies it carries equal weight to SM-1–SM-4. *Fix:* Move SM-5 to a "Post-launch success signals" subsection outside the primary SM table, or demote to a note in §3 (Objectifs Produit).

## Done-ness clarity — adequate

The PRD's best practice is the "Conséquences (testables)" block on every FR, which gives engineers verifiable conditions. The weakest entries undermine the pattern's reliability:

- FR-3: "Format directement utilisable par l'agent" (§5.1) — not testable. What format? What counts as "directly usable"?
- FR-10: "Guide l'agent dans une proposition complète : contexte, changement, impact" (§5.3) — subjective. What constitutes "complète"? How does the system validate this?
- FR-1: "Les champs diffèrent selon le mode" (§5.1) — which fields? Without a field-level contract, this is not verifiable.

NFRs are mostly crisp (200ms, 1s, 10 concurrent, 3 retries). One exception: "Les types de champs sont validés avant envoi à TrailBase" (FR-6) — validates against what schema?

### Findings

- ****[critical]** FR-3 testable consequence not testable** (§5.1 FR-3) — "Format directement utilisable par l'agent" is undefined. *Fix:* Specify the exact shape (e.g., "Returns a JSON array of tool names matching the MCP ListTools response format for the current mode").
- ****[critical]** FR-10 testable consequence subjective** (§5.3 FR-10) — "Guide l'agent dans une proposition complète" has no verifiable threshold. *Fix:* Replace with concrete conditions (e.g., "Output must contain exactly three sections: contexte (>50 chars), changement (SQL or endpoint spec), impact estimé (>20 chars)").
- ****[high]** FR-1 field-level contract unspecified** (§5.1 FR-1) — "Les champs diffèrent selon le mode" without saying which fields per mode. *Fix:* Add a table mapping mode → field set (or reference the mode matrix in §7.1 if it were extended with field-level detail).
- ****[medium]** FR-6 "types de champs validés" — against what?** (§5.2 FR-6) — Validates against TrailBase schema types or a local type map? *Fix:* Specify the validation source (e.g., "against the column types returned by trailbase://table/{name}").
- ****[medium]** NFR-3 error types referenced but not demonstrated** (§6 NFR-3) — Error types (Network/Auth/Forbidden/NotFound/Validation/Internal) are listed but no FR maps its error cases to these types (except FR-4 which mentions `Auth`). *Fix:* Add an "Error matrix" column or appendix mapping each FR's error conditions to MCP error types.

## Scope honesty — strong

Non-goals are stated as durable principles, not caveats (§9.2: no raw SQL, no destructive autonomy, no dashboard replacement, no multi-backend promise). The "Hors Scope v1" table (§9.1) is exemplary — each item names the deferred version and the reason. §9.3 ("Mode Admin en v1") is unusually honest about what admin *cannot* do, preventing scope creep from that direction. Assumptions Index (A-1 through A-7) is complete and every entry appears inline. Six Open Questions is appropriate for the stakes (developer tool, not life-critical).

### Findings

- ****[medium]** Guard budgets in §5.4 are marked "à ajuster par l'implémenteur" — this is an unresolved decision, not an implementation detail** (§5.4). *Fix:* Either (a) move these to Open Questions or (b) replace the delegation with an explicit `[NOTE FOR PM]` and A-3 reference.
- ****[low]** No `[ASSUMPTION]` callout on the claim that read-only needs data access for CU-2/CU-5** (§7.1, paragraph below mode table) — this is a design assumption (read-only sees user data) that should be tagged. *Fix:* Tag the sentence as `[ASSUMPTION: read-only requires data access to fulfill CU-2 and CU-5 — validated by developer interviews]`.

## Downstream usability — adequate

FR/UJ/SM/O/NFR/Q/A IDs are contiguous, unique, and cross-references resolve (using "cf. §X.Y" and "cf. A-X" consistently). Each section reads standalone. The two-crate architecture in decisions.md is clearly referenceable.

Two gaps lower this dimension:

1. **No Glossary.** Domain nouns are used consistently (mode, guard, policy, audit, resource, tool, prompt, RLS, rédaction, budget, session) but nowhere defined in one place. A downstream story writer needs to know: is "Guard" the same as "External Policy Hook"? Does "Policy" encompass "Guard"? What is a "session" in the token context vs. MCP session?
2. **CU protagonists are ambiguous.** CU-1 through CU-5 name "L'agent" as the actor, but the true user in most cases is "Le Développeur" acting through the agent. For story creation, knowing who to write acceptance criteria for matters.

### Findings

- ****[critical]** Missing Glossary** — no single source of truth for domain nouns (mode, guard, policy, audit, resource, tool, prompt, RLS, rédaction, budget, session, token). *Fix:* Add a Glossary section before §1 with 1–2 sentence definitions for each term, or as an appendix.
- ****[high]** CU protagonists name the agent, not the human** (§4.4 CU-1 through CU-5) — "L'Agent" and "Le développeur" alternate without consistency. Example: CU-2 says "L'agent liste des enregistrements" but the agent is the tool; the developer is the one who asked. *Fix:* Standardize CU phrasing: always start with the human protagonist ("Le développeur"), then describe what the agent does on their behalf.
- ****[low]** "Conséquences (testables)" naming is slightly misleading in two FRs** (FR-9, FR-10) — consequences for prompts are "le prompt structure" / "guide l'agent" which describe design intent, not system behavior. Consider renaming these to "Comportement attendu" or separating prompt-level from system-level consequences.

## Shape fit — strong

The PRD's shape matches its product: a developer-tool capability spec. Three personas (dev, team, agent) are appropriate — the "agent" persona is unconventional but genuinely load-bearing for MCP protocol decisions. UJs (Cas d'Usage) are at the right level of abstraction for a v1 developer tool. Security gets four subsections (§7.1–§7.5) which is proportional to how load-bearing it is. NFRs are platform-appropriate (latency on local instance, Rust async, static binary, Docker multi-arch). The decisions.md annex is well-scoped for an implementation reference without bloating the PRD.

### Findings

- ****[low]** No existing-code references to TrailBase's actual API surface** — for a brownfield project (building on top of TrailBase REST API), the PRD never cites a single endpoint or data type from TrailBase itself. *Fix:* Add one reference paragraph in §10 or decisions.md listing the TrailBase API endpoints the server consumes (e.g., `/api/tables`, `/api/records/{table}`, `/api/auth/login`).

## Mechanical notes

- **Glossary drift:** No dedicated Glossary. Terms are used consistently within the PRD body but without a canonical source. "Guard" and "External Policy Hook" are distinct in §7.3 vs §7.5 but the distinction is not captured in a single definition.
- **ID continuity:** All IDs are contiguous (FR-1–10, SM-1–5, O-1–5, NFR-1–5, Q-1–6, A-1–7, R-1–5, CU-1–5). No gaps, no duplicates. All cross-references resolve.
- **Assumptions Index roundtrip:** A-1 through A-7 all appear inline and are indexed. No orphaned assumptions.
- **UJ protagonist naming:** CU-1 through CU-5 use mixed protagonists — CU-1 "L'agent découvre" (agent), CU-3 "Le développeur demande" (developer). Not incorrect but inconsistent.
- **Required sections present:** Context/Problem (§1), Why Now (§2), Objectives (§3), Personas/UJs (§4), Scope (§5), NFRs (§6), Security (§7), Success Metrics (§8), Out of Scope (§9), Dependencies (§10), Open Questions (§11), Assumptions Index (final). All expected sections are present for a v1 PRD of this type.
