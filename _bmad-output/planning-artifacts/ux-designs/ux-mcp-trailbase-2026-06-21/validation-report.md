# Validation Report — mcp-trailbase

- **DESIGN.md:** `_bmad-output/planning-artifacts/ux-designs/ux-mcp-trailbase-2026-06-21/DESIGN.md`
- **EXPERIENCE.md:** `_bmad-output/planning-artifacts/ux-designs/ux-mcp-trailbase-2026-06-21/EXPERIENCE.md`
- **Run at:** 2026-06-21

## Overall verdict

EXPERIENCE.md is structurally strong — thorough state coverage, well-crafted flows, consistent voice. However, the spine pair fails at the token boundary: DESIGN.md is an empty skeleton with zero resolved values, making the visual contract unconsumable by downstream architecture or story-dev. Three additional reviewers (adversarial/security, edge case, accessibility) surface 7 critical, 18 high, 24 medium, and 17 low findings. The most urgent clusters are: (1) DESIGN.md tokens must be populated and the ANSI vs plaintext contradiction resolved, (2) confirmation provenance is entirely client-trusted with no server-side attestation, (3) SQL risk classification uses naive keyword heuristics that can be bypassed, (4) plaintext credentials in config TOML, (5) race conditions on budget counters and missing budget refund on write failure, and (6) hardcoded 60s timeout not configurable.

## Category verdicts

- Flow coverage — **strong**
- Token completeness — **broken**
- Component coverage — **adequate**
- State coverage — **strong**
- Visual reference coverage — **thin**
- Bloat & overspecification — **adequate**
- Inheritance discipline — **adequate**
- Shape fit — **strong**

## Findings by severity

### Critical (7)

**[Token completeness]** — Zero of 14 design tokens resolve (§ DESIGN.md:8-12, EXPERIENCE.md:612-627). *Fix:* Populate all tokens with concrete terminal-safe values.

**[Token completeness]** — Missing contrast targets (§ DESIGN.md:8). *Fix:* Add light/dark hex pairs to every color token and state minimum contrast ratios.

**[Adversarial]** — Confirmation provenance is entirely client-trusted (§ Component Patterns, L216-219). *Fix:* Add server-side confirmation attestation — require developer-provided nonce or session secret.

**[Adversarial]** — SQL risk classification uses keyword heuristics, not AST parsing (§ propose_migration, L167-172). *Fix:* Use AST-level SQL parsing, classify each statement independently.

**[Adversarial]** — Plaintext credentials in config file (§ Flow 1, L344-348). *Fix:* Use keyring, env var, or one-time setup token instead.

**[Edge case]** — Race condition on budget counters (§ create_record / propose_migration). *Fix:* Use atomic compare-and-swap.

**[Edge case]** — No budget refund on write failure (§ create_record / confirm_action). *Fix:* Decrement budget after write succeeds, or implement refund.

### High (18)

**[Component coverage]** — Missing Component Patterns for list_records, logout, refresh_session (§ EXPERIENCE.md:63-64). *Fix:* Add behavioral specs.

**[Component coverage]** — Terminology collision: "component" used for both MCP tools and visual rendering tokens (§ EXPERIENCE.md:100 vs 624-627). *Fix:* Rename "Display Patterns" or "Output Templates".

**[Inheritance discipline]** — Token naming inconsistency + prose contradiction (§ EXPERIENCE.md:627, 182, 316). *Fix:* Normalize naming. Resolve ANSI contradiction.

**[Adversarial]** — No server-side confirmation timeout visibility (§ Component Patterns, L213). *Fix:* Include `expires_at` and `remaining_ms` in confirmation responses.

**[Adversarial]** — No tool to enumerate pending confirmations (§ globally). *Fix:* Add `list_pending_confirmations()` tool.

**[Adversarial]** — Password appears in MCP client logs/stdout (§ login, L104-118). *Fix:* Support passwordless auth.

**[Adversarial]** — `reject_action` returns NotFound for already-resolved actions (§ L219). *Fix:* Return distinct `AlreadyResolved` error.

**[Adversarial]** — No secondary defense for misclassified endpoints (§ call_endpoint, L191-194). *Fix:* Require explicit safe-list signatures or always-confirm.

**[Adversarial]** — Budget exhausted trivially reset by restart (§ Flow 6, L515-518). *Fix:* Add time-dimensioned budget or tie to TrailBase token.

**[Adversarial]** — No persistent mode indicator in tool responses (§ Foundation, L43-51). *Fix:* Include `"_mode"` in every tool response.

**[Edge case]** — Schema cache staleness (§ All tool flows). *Fix:* Add TTL or version check for schema cache.

**[Edge case]** — No input size limits (§ All tools). *Fix:* Enforce max payload sizes before parsing.

**[Edge case]** — Mid-request TrailBase failure (§ All tools calling TrailBase). *Fix:* Set per-request timeout (default 30s).

**[Edge case]** — Unbounded pending confirmation memory growth (§ confirm_action). *Fix:* Enforce max pending confirmations (e.g. 10).

**[Edge case]** — Refresh token lifetime unspecified (§ login / session). *Fix:* Document refresh token lifetime.

**[Edge case]** — Endpoint budget ambiguity (§ call_endpoint). *Fix:* Specify shared vs per-endpoint budget.

**[Edge case]** — System clock jump breaks timeout (§ confirm_action / Flow 7). *Fix:* Use monotonic clock.

**[Accessibility]** — Hardcoded 60s confirmation timeout not configurable. *Fix:* Make configurable via config.toml / CLI arg.

**[Accessibility]** — Color-only risk display contradicts Accessibility Floor. *Fix:* Risk always communicated via text prefix.

### Medium (24)

*Token completeness:* Unused `rounded` token namespace.
*Visual reference:* Missing "Spine wins on conflict" statement. No visual reference files.
*Bloat:* Interaction Primitives duplicate Key Flows.
*Inheritance:* Color reference embeds visual into behavioral spec.
*Shape fit:* ANSI contradiction unresolved.
*Adversarial (8 findings):* Token swap/core dump vulnerability, schema info leaked through validation errors, RLS timing side channel, two agents racing on confirm_action, no confirmation on mode downgrade, agent frames confirmation text/whitewash risk, call_endpoint passes through raw endpoint errors, config file permissions not discussed.
*Edge case (6 findings):* Empty/missing field validation, 200+ table schema response size, broken stdio pipe, DNS unreachable at startup vs lazy, config error messages unspecified, admin lacks protection against accidental destructive actions.
*Accessibility (4 findings):* Confirmation timeout message inconsistent, no progress indicators, visual tokens suggest box layouts, multiple overlapping confirmations lack guidance.

### Low (17)

*Flow coverage:* Structural deviation from convention.
*State coverage:* No offline state for resources. No RateLimited error type.
*Bloat:* Error taxonomy duplicates component states. Distribution details better in PRD.
*Adversarial (4 findings):* Session/confirmation timeout interaction, no rate limiting at MCP layer, SQL duplicate heuristic, `_mode` not integrity-protected (accepted).
*Edge case (4 findings):* No FK validation for create_record, SQL comments not handled in risk classification, agent spam/no rate limit on auth, binary arch mismatch on first contact.
*Accessibility (4 findings):* Budget system 3 independent counters, password in cleartext example, no --help design, no terminal theme compatibility guidance.

## Reviewer files

- `review-rubric.md`
- `review-adversarial-security.md`
- `review-edge-case-hunter.md`
- `review-accessibility.md`
