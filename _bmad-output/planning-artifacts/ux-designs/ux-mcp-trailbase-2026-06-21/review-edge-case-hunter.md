# Edge Case Hunter Review — mcp-trailbase EXPERIENCE.md

## Overall verdict

The spec is well-structured with explicit state tables and per-tool edge case sections, but it systematically omits concurrent access guards, input size limits, crash recovery, and staleness scenarios. 21 unhandled edge cases were found: 4 critical, 7 high, 6 medium, 4 low. Most cluster around race conditions on shared counters, missing mid-operation failure handling, and unbounded resource consumption.

## Unhandled edge cases

- **[critical]** Race condition on budget counters (§ create_record / propose_migration). *Scenario:* Two concurrent `create_record` calls both pass the `budget >= 0` check before either decrements, allowing 101 creates on a 100-budget session. *Fix:* Use an atomic compare-and-swap (e.g., `AtomicU64::fetch_sub` with clamping to zero) so the budget check and decrement are indivisible.

- **[critical]** Confirmed action fails after budget is decremented (§ create_record / confirm_action). *Scenario:* Agent calls `confirm_action`, server decrements budget, then the TrailBase create call fails (network, conflict, constraint). Budget is gone, record was not created. *Fix:* Decrement budget *after* the TrailBase write succeeds, or implement a budget refund on write failure.

- **[critical]** No server-side guard against agent calling `confirm_action` autonomously (§ confirm_action / Agent behavior). *Scenario:* A buggy or malicious agent calls `confirm_action` without developer input. The spec delegates enforcement to the MCP client, but provides no defense in depth. *Fix:* Add a server-side flag: confirmations require a preceding developer-gesture token (a nonce the server issues and the MCP client must present on confirm). Alternatively, document the assumption as a known risk.

- **[critical]** Multi-statement SQL risk classification underspecified (§ propose_migration). *Scenario:* SQL `ALTER TABLE x ADD COLUMN y; -- DROP TABLE users;` contains a commented-out DROP. Naive keyword scan classifies as `critical`. Conversely, `DROP TABLE x; CREATE TABLE y;` is two statements — which risk level wins? *Fix:* Parse into individual statements, classify each, and report the highest risk with per-statement breakdown.

- **[high]** Schema cache staleness (§ all tool flows / mode: no restart). *Scenario:* A table is added/deleted in TrailBase while the MCP server is running. `trailbase://schema`, `trailbase://table/{name}` and `create_record` all operate on a potentially stale in-memory catalog. *Fix:* Add a TTL or version check for schema cache, or document that the server must be restarted to pick up schema changes.

- **[high]** No input size limits on tool payloads (§ all tools). *Scenario:* Agent calls `propose_migration` with 100 MB of SQL, or `create_record` with a 50 MB JSON blob. Server tries to parse/validate and OOMs. *Fix:* Enforce a maximum payload size (e.g., 1 MB for SQL, 256 KB for record data) before parsing.

- **[high]** Mid-request TrailBase failure not handled (§ all tools that call TrailBase). *Scenario:* In-flight HTTP request to TrailBase drops mid-response (TCP reset, half-open). Server hangs indefinitely or returns a non-specific error. *Fix:* Set a per-request timeout (default 30s) and map connection drops to a typed `Network` error with "connection lost mid-request".

- **[high]** Pending confirmation actions cause unbounded memory growth (§ confirm_action). *Scenario:* Agent calls `create_record` repeatedly without ever confirming or rejecting. Each call creates a new pending confirmation slot with a 60s TTL timer. If the agent pumps faster than 1/s, memory grows linearly. *Fix:* Enforce a maximum pending confirmations (e.g., 10 simultaneous) with an earliest-expiry eviction policy.

- **[high]** Refresh token lifetime not specified (§ login / session lifecycle). *Scenario:* Session token expires after 3600s. `refresh_session` is called transparently. But if the *refresh* token also expires (say after 24h), the developer gets a stale login prompt with no explanation. *Fix:* Document refresh token lifetime, and return a typed `Auth` error `"session expired — refresh token also expired, please re-authenticate"`.

- **[high]** call_endpoint 50-call budget ambiguous (§ call_endpoint). *Scenario:* Spec says "Budget: 50 calls/session (builder)". Unclear whether this is 50 calls total across all endpoints, or 50 per endpoint. Agent behavior and developer expectations differ. *Fix:* Specify clearly: "50 calls/session (shared across all endpoints)" or "50 calls/session per endpoint" and enforce accordingly.

- **[high]** System clock jump breaks confirmation timeout timer (§ confirm_action / Flow 7). *Scenario:* NTP sync or DST transition shifts system clock backward by 30s while a confirmation is pending. The 60s timer extends by 30s. Conversely, clock-forward shortens it. *Fix:* Use `Instant::now()` (monotonic clock) rather than `SystemTime::now()` for timeouts.

- **[medium]** Empty-string and missing-field validation not specified for tool parameters (§ login, get_record, create_record). *Scenario:* Agent calls `login("", "")`, `get_record("users", "")`, or `create_record("posts", {})`. The spec validates *TrailBase* responses but not the MCP tool parameters themselves. *Fix:* Add parameter validation at the tool boundary: reject empty strings, missing required params, and non-object data fields with a `Validation` error.

- **[medium]** `trailbase://schema` with 200+ tables exceeds MCP message size (§ resources). *Scenario:* Instance has 200 tables, each with 15 columns. Response exceeds the MCP client's message size limit or causes slow rendering. *Fix:* Add pagination or a `?prefix=` filter on the resource URI. Document the expected maximum.

- **[medium]** Broken stdio pipe not handled (§ all / platform). *Scenario:* MCP client crashes or closes stdin. Server continues running (orphan process) or errors without cleanup. *Fix:* Handle SIGPIPE / `EPIPE` on write: exit cleanly with a log message to stderr.

- **[medium]** DNS / TrailBase unreachable at startup vs lazily (§ Flow 1 / config). *Scenario:* Spec doesn't say whether the server validates `url` reachability at startup or on first tool call. Startup validation prevents a "connected but useless" state. *Fix:* Validate URL reachability lazily (first tool call) so the server can start without a running TrailBase, but document this behavior.

- **[medium]** Config error messages unspecified (§ Flow 8 / config). *Scenario:* Developer provides invalid TOML, missing URL, or an invalid mode name like `--mode superadmin` or `--mode "Builder "` (trailing space). Spec mentions "config error" but no format. *Fix:* Define exact error messages: `"Config error: invalid mode '{value}'. Valid: read-only, builder, admin"`, `"Config error: missing [instance] url"`, `"Config error: failed to parse {path}: {parse_error}"`.

- **[medium]** Admin has no protection against accidental destructive actions (§ Flow 5 / admin mode). *Scenario:* Admin in admin mode all day forgets and a destructive operation like `DROP TABLE` gets confirmed without extra warning (beyond the standard confirmation). *Fix:* Add an admin mode "safety level" config: `confirm_destructive = true` which adds a second confirmation for operations classified as `critical`.

- **[low]** No FK validation for create_record (§ create_record / Flow 3). *Scenario:* Agent creates a record with `author_id: "00000000-0000-0000-0000-000000000000"` — a valid UUID format but no matching user. Server validates types but not referential integrity. *Fix:* Optional: perform a `get_record` on FK references before create (can be expensive) — at minimum document that FK validation is TrailBase's responsibility.

- **[low]** SQL comments not handled in risk classification (§ propose_migration). *Scenario:* `-- DROP TABLE users; ALTER TABLE posts ADD COLUMN x TEXT` — comment-only DROP triggers critical classification. *Fix:* Strip SQL comments before keyword classification, or classify per-statement after full parse.

- **[low]** Agent spam: no rate limiting on auth attempts (§ login). *Scenario:* Buggy agent calls `login` 1000/s. Each call hits TrailBase auth endpoint. *Fix:* Add a simple per-second rate limit (e.g., 5 attempts/s) on the login endpoint with a typed `RateLimited` error.

- **[low]** Binary execution failure not addressed in first-contact flow (§ Flow 1). *Scenario:* Developer downloads `mcp-trailbase-linux-x86_64` on an aarch64 system. Binary fails with "Exec format error". Spec doesn't describe the experience. *Fix:* At startup, check the binary arch and emit a clear error: "Binary architecture mismatch: expected {arch} but running on {system_arch}. Download the correct binary from {release_url}".
