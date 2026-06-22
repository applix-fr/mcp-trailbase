# Edge Case Hunter — Exhaustive edge-case analysis

**Target:** Story 1.1 — Scaffold workspace Cargo, types domaine et hiérarchie d'erreurs
**Role:** You are an Edge Case Hunter. You walk every branching path and boundary condition in the diff below. You have read access to the project files if needed.

## Diff to review

(Same diff as Blind Hunter — see `review-1-1-blind-hunter.md` for the full diff content.)

## Project files for context

Key files in the project:
- `crates/mcp-trailbase-core/src/domain.rs` — Domain types (AccessMode, RiskLevel, Intention, Capabilities, TableInfo, RecordId, RecordData)
- `crates/mcp-trailbase-core/src/error.rs` — Error hierarchy (BackendError, PolicyError, McpError)
- `crates/mcp-trailbase-core/src/lib.rs` — Module declarations + re-exports
- `crates/mcp-trailbase-cli/src/main.rs` — CLI entrypoint + tests
- `Cargo.toml` — Workspace root
- `crates/mcp-trailbase-core/Cargo.toml` — Core dependencies
- `crates/mcp-trailbase-cli/Cargo.toml` — CLI dependencies
- `.gitignore` — Git ignore rules

## Focus areas

Walk every branching path in:

1. **AccessMode::from_str** — test every valid string ("read-only", "ro", "builder", "b", "admin", "a"), every common invalid input (empty string, whitespace, "READ-ONLY", "ReadOnly", null bytes, unicode, very long strings, strings with newlines)

2. **Intention::new** — test boundary conditions: empty string, whitespace-only, exactly 1 char, exactly 500 chars, 501 chars, unicode (char count vs byte count), strings with newlines, strings with null bytes

3. **BackendError::Network** — this variant wraps a `Box<dyn std::error::Error + Send + Sync>` via `#[source]`. Edge cases: threading (Send+Sync bounds), what happens when the inner error is itself a complex chain

4. **Error From conversions** — trace every possible input variant for each of the 3 conversions and verify every output variant mapping. Are any input variants silently lost or incorrectly mapped?

5. **Serde roundtrips** — what happens with enum unknown variants during deserialization? What about extra fields in structs? Missing fields?

6. **Capabilities struct** — can fields be completely absent from JSON? What about null values?

7. **RecordId** — what about empty strings? Very long strings? Unicode?

8. **RecordData** — what about deeply nested JSON? Circular references (not possible in serde_json but worth noting)? Non-UTF-8?

## Output format

Produce a Markdown findings list. Each finding should have:
- **Severity:** Critical / Major / Minor / Nitpick
- **Title:** One-line descriptive title
- **Path:** Which file and function/path
- **Input/condition:** The specific edge case tested
- **Expected behavior:** What should happen
- **Observed behavior:** What the code actually does (based on code analysis)
- **Recommendation:** How to handle this edge case if unhandled
