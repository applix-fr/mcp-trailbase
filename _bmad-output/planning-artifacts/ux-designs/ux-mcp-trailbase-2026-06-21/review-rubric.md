# Spine Pair Review — mcp-trailbase

## Overall verdict

EXPERIENCE.md is strong — thorough, internally consistent, with excellent state coverage and eight well-structured flows. DESIGN.md is an empty token skeleton with zero resolved values, which is the critical blocker: no downstream consumer can source-extract from the visual contract. The pair passes mechanical checks for EXPERIENCE.md but fails at the token boundary. DESIGN.md must be populated before this pair is consumable.

---

## 1. Flow coverage — strong

All 8 Key Flows checked. Every flow has a named protagonist (Alex ×7, Priya ×1), 4–8 numbered steps, a clear climax beat, a resolution paragraph, and 1–3 edge-case subsections serving as failure paths. No flow is missing any required structural element.

### Findings

- **low** Structural deviation: flows use `**Edge case — ...**` subsections instead of the example convention's `Failure:` paragraph. The information is present but the pattern differs, which may confuse automated extractors expecting a singular "Failure:" line. (EXPERIENCE.md:328–577). *Fix:* Add a `**Failure:**` line per flow after the climax, or note in the section header that edge cases serve as failure paths.

---

## 2. Token completeness — broken

DESIGN.md frontmatter declares `colors: {}`, `typography: {}`, `rounded: {}`, `spacing: {}`, `components: {}` — **every token namespace is empty**. EXPERIENCE.md references **16 distinct tokens** across 5 namespaces. Zero resolve. This is the critical finding of the review.

EXPERIENCE.md Design Token References section (lines 612–627) explicitly acknowledges these as placeholders ("will be populated during Discovery"), which is honest but pushes the problem onto downstream consumers who need hex values, font stacks, and spacing constants now.

Design token references extracted from EXPERIENCE.md prose:

| Token | Ref location | Defined in DESIGN.md? |
|---|---|---|
| `{design.colors.error}` | line 614 | ❌ (empty) |
| `{design.colors.success}` | line 615 | ❌ |
| `{design.colors.warning}` | line 616, 182 | ❌ |
| `{design.colors.info}` | line 617 | ❌ |
| `{design.colors.muted}` | line 618 | ❌ |
| `{design.colors.confirm_prompt}` | line 619 | ❌ |
| `{design.typography.mono}` | line 620 | ❌ |
| `{design.typography.body}` | line 621 | ❌ |
| `{design.spacing.log_indent}` | line 622 | ❌ |
| `{design.spacing.section_gap}` | line 623 | ❌ |
| `{design.components.error_block}` | line 624 | ❌ |
| `{design.components.confirmation_banner}` | line 625 | ❌ |
| `{design.components.resource_card}` | line 626 | ❌ |
| `{design.components.tool_result}` | line 627 | ❌ |

### Findings

- **critical** Zero of 14 token references resolve to defined values in DESIGN.md. Downstream consumers (architecture, story-dev) cannot derive hex values, font stacks, spacing units, or component rendering specs from the spine pair. (DESIGN.md:8–12, EXPERIENCE.md:612–627). *Fix:* Populate all tokens with concrete values (terminal-safe hex or semantic colors, font stacks, spacing units, component rendering templates or references).

- **critical** Contrast targets for load-bearing color combinations (error on background, success on background, warning on background) are missing. Terminal accessibility depends on sufficient contrast ratios; without hex values this cannot be verified. (DESIGN.md:8). *Fix:* Add `dark`/`light` hex pairs to every color token and state minimum contrast ratios.

- **medium** Token category `rounded` is declared in DESIGN.md frontmatter but never referenced in EXPERIENCE.md. Not a defect per se, but it suggests the frontmatter was templated rather than tailored. (DESIGN.md:10). *Fix:* Either remove `rounded` or add EXPERIENCE.md references where border-radius semantics apply.

---

## 3. Component coverage — adequate

EXPERIENCE.md Component Patterns section (lines 98–221) provides detailed behavioral specs for 6 tool components: `login`, `get_record`, `create_record`, `propose_migration`, `call_endpoint`, and `confirm_action`/`reject_action` (paired). Each has signature, behavior description, and 6–8 state substates.

### Findings

- **high** Three MCP tools listed in the IA/Tools hierarchy (lines 63–64) have **no Component Patterns row**: `list_records`, `logout`, `refresh_session`. These are real tools a developer will call; downstream consumers need behavioral specs for them. (EXPERIENCE.md:63–64). *Fix:* Add Component Patterns rows for `list_records` (read, no guards, pagination semantics), `logout` (idempotent, invalidates token), and `refresh_session` (transparent retry, failure mode).

- **high** Terminology collision: Component Patterns section treats "component" as an MCP tool (behavioral). Design Token References section treats "component" as a visual rendering template (`error_block`, `confirmation_banner`, etc.). These are distinct concepts sharing a name, risking consumer confusion about which spec applies where. (EXPERIENCE.md:100 vs 624–627). *Fix:* Rename Design Token References to "Display Patterns" or "Output Templates" to disambiguate from MCP tool components.

---

## 4. State coverage — strong

All 8 IA surfaces have corresponding global states (lines 230–237). All 6 tool components have 5–8 explicit states (loading, success, 2–5 error variants, 1–3 edge cases). The error taxonomy (lines 241–250) enumerates 8 MCP error types with message patterns. State coverage is the strongest section of the spine.

### Findings

- **low** No explicit "offline" state for individual resource reads (e.g., `trailbase://schema` when TrailBase is unreachable). The `Network` error type covers this at the tool level, but the Resource URI tree (line 57–60) has no documented failure behavior per node. (EXPERIENCE.md:54–71). *Fix:* Add a note to the Resource Hierarchy stating that all resource URIs can return `Network` errors when TrailBase is unreachable.

- **low** Rate limiting beyond session budgets (e.g., per-second throttling, server-imposed rate limits) is not mentioned. If TrailBase itself enforces rate limits, the server should have a documented `RateLimited` error type. (EXPERIENCE.md:241). *Fix:* Add a `RateLimited` row to the error taxonomy or note that it maps to `Internal` in v1.

---

## 5. Visual reference coverage — thin (defensible)

No mockups/ or wireframes/ directory exists. No visual files anywhere in the spine directory. EXPERIENCE.md has zero inline mockup references (contrast with the example spines which link to `mockups/today-cold.html` etc.). The "Spine wins on conflict" statement is absent.

### Findings

- **medium** "Spine wins on conflict" statement is missing. Both example spines include this declaration of authority. Without it, a downstream consumer facing a conflict between EXPERIENCE.md and DESIGN.md (or another artifact) does not know which wins. *Fix:* Add `→ Spine wins on conflict.` to the EXPERIENCE.md header or Foundation section.

- **medium** No visual reference files exist. For a headless product this is partially defensible, but the Foundation section (lines 16–35) describes distribution, config paths, and platform support — all of which could benefit from a CLI help-output mockup or config-file screenshot. (EXPERIENCE.md:34). *Fix:* Generate at least one terminal mockup (e.g., `mockups/config-toml-vs-cli-args.md`) illustrating the config hierarchy.

---

## 6. Bloat & overspecification — adequate

EXPERIENCE.md is 627 lines — approximately 5× the length of the example spines (112–133 lines). Most of the bulk is justified by the product's complexity (8 tools, 8 flows, 3 modes, detailed state tables). However, structural redundancy is present.

### Findings

- **medium** Interaction Primitives pseudo-MCP call sequences (lines 259–307) restate interaction patterns already documented in Key Flows 3–4 and 7. The 40 lines of `Agent → Server → Agent → Dev` diagrams add readability but duplicate content. (EXPERIENCE.md:259–307). *Fix:* Replace with compact sequence diagrams or cross-reference to the Key Flows that illustrate each pattern. Reserve one canonical sequence (e.g., the Write flow) if a diagram is needed.

- **low** Error taxonomy table (lines 241–250) duplicates error types already listed per-component in State Patterns. Useful as a reference summary but adds ~15 lines of cross-referencing burden when a component's state changes. (EXPERIENCE.md:241–250). *Fix:* Ensure the taxonomy is auto-generated from component states, or add a warning that it's a summary and component-level tables are authoritative.

- **low** Foundation section includes distribution commands (`chmod +x`, Docker multi-arch, config TOML) which are closer to platform/ops decisions than UX specifications. (EXPERIENCE.md:29–34). *Fix:* Move detailed distribution and config path content to a "Developer Setup" appendix or reference the PRD, keeping Foundation focused on form-factor constraints.

---

## 7. Inheritance discipline — adequate with gaps

Component names are consistent across IA → Component Patterns → State Patterns → Key Flows. Token references consistently use the `{design.token.name}` brace syntax. All 8 flows reference the same tool names with matching semantics.

### Findings

- **high** Token references across EXPERIENCE.md use `{design.token.name}` syntax — but the token names in the Design Token References section (lines 614–627) use a different structural depth for one entry: `{design.components.tool_result}` (lowercase, underscore). All others use consistent dot-notation. If this is meant to match a concrete key in DESIGN.md, the naming matters. (EXPERIENCE.md:627). *Fix:* Normalize to `{design.components.toolResult}` or consistent kebab-case — whichever convention DESIGN.md adopts.

- **medium** EXPERIENCE.md references `{design.colors.warning}` inside prose at line 182 ("text in `{design.colors.warning}` text") — this is an inline token usage within a behavioral spec, embedding visual design into a behavioral document. Downstream consumers need to know whether this is a requirement (server emits ANSI) or a suggestion (client renders). (EXPERIENCE.md:182). *Fix:* Either (a) state this is an assumption the server _will_ emit ANSI codes (contradicting the Accessibility Floor assumption that the server never emits color), or (b) remove the color reference and express emphasis purely through text formatting.

---

## 8. Shape fit — strong

All required EXPERIENCE.md defaults are present: Foundation, Information Architecture, Voice and Tone, Component Patterns, State Patterns, Interaction Primitives, Accessibility Floor, Key Flows (8). Inspiration & Anti-patterns is present (bonus — not required but valuable). Dropped sections (Responsive & Platform) are defensible for a headless binary. DESIGN.md is missing all token values but its section structure (colors, typography, spacing, components) matches what EXPERIENCE.md references.

### Findings

- **medium** Accessibility Floor assumption at line 316 ("server should never emit ANSI escape codes") contradicts the Design Token References which define color tokens that could be interpreted as ANSI codes. The assumption says color is the client's job, but `{design.colors.*}` tokens and the inline `{design.colors.warning}` reference at line 182 imply the server may use color. This contradiction must be resolved. (EXPERIENCE.md:316 vs 182, 614–619). *Fix:* Add a design decision: either the server emits structured/rich output with color (ANSI), or it emits plain JSON/text and the client styles it. Both paths are valid, but they must be consistent.

---

## Mechanical notes

- **Frontmatter completeness:** EXPERIENCE.md frontmatter has `title`, `status: draft`, `created`, `updated`, `product`. DESIGN.md frontmatter has the same plus `tokens` with empty namespaces. Both are internally consistent.
- **Broken cross-refs:** All DESIGN.md token references appear only as brace-refs in EXPERIENCE.md; none resolve because DESIGN.md values are all empty. This is the single critical failure.
- **Naming inconsistency:** EXPERIENCE.md Design Token References section uses `{design.components.tool_result}` (line 627) — all other token names use dot-notation without underscores.
- **Decision log:** Single entry noting workspace initiation. No design decisions recorded about token values, mode semantics, budget numbers, or the ANSI color question.
- **Sources field:** EXPERIENCE.md has no `sources:` frontmatter field (both examples do). The decision log references the product scope but there's no formal trace to a PRD or requirements document.
