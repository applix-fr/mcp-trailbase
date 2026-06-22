# Edge Case Review: PRD mcp-trailbase

> Method: Exhaustive path enumeration. Discards handled cases — reports only unhandled paths.

---

## 1. Authentication & Session Lifecycle

### 1.1 — Token expiry mid-session: no auto-refresh mechanism
- **Where**: FR-4 (§5.2, line 127–135)
- **Path**: Agent holds a valid token. Token expires while a long-running operation (`call_endpoint`, `propose_migration`) is in progress. No auto-refresh is specified. `refresh_session` exists but is agent-driven — nothing triggers it automatically.
- **Missing**: Behavior when token expires mid-call. Whether `refresh_session` is callable after expiry. Auto-refresh policy.

### 1.2 — OAuth failure modes unspecified
- **Where**: FR-4 (§5.2, line 127)
- **Path**: `login` supports OAuth (mentioned alongside email/password). OAuth can fail via: network timeout, identity provider unreachable, user cancels, callback mismatch, authorization code expired.
- **Missing**: Specific error type for each OAuth failure. Timeout handling. Retry behavior.

### 1.3 — Login while already authenticated
- **Where**: FR-4 (§5.2)
- **Path**: Agent calls `login` while a valid session exists. Is this: a second concurrent session? An error (`SessionAlreadyExists`)? A silent re-login invalidating the old session?
- **Missing**: Behavior specification.

### 1.4 — Session timeout value undefined
- **Where**: FR-4 (§5.2, line 134), Q-6 (§11, line 404)
- **Path**: `refresh_session` extends session "durée à définir" — no value is defined.
- **Missing**: Default session TTL. Maximum TTL. Whether TTL is configurable.

### 1.5 — Token refresh failure after expiry
- **Where**: FR-4 (§5.2)
- **Path**: Token has already expired. Agent calls `refresh_session`. Does it fail because the expired token can no longer be refreshed? Or does refresh work even after expiry (grace period)?
- **Missing**: Refresh window / grace period specification.

---

## 2. Guard & Budget System

### 2.1 — Budget exceeded: behavior unspecified
- **Where**: FR-6 (line 158), FR-7 (line 170), FR-8 (line 181), §5.4 (line 206–213)
- **Path**: Agent exhausts `create_record` budget (100/session) or `call_endpoint` budget (50/session) or `propose_migration` slots (5). "Guard déclenché" is the only description.
- **Missing**: Is the result a typed error? (No `BudgetExceeded` or `RateLimit` in NFR-3 error list at line 226). Is it a blocking wait until reset? Clear error message format? Distinction between hard limit and soft warning?

### 2.2 — Budget counter atomicity / race condition
- **Where**: §5.4 (line 206–213)
- **Path**: Two concurrent requests simultaneously check budget → both see `count < limit` → both pass → budget is exceeded by 1.
- **Missing**: Atomicity guarantee for budget counters. Whether budget enforcement is checked before or after the backend call (TOCTOU race).

### 2.3 — Budget reset boundary ambiguous
- **Where**: §5.4 (line 208)
- **Path**: "Compteur reset à la reconnexion" — what constitutes "reconnexion"? TCP reconnect? New MCP session? `login` call? Server restart? CLI restart?
- **Missing**: Definition of the reset trigger. Whether budget is per-session or per-connection.

### 2.4 — Budget units inconsistent
- **Where**: §5.4 (line 208–210)
- **Path**: `create_record` uses "/session", `call_endpoint` uses "/session" for builder, but `propose_migration` uses "simultanées" (simultaneous). These are different semantics — one is a rate over time, the other is a concurrency limit.
- **Missing**: Consistent budget model. Whether "simultanées" means in-flight or pending.

### 2.5 — All 5 proposal slots used
- **Where**: §5.4 (line 209), FR-7 (§5.2, line 164–171)
- **Path**: Agent has 5 pending proposals. Calls `propose_migration` again.
- **Missing**: Does the agent get an error? Does the oldest proposal get evicted? Does the agent block? Proposal lifecycle is partially specified ("une soumise = une libérée") but release conditions are vague.

### 2.6 — Migration heuristic incomplete for SQL keywords
- **Where**: §5.4 (line 212)
- **Path**: Risk heuristic classifies by SQL keyword: DROP/ALTER → critical, CREATE → safe, default → risky. Keywords not enumerated: TRUNCATE, RENAME, REINDEX, VACUUM, GRANT, REVOKE, CREATE INDEX (could be heavy on large tables), INSERT...SELECT (could be massive).
- **Missing**: Complete keyword classification table. Fallback when heuristic is uncertain (beyond "default → risky").

### 2.7 — Invalid SQL in migration proposal
- **Where**: FR-7 (line 167)
- **Path**: Agent passes syntactically invalid or semantically impossible SQL to `propose_migration`.
- **Missing**: Validation step. Whether SQL is parsed. Error type for invalid SQL (`Validation` assumed but not confirmed). Whether partial parse feedback is returned.

---

## 3. Confirmation Mechanism

### 3.1 — Confirmation mechanism unspecified
- **Where**: §7.3 (line 271), FR-8 (line 179)
- **Path**: Critical endpoint or destructive action requires "confirmation explicite" before execution. MCP protocol (v1 via `rmcp`) has no native confirmation/approval flow — it is a request-response pattern.
- **Missing**: How is confirmation solicited from the user? Is it a two-step tool (e.g., `request_confirmation(id)` → `confirm_action(id)`)? Is it an out-of-band mechanism (e.g., side-channel via stdout)? Confirmation timeout? Confirmation rejection error? Confirmation ID format?

### 3.2 — Confirmation timeout
- **Where**: §7.3 (line 271)
- **Path**: Agent requests confirmation for a destructive action. User does not respond (away, crashed client).
- **Missing**: Confirmation timeout duration. Behavior on timeout (auto-deny? silent discard?).

### 3.3 — Confirmation rejected mid-session
- **Where**: §7.3
- **Path**: User explicitly rejects a confirmation. What is the error returned to the agent?
- **Missing**: Typed error for rejection. Whether the agent can retry.

---

## 4. Audit System

### 4.1 — Audit storage mechanism unspecified
- **Where**: §7.4 (line 277–283)
- **Path**: Every decision and action is logged. The spec defines the log format but not where logs are stored.
- **Missing**: In-memory buffer? Written to disk? Written to stderr? Sent to TrailBase? Log rotation policy.

### 4.2 — Audit failure impact on operation
- **Where**: §7.4
- **Path**: Audit logging is synchronous and the write fails (disk full, permissions error, network issue).
- **Missing**: Does the operation that triggered the audit succeed, fail, or proceed with degraded audit? Is audit synchronous or async?

### 4.3 — Audit storage bounds
- **Where**: §7.4
- **Path**: Session generates many operations. Audit log grows without bound.
- **Missing**: Retention policy. Maximum log size. Truncation/rotation behavior. Whether logs are readable via a tool.

### 4.4 — Audit PII redaction criteria
- **Where**: §7.4 (line 280)
- **Path**: Payload is "redigé si sensible" — but what is the criterion for "sensible"?
- **Missing**: Redaction policy. Column-name-based? Keyword-based? Size-based? Glob pattern? Whether redaction is configurable.

---

## 5. External Policy Hook

### 5.1 — External hook unreachable
- **Where**: §7.5 (line 287–289)
- **Path**: Admin configures an external hook (YAML, script, HTTP). Hook is unreachable (network down, script crashed, HTTP timeout).
- **Missing**: Default behavior on hook failure: allow, deny, or fail-open/fail-closed? Timeout value for HTTP hook.

### 5.2 — External hook returns invalid response
- **Where**: §7.5
- **Path**: Hook responds but with unparseable body, wrong format, or ambiguous result.
- **Missing**: Validation of hook response. Error handling for malformed responses.

### 5.3 — External hook not activated in v1
- **Where**: §7.5 (line 289)
- **Path**: Hook is "prévu dans l'architecture [...] mais non activé par défaut" in v1. What happens if an admin configures it anyway?
- **Missing**: Whether configuring the hook in v1 silently fails, errors, or works. Activation mechanism.

---

## 6. Read Operations

### 6.1 — Default pagination size unspecified
- **Where**: FR-5 (line 147)
- **Path**: `list_records` returns a paginated list. "taille de page max configurable" — but no default value is given.
- **Missing**: Default page size. Minimum/maximum. Whether page size is a parameter or config-only.

### 6.2 — Pagination mechanism unspecified
- **Where**: FR-5 (line 147)
- **Path**: "liste paginée" — but how? Cursor-based? Offset-based? Page-number-based?
- **Missing**: Pagination protocol. Whether next-page token is returned. How the agent requests the next page.

### 6.3 — Invalid filters
- **Where**: FR-5 (line 147)
- **Path**: Agent passes invalid filter syntax, non-existent column in filter, or type-mismatched filter value.
- **Missing**: Error type for invalid filters. Whether filter validation happens server-side. Whether schema is used to validate column names.

### 6.4 — Large cell values
- **Where**: FR-5
- **Path**: A column contains a very large value (e.g., 100MB JSON blob, base64 image).
- **Missing**: Truncation policy. Maximum response size. Whether the tool streams or buffers.

### 6.5 — Redaction for non-existent column
- **Where**: §7.1 (line 254), A-2 (line 409)
- **Path**: Admin configures redaction glob for a column that does not exist in any table (typo, table dropped, column renamed).
- **Missing**: Error at startup (config validation) vs silent no-op. Whether non-matching globs produce a warning.

### 6.6 — Redacted column used in filter
- **Where**: §7.1
- **Path**: A column is redacted for read-only mode (values hidden). Agent filters by that column. Does the filter silently match? Error?
- **Missing**: Whether redaction applies to filter parameters or only to returned values.

### 6.7 — Empty query result
- **Where**: FR-5
- **Path**: `list_records` returns zero matches, or `get_record` for an ID that never existed (vs recently deleted).
- **Missing**: Distinction between empty result set (`{"records": []}`) and not-found (`NotFound`). Whether these are the same error or different.

### 6.8 — Inconsistent results due to concurrent mutation
- **Where**: FR-5, NFR-2
- **Path**: Agent calls `list_records` concurrently with `create_record`/`update_record`. Result set may be inconsistent (phantom reads, non-repeatable reads).
- **Missing**: Isolation level guarantee. Whether results are point-in-time consistent.

---

## 7. Write Operations

### 7.1 — Unique constraint violation
- **Where**: FR-6 (line 155–159)
- **Path**: Agent creates a record with a value that violates a unique constraint.
- **Missing**: Error type (`Validation` assumed). Whether the error message includes the conflicting column/value.

### 7.2 — Partial update failure
- **Where**: FR-6 (line 156)
- **Path**: `update_record` sends multiple field changes; some succeed, some fail (type mismatch, constraint violation, RLS blocks subset).
- **Missing**: Whether the update is atomic (all-or-nothing). Partial-failure error format.

### 7.3 — Update non-existent record
- **Where**: FR-6
- **Path**: `update_record(table, id, data)` where `id` does not exist.
- **Missing**: Whether this returns `NotFound` or creates the record (upsert). Not specified.

### 7.4 — Null in non-nullable column
- **Where**: FR-6 (line 159), "Les types de champs sont validés"
- **Path**: Agent passes `null` for a non-nullable column. Field type validation is mentioned but not detailed.
- **Missing**: Whether validation covers nullability, length limits, enum values, format patterns. Error specificity.

### 7.5 — Circumventing migration controls via update_record
- **Where**: FR-6 vs FR-7
- **Path**: Could an agent drop a table by updating a system table or calling a destructive TrailBase endpoint through `update_record`/`call_endpoint` that TrailBase itself allows (bypassing the migration control)?
- **Missing**: Whether TrailBase RLS prevents this, or whether additional tool-level guards are needed.

---

## 8. Session & Proposal Lifecycle

### 8.1 — Proposals lost on session end
- **Where**: FR-7 (§5.2, line 167–170)
- **Path**: Agent builds 5 proposals. Session ends (logout, timeout, crash). Proposals are in-memory.
- **Missing**: Persistence of proposals. Whether proposals survive session restart. Warning on session end if proposals are pending.

### 8.2 — Proposals have no expiry
- **Where**: FR-7
- **Path**: A proposal sits in the 5-slot pool indefinitely (hours, days) because the admin never applies it.
- **Missing**: Proposal TTL. Eviction policy for stale proposals.

### 8.3 — Mode switching during active session
- **Where**: §7.1 (line 243–255)
- **Path**: Server is configured for mode X. Admin reconfigures to mode Y while a session is active. Do existing sessions inherit the new mode? Are they terminated?
- **Missing**: Mode-switching behavior at runtime. Whether mode is per-connection or per-session.

### 8.4 — Admin downgrades own session
- **Where**: §7.1
- **Path**: An admin user attempts to downgrade their own access mode (e.g., via a misconfigured `login`).
- **Missing**: Whether mode is hard-coded per connection or tied to credentials. Whether self-downgrade is possible.

---

## 9. Error Handling Completeness

### 9.1 — No typed error for budget exceeded
- **Where**: NFR-3 (line 226), §5.4
- **Path**: Budget guard triggers. NFR-3 lists `Network` / `Auth` / `Forbidden` / `NotFound` / `Validation` / `Internal`. None covers budget exceeded.
- **Missing**: `BudgetExceeded` or `RateLimit` error type.

### 9.2 — No typed error for guard rejection (confirmation denied)
- **Where**: NFR-3 (line 226), §7.3
- **Path**: Confirmation guard rejects an action.
- **Missing**: Error type for confirmation rejection.

### 9.3 — No typed error for guard timeout
- **Where**: NFR-3 (line 226), §7.3
- **Path**: Confirmation or external hook times out.
- **Missing**: Error type for guard timeout.

---

## 10. Startup & Configuration

### 10.1 — TrailBase unreachable at startup
- **Where**: §5.1 (line 96), §10.2
- **Path**: Server starts, tries to connect to configured TrailBase instance. Instance is down, unreachable, or misconfigured URL.
- **Missing**: Startup behavior: crash immediately? Retry loop with backoff? Start in degraded mode with limited capabilities? Timeout before giving up?

### 10.2 — Configuration validation
- **Where**: §7.2, §7.5, §5.4
- **Path**: Admin provides invalid config: bad URL, invalid mode, impossible redaction glob, invalid endpoint classification, external hook path that doesn't exist.
- **Missing**: Config validation step at startup. Whether errors are fatal or warnings. Error messages.

### 10.3 — Graceful shutdown
- **Where**: Cross-cutting
- **Path**: Server receives SIGTERM or MCP client disconnects.
- **Missing**: Graceful shutdown behavior: flush audit logs? Expire sessions? Clean up pending proposals? Timeout for shutdown?

---

## 11. Concurrency & Resilience

### 11.1 — Concurrency beyond 10 connections
- **Where**: NFR-2 (line 222)
- **Path**: More than 10 concurrent requests arrive. "Au moins 10" — beyond that, what happens?
- **Missing**: Degradation behavior: queuing? Connection rejection? Best-effort?

### 11.2 — Timeout values unspecified
- **Where**: NFR-4 (line 230)
- **Path**: "Timeouts, retries limités (3 tentatives, backoff exponentiel)" — but no timeout value per operation type.
- **Missing**: Read timeout, write timeout, connect timeout, total timeout per operation.

### 11.3 — Transparent reconnection with in-memory tokens
- **Where**: NFR-4 (line 230), A-1 (line 408)
- **Path**: "Reconnexion transparente" is specified, but tokens are in-memory. If the server process restarts, all sessions are lost.
- **Missing**: What "transparent reconnection" means when there is no state to reconnect to. Whether client must re-authenticate after server restart.

---

## 12. Endpoint System

### 12.1 — Endpoint does not exist
- **Where**: FR-8 (line 177)
- **Path**: Agent calls `call_endpoint` for an endpoint name that does not exist.
- **Missing**: Error type (`NotFound` assumed but not explicit).

### 12.2 — Endpoint returns unexpected response
- **Where**: FR-8 (line 177)
- **Path**: Endpoint returns non-JSON, binary data, extremely large response, or an error status code.
- **Missing**: Response validation. Maximum response size. Error pass-through vs wrapping.

### 12.3 — Endpoint classification not configured
- **Where**: §5.4 (line 211), A-5 (line 412)
- **Path**: Endpoint is deployed on TrailBase but the admin has not classified it in mcp-trailbase config. Default is `risky` — but what if no configuration file exists at all?
- **Missing**: Whether default classification applies globally. Whether unclassified endpoints are inaccessible.

---

## 13. Resources — Schema & Introspection

### 13.1 — Schema introspection partial failure
- **Where**: FR-2 (line 105)
- **Path**: Schema has 50 tables. Introspection fails on table #37 (permissions, network blip).
- **Missing**: Partial success behavior: return 36 tables and error for 1? Return nothing? Retry individual failures?

### 13.2 — Table with no columns
- **Where**: FR-2 (line 106)
- **Path**: A table exists with zero columns (edge case but possible with some DDL).
- **Missing**: Return format for zero-column table.

### 13.3 — Views vs tables not distinguished
- **Where**: FR-2 (line 100–108)
- **Path**: TrailBase may have views, materialized views, or virtual tables alongside regular tables.
- **Missing**: Whether `trailbase://schema` includes views. Whether `trailbase://table/{name}` accepts view names. Whether views are distinguished in the response.

### 13.4 — Special characters in table/column names
- **Where**: FR-2
- **Path**: Table or column name contains special characters, spaces, mixed case, or reserved words.
- **Missing**: Whether names are quoted/escaped in responses. Whether they are used raw in URLs.

### 13.5 — Large schema (hundreds of tables)
- **Where**: FR-2
- **Path**: Instance has 500+ tables. `trailbase://schema` returns everything at once.
- **Missing**: Whether schema resource supports pagination. Response size limit.

---

## 14. Security — Cross-cutting

### 14.1 — Inference attack via aggregated read-only queries
- **Where**: R-3 (§9.4, line 373)
- **Path**: Redaction hides column values in read-only mode. Agent can still infer values via multiple filtered `list_records` calls (e.g., binary search on a numeric column, boolean probing).
- **Missing**: Mitigation for inference attacks beyond row-level restrictions.

### 14.2 — Admin misclassifies dangerous endpoint as "safe"
- **Where**: R-4 (§9.4, line 374)
- **Path**: Admin marks a destructive endpoint as `safe` (misunderstanding, typo). The guard layer skips confirmation.
- **Missing**: Second-opinion mechanism or warning when classification contradicts heuristic analysis of endpoint behavior.

### 14.3 — Policy layer failure
- **Where**: §7.2 (line 261)
- **Path**: `AccessPolicy` implementation has a bug or misconfiguration. Does it deny-closed or allow-open? "Deny-by-default" is stated but is this enforced at the trait level or is it a convention?
- **Missing**: Whether there is a structural guarantee (design by contract, default implementation returning `false`) vs a convention.

---

## 15. Prompts

### 15.1 — explore-instance failure path
- **Where**: FR-9 (§5.3, line 189)
- **Path**: `explore-instance` prompt guides discovery. If schema introspection fails or TrailBase returns partial data mid-prompt, does the prompt handle gracefully or produce misleading synthesis?
- **Missing**: Error handling within prompt templates. Degraded prompt output.

### 15.2 — propose-change with invalid input
- **Where**: FR-10 (§5.3, line 198)
- **Path**: `propose-change` prompt structures a proposal. Agent provides incomplete or contradictory information.
- **Missing**: Validation within the prompt. Whether the prompt requires all fields or allows partial.

---

## 16. Performance (NFR-1)

### 16.1 — Remote instance performance
- **Where**: NFR-1 (line 218)
- **Path**: "instance locale" is the target for <200ms reads. The server may be pointed at a remote TrailBase (latency >50ms one-way).
- **Missing**: Whether NFR-1 applies only to local instances. Performance degradation model for remote.

### 16.2 — list_records on large dataset
- **Where**: FR-5, NFR-1
- **Path**: `list_records` on a table with millions of rows, even with pagination, first page may be slow if no index or complex filters.
- **Missing**: Whether 200ms target applies to paginated queries. Whether there's a query timeout independent of page size.
