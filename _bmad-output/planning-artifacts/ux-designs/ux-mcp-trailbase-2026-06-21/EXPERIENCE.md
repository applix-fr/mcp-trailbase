---
title: "mcp-trailbase Experience Spine"
status: final
created: 2026-06-21
updated: 2026-06-21
product: mcp-trailbase
sources:
  - "prd-mcp-trailbase-2026-06-21"
  - "brief-mcp-trailbase-2026-06-21"
---

# EXPERIENCE.md — mcp-trailbase

DESIGN.md is the visual/terminal identity reference (minimal — headless product).
DESIGN.md tokens referenced as `{design.token.name}`.

→ Spine wins on conflict.

---

## Foundation

**Form-factor:** Headless MCP server — a single Rust binary that communicates exclusively over stdio via the MCP protocol (JSON-RPC 2.0). The developer never interacts with it directly; their agent (Claude Code, Opencode, Codex) is the intermediary. All feedback arrives as structured MCP messages rendered in the terminal by the agent's UI.

**Clients:** All three are terminal-based CLI MCP consumers:
- **Claude Code** (`claude`): Interactive REPL-style terminal session. Shows tool results inline.
- **Opencode** (`opencode`): AI-pair-programmer CLI. Renders MCP responses as rich terminal output.
- **Codex** (`codex`): Agentic CLI. Executes chains of tool calls autonomously or with user approval.

No client has a GUI, browser, popup, or notification system. The developer reads text output in their terminal. Every interaction is mediated by the agent's natural language framing around tool results.

**Platforms:** Linux (primary — musl binary), macOS (tested), Windows (WSL2 only). [ASSUMPTION: WSL2 is the only supported Windows path in v1; native Windows may follow.]

**Distribution:**
- GitHub release: statically linked musl binary (`mcp-trailbase-linux-x86_64`, `mcp-trailbase-linux-aarch64`, macOS ARM/Intel)
- Docker multi-arch image (`ghcr.io/herold/mcp-trailbase`)
- Download, `chmod +x`, configure path in the MCP client's config file, and connect

**Config hierarchy:** CLI args > env vars > config TOML > defaults. The TOML file lives at `~/.config/mcp-trailbase/config.toml`.

**Credentials:** Passwords must NEVER be stored in config TOML. Use `MCP_TRAILBASE_PASSWORD` env var or `~/.config/mcp-trailbase/credentials` with `chmod 600`. The config TOML references a credential source, not the credential itself.

**Confirmation timeout:** Default 60s, configurable via `confirm_timeout_seconds` in config.toml (min 30s, max 300s).

---

## Information Architecture

The IA has two layers: what the protocol exposes (MCP primitives) and what the developer perceives through their agent's framing.

**Mode indicator:** Every tool and resource response includes a `"_mode"` field indicating the current mode (e.g. `"_mode": "read-only"`). This ensures the developer and agent always have persistent visibility of the active access scope.

### Three Modes as Scopes of Trust

The mode defines a contract between the developer and the agent. Switching mode is a config change + server restart — it is not performable via MCP tool.

| Mode | Developer Intent | Agent Can See | Agent Can Do |
|------|-----------------|---------------|--------------|
| **read-only** | "Look but don't touch" | Schema (names, types), records, instance version, capabilities summary | get_record, list_records, login/refresh/logout |
| **builder** | "Help me build, but check my work" | Full schema, all records, migration plans, endpoint contracts | Above + create_record, update_record, propose_migration, call_endpoint |
| **admin** | "Full access, every move logged" | Everything including config, logs, diagnostics | Above (unlimited volume) + full visibility |

### MCP Primitives Hierarchy

```
MCP Surface
├── Resources (state / context — "what is true")
│   ├── trailbase://instance         — version, health, capabilities
│   ├── trailbase://schema           — table catalog
│   ├── trailbase://table/{name}     — column detail per table
│   └── trailbase://capabilities     — allowed operations for current mode
├── Tools (actions — "do something")
│   ├── login / refresh_session / logout
│   ├── get_record / list_records
│   ├── create_record / update_record
│   ├── propose_migration
│   └── call_endpoint
│   └── confirm_action / reject_action  (cross-cutting — exist in all modes)
└── Prompts (guided reasoning — "help me think")
    ├── explore-instance
    └── propose-change
```

### Capabilities Exposure

`trailbase://capabilities` is the agent's mirror. It returns exactly the tools/resources the current mode allows. In read-only mode, the agent sees `["get_record", "list_records", "login", "refresh_session", "logout"]` — no write operations are listed. The agent should use this resource at initialize to calibrate its behavior.

**Pattern:** read-only agents should call `trailbase://capabilities` on connect and never attempt write operations. Builders should check before proposing.

---

## Voice and Tone

The server speaks **MCP protocol messages** — JSON-RPC 2.0 with standardized error codes. The agent translates these for the developer. But the server's error messages, resource descriptions, and confirmation prompts are human-readable strings embedded in the protocol.

**Tone principles:**

| Principle | Why | Example |
|-----------|-----|---------|
| **Machine-first, human-readable** | Messages are parsed by agents and read by developers | `confirmation_required(id: "mig-3", description: "Propose migration: ALTER TABLE users ADD COLUMN api_key TEXT")` |
| **Precise, not chatty** | Terminal real estate is scarce | Avoid "We're sorry, but..." — use "create_record denied: budget exhausted (100/100)" |
| **Actions are noun-verb pairs** | Enables agent parsing | `{ tool: "create_record", table: "posts", data: {...} }` — not "creating a new record in the posts table" |
| **Errors carry categories** | Agents match on error type | `{ error: "BudgetExceeded", message: "create_record: session budget exhausted (100/100)" }` |

**Never use** emoji, markdown formatting in tool output (the agent wraps it), passive voice, or vague guidance ("try again later"). The server output is consumed by machines and read by humans — structured JSON with clear string messages.

**Payload size limits:**
- SQL (propose_migration): max 1 MB
- Record data (create_record, update_record): max 256 KB
- Endpoint params (call_endpoint): max 256 KB
- Login credentials: max 4 KB per field
- Agent MUST show `_mode` active in every interaction for safety awareness.

---

## Component Patterns

Each MCP tool is a "component" in behavioral terms. Below are the specs for the key ones.
Note: "Component" here means MCP tool behavior. Visual rendering tokens are documented under Display Patterns.

> **Budget atomicity:** Budget counters use atomic operations (compare-and-swap). The decrement happens AFTER the TrailBase write succeeds. If the write fails, the budget is NOT consumed. Maximum 10 pending confirmations per session to prevent memory exhaustion.

### login

**Signature:** `login(email: String, password: String) -> Result<SessionInfo, AuthError>`

**Behavior:**
- First tool call typically made by the agent on connect (if configured with credentials).
- Credentials are sent once, token stored in memory. No disk persistence in v1.
- On success: returns `{ session_token: "...", refresh_token: "...", expires_in: 3600 }`.
- On failure: returns `Auth` error. Agent should prompt developer for credentials.

**States:**
- **Loading:** No loading state — this is a single request/response.
- **Empty:** N/A (returns session or error).
- **Error — Auth:** `401 Invalid credentials` — agent asks developer for correct credentials.
- **Error — Network:** `502 TrailBase unreachable at http://localhost:9400` — agent suggests checking TrailBase is running.
- **Edge case — already authenticated:** Server returns existing session silently (idempotent).
- **Edge case — expired token:** `refresh_session` is called transparently by the agent before subsequent requests.

### get_record

**Signature:** `get_record(table: String, id: String) -> Result<Record, NotFound | Forbidden | Network>`

**Behavior:**
- Read-only compatible. No guards, no confirmation.
- Returns the full record respecting RLS for the service account.

**States:**
- **Loading:** Agent shows "Fetching record from users/abc-123..."
- **Success:** Agent renders record fields as structured text.
- **Empty — NotFound:** `{ error: "NotFound", message: "Record 'abc-123' not found in table 'users'" }`
- **Error — Forbidden:** `{ error: "Forbidden", message: "get_record denied: current mode does not have read access to table 'secrets'" }` — suggests mode upgrade.
- **Edge case — table doesn't exist:** `NotFound` with table name in message.
- **Edge case — RLS filter:** Record exists but is invisible to the service account — returns `NotFound` (RLS semantics).

### create_record

**Signature:** `create_record(table: String, data: Object) -> Result<Record | BudgetExceeded | Forbidden | ConfirmationRequired>`

**Behavior:**
- Builder+ only. Read-only → `Forbidden`.
- Check budget first (max 100/session). Exhausted → `BudgetExceeded`.
- If budget available: returns `confirmation_required(id, description)`.
- On confirmation (via `confirm_action`): creates record, decrements budget, returns record.
- On rejection (via `reject_action`): returns `ConfirmationRejected`. Budget is NOT decremented.
- On timeout (60s): auto-denies. Budget is NOT decremented.

**States:**
- **Loading:** Agent shows "Requesting confirmation to create record in posts..."
- **Pending (confirmation):** `confirmation_required(id: "create-4", description: "Create record in table 'posts': {\\"title\\": \\"Hello\\", \\"body\\": \\"World\\"}", timeout: 60)` — agent presents this to developer in their terminal, waiting for `confirm_action` or `reject_action`.
- **Success (after confirm):** Record returned. Agent shows "Created record posts/abc-123".
- **Error — Forbidden:** Read-only mode. Suggests switching to builder mode.
- **Error — BudgetExceeded:** `{ error: "BudgetExceeded", message: "create_record: session budget exhausted (100/100). Reconnect to reset." }`
- **Error — Validation:** `{ error: "Validation", message: "Field 'title' is required (type: text, max_length: 255)" }` — includes schema hint.
- **Error — ConfirmationRejected:** `{ error: "ConfirmationRejected", message: "Action 'create-4' was rejected by user" }`
- **Error — ConfirmationTimeout:** `{ error: "ConfirmationRejected", message: "Action 'create-4' timed out (60s)" }`
- **Edge case — table has required fields:** Server validates against schema before confirmation prompt.
- **Edge case — concurrent operations:** Each pending confirmation has a unique ID; overlapping confirmations don't interfere.

### propose_migration

**Signature:** `propose_migration(description: String, sql: String) -> Result<MigrationPlan | BudgetExceeded | Forbidden>`

**Behavior:**
- Builder-only. Admin also has it (inherited). Read-only → `Forbidden`.
- Check pending budget (max 5 simultaneous proposals). Exceeded → `BudgetExceeded`.
- Parse SQL and classify risk by heuristics:
  - Contains `DROP` → `critical`
  - Contains `ALTER` → `risky`
  - Contains `CREATE` → `safe`
  - Default → `risky`
- Returns plan `{ plan_id, diff, impact_summary, risk_level }` after confirmation.

**States:**
- **Loading:** Agent shows "Analyzing migration SQL..."
- **Pending:** Confirmation prompt with diff + risk level.
- **Success (after confirm):** Plan stored. Agent shows "Migration proposal 'mig-2' ready for review by an admin".
- **Error — BudgetExceeded:** `{ error: "BudgetExceeded", message: "propose_migration: maximum 5 pending proposals reached. Resolve or reject a pending proposal before creating a new one." }`
- **Error — Validation:** SQL parse failure — server returns a validation error with the failing position.
- **Edge case — empty SQL:** Rejected at validation.
- **Edge case — same SQL as existing proposal:** Server detects duplicates and warns.
- **Edge case — risk classification says critical but developer still wants to propose:** Confirmation message prefixes the risk level with `RISK: CRITICAL —` in plain text. Color (`{design.colors.warning}`) is applied by the client MCP — the server only emits the text prefix.

### call_endpoint

**Signature:** `call_endpoint(endpoint: String, params: Object) -> Result<EndpointResult | BudgetExceeded | Forbidden | ConfirmationRequired>`

**Behavior:**
- Builder+ only. Read-only → `Forbidden`.
- Budget: 50 calls/session (builder), unlimited (admin).
- Risk classification (configurable per endpoint):
  - `safe` → no confirmation needed.
  - `risky` (default) → confirmation required.
  - `critical` → confirmation required + admin only.

**States:**
- **Loading:** Agent shows "Calling endpoint /api/generate-report..."
- **Pending (if risky/critical):** Confirmation with endpoint name + params.
- **Success:** Result returned as raw JSON. Agent renders appropriately.
- **Error — BudgetExceeded:** `{ error: "BudgetExceeded", message: "call_endpoint: session budget (50) exhausted. Admin mode has unlimited calls." }`
- **Error — Endpoint not found:** `NotFound` with explanation.
- **Error — Endpoint runtime error:** Endpoint returns error — server passes it through as `Internal` with the endpoint's error message.
- **Edge case — endpoint doesn't exist:** `NotFound`.
- **Edge case — endpoint misconfigured:** Server returns classification error. Agent should suggest checking configuration.

### list_records

**Signature:** `list_records(table: String, filters: Object, limit: Number, offset: Number) -> Result<RecordList, NotFound | Forbidden | Network>`

**Behavior:**
- Read-only compatible. No guards, no confirmation.
- Returns paginated results. Default page size configurable (max 100).
- Filters are passed as key/value pairs matching column names.
- RLS respected for the service account.

**States:**
- **Loading:** Agent shows "Listing records from users..."
- **Success — has results:** Returns `{ records: [...], total: number, limit: number, offset: number }`. Agent renders as formatted list.
- **Success — empty:** Returns `{ records: [], total: 0 }`. Agent says "No records found matching the filters."
- **Error — Forbidden:** Read-only allowed in all modes; Forbidden only if the table itself is restricted.
- **Error — NotFound:** Table does not exist.
- **Edge case — no filters:** Returns all records up to the page limit. Agent should mention the total count.
- **Edge case — large result set:** Pagination enforced. If results exceed the page size, the agent should note "Showing first N of M records."
- **Edge case — invalid filter:** Server validates filter field names against schema. Returns Validation for unknown columns.

### logout

**Signature:** `logout() -> Result<Ok, Auth>`

**Behavior:**
- Available in all modes.
- Idempotent: calling logout when not authenticated returns Ok.
- Invalidates the in-memory session token. Subsequent tool calls return Auth.
- Does NOT terminate the process — the server stays running, ready for a new `login`.

**States:**
- **Loading:** No loading state.
- **Success:** Agent confirms "Disconnected from TrailBase."
- **Error — already logged out:** Returns Ok (idempotent). Agent ignores.
- **Edge case — pending confirmations:** Logout cancels all pending confirmations (auto-deny). Agent should warn if any were active.

### refresh_session

**Signature:** `refresh_session() -> Result<SessionInfo, Auth>`

**Behavior:**
- Available in all modes.
- Called transparently by the agent when a tool call returns Auth with "token expired".
- On success: extends the session. Agent retries the original tool call.
- On failure (refresh token also expired): returns Auth. Agent prompts developer for full re-login.

**States:**
- **Loading:** No loading state (transparent retry).
- **Success:** New session info with extended expiry. Agent retries original call.
- **Error — Auth:** Both session and refresh tokens expired. Agent tells developer "Your session has expired — please log in again."
- **Edge case — multiple concurrent refreshes:** First refresh wins. Subsequent calls return the updated session.
- **Edge case — no original session:** Returns Auth. No session to refresh.

### confirm_action / reject_action

**Signature:** `confirm_action(id: String) -> Result<ActionResult | NotFound | ConfirmationRejected>`
`reject_action(id: String) -> Result<ActionResult | NotFound>`

**Behavior:**
- Available in all modes (you always need to be able to confirm/reject something you triggered).
- 60s timeout on the server side. After timeout, the pending action is auto-denied.
- Unique ID per pending action. IDs are monotonically increasing or UUIDs scoped to session.

**Key patterns:**
- The agent calls `confirm_action` or `reject_action` in response to developer input, not autonomously.
- If the agent calls `confirm_action` without developer input, this is a client-side violation (the MCP client should require user approval for this tool). Server-side attestation is deferred to v1.1.
- `confirm_action` on an already-resolved ID returns `AlreadyResolved` (with outcome: confirmed/rejected/timed out).
- `confirm_action` on an expired ID returns `ConfirmationRejected` with reason "timed out".
- `confirm_action` on an ID that never existed returns `NotFound`.
- Max 10 simultaneous pending confirmations per session. Beyond that, new write attempts are rejected with `BudgetExceeded`.
- `reject_action` returns the same response types as `confirm_action` (AlreadyResolved for resolved IDs, NotFound for never-existing).
- Timers use the system monotonic clock (`Instant::now()` equivalent), NOT wall-clock time, to avoid DST/NTP-induced drift.

---

## State Patterns

Because the server is headless, all states are expressed as MCP messages the agent renders.

### Global states

| State | Manifestation | Agent Behavior |
|-------|---------------|----------------|
| **Uninitialized** | Server is running but not authenticated | Agent calls `login` with configured credentials (or prompts developer). All tool calls before login return `Auth`. |
| **Authenticated (idle)** | Token in memory, session active | Agent can make any tool call permitted by mode. |
| **Token expired** | Subsequent request returns `Auth` error | Agent calls `refresh_session` transparently — retries original request. If refresh fails, re-prompts for login. |
| **Budget exhausted** | Tool returns `BudgetExceeded` | Agent informs developer. `[ASSUMPTION: Agent should not retry — developer must reconnect to reset budgets.]` |
| **Disconnected** | Server process exits or stdio closes | Agent reports connection lost. Developer restarts server. |
| **Mode mismatch** | Tool returns `Forbidden` | Agent reports the operation is not available in current mode and suggests the required mode. |

### Error type taxonomy

| MCP Error | When | Message Pattern |
|-----------|------|----------------|
| `Network` | TrailBase unreachable, DNS failure, connection refused | `trailbase:// unreachable at {url}: {details}` |
| `Auth` | Invalid credentials, expired token, not logged in | `Authentication required: {details}` |
| `Forbidden` | Operation not allowed in current mode | `{tool} denied: current mode ({mode}) does not permit this operation. Required: {required_mode}+` |
| `NotFound` | Record, table, or migration plan not found | `{resource} '{name}' not found in {scope}` |
| `Validation` | Invalid input, type mismatch, missing required field | `Validation error in {field}: {message} (expected: {type})` |
| `BudgetExceeded` | Session budget exhausted | `{tool}: session budget exhausted ({used}/{limit}). Reconnect to reset.` |
| `ConfirmationRejected` | User rejected or timed out | `Action '{id}' was {rejected|timed out} ({description})` |
| `Internal` | Unexpected server error | `Internal error: {message} — check server logs for trace ID {trace_id}` |
| `RateLimited` | Per-second throttling exceeded | `{tool}: rate limit exceeded ({limit}/s). Wait {retry_after}s before retrying.` |

All tool and resource responses include `"_mode": "<current-mode>"` and (where applicable) `"_budget": { "creates": "N/100", "endpoints": "N/50", "migrations": "N/5" }`.

---

## Interaction Primitives

Four fundamental interactions — each with guard/security behavior.

### 1. Read (get_record, list_records, resources)

```
Agent → Server:  get_record("users", "abc-123")
Server → Agent:  {"id": "abc-123", "name": "Alex", "email": "alex@example.com"}
Agent → Dev:     "Found user Alex (alex@example.com)"
```

**Security:** No guards. RLS enforced at TrailBase level. Read-only mode gets column redaction if configured.

### 2. Write (create_record, update_record)

```
Agent → Server:  create_record("posts", {"title": "Hello"})
Server → Agent:  confirmation_required("create-4", "Create record in table 'posts'")
Agent → Dev:     "I need to create a record in 'posts' with title 'Hello'. Confirm? (60s timeout)"
Dev → Agent:     "Yes, go ahead"
Agent → Server:  confirm_action("create-4")
Server → Agent:  {"id": "post-789", "title": "Hello", "created_at": "..."}
Agent → Dev:     "Post created (id: post-789)"
```

**Security guards:** Budget check (100/session), confirmation (60s timeout → auto-deny), mode check, validation against schema.

### 3. Propose (propose_migration)

```
Agent → Server:  propose_migration("Add API key column", "ALTER TABLE users ADD COLUMN api_key TEXT")
Server → Agent:  confirmation_required("mig-3", "Migration plan: add api_key to users [risk: risky]")
Agent → Dev:     "Risk: risky. This ALTER adds api_key to users. Confirm? (60s)"
Dev → Agent:     "Looks good, confirm"
Agent → Server:  confirm_action("mig-3")
Server → Agent:  {"plan_id": "mig-3", "diff": "+COLUMN api_key TEXT", "risk": "risky"}
Agent → Dev:     "Migration proposed as 'mig-3'. An admin can review and apply."
```

**Security guards:** Budget (max 5 pending), risk classification, confirmation. Plan is NOT applied — only stored for admin review.

### 4. Confirm (confirm_action / reject_action)

```
Agent → Dev:     "Pending action 'create-4': Create record in 'posts'. Confirm or reject? (45s left)"
Dev → Agent:     "Reject that"
Agent → Server:  reject_action("create-4")
Server → Agent:  {"status": "rejected", "id": "create-4"}
Agent → Dev:     "Create cancelled."
```

**Security:** Cross-cutting primitive. Available in all modes. 60s timeout. Once resolved, ID cannot be reused.

---

## Accessibility Floor

Because the product is terminal-based and every interaction flows through an MCP client that renders text:

- **Screen reader compatible:** All information is text. The agent renders tool results as structured text, which screen readers can consume. No images, no canvas, no inaccessible widgets.

- **Color-independent:** The server emits plain JSON/text with no ANSI escape codes. Any color is added by the MCP client (Claude Code, Opencode, etc.) or the developer's terminal theme. Error severity is conveyed by the error type string, not color. Design tokens in `{design.colors.*}` are for client-side rendering only.

- **Clear messages:** Every error includes the operation, the reason, and where applicable a suggestion. `Forbidden` messages include the required mode. `BudgetExceeded` messages include the counter and what to do.

- **Keyboard-only:** All interaction is keyboard-driven. Typing or voice-to-text. No mouse, no click targets, no drag-and-drop.

- **No audio-only cues:** The server never beeps or plays sounds. All feedback is textual.

- **CLI `--help` entry point:** The server MUST provide a comprehensive `--help` output listing all CLI flags, environment variables, config paths, mode descriptions, and example invocations. This is the primary accessibility entry point for new users.

---

## Key Flows

### Flow 1: First Contact — Alex discovers and connects

**Protagonist:** Alex, a backend developer who self-hosts TrailBase for a side project.

**Setup:** Alex just deployed TrailBase on their homelab server (`trailbase.internal:9400`). They run Claude Code every day and want their AI to understand the project's database without manual explanation.

**Steps:**

1. **Download.** Alex visits the GitHub releases page, downloads `mcp-trailbase-linux-x86_64`, runs `chmod +x` and moves it to `~/.local/bin/`. ~30 seconds.

2. **Configure.** Alex creates `~/.config/mcp-trailbase/config.toml`:
   ```toml
   [instance]
   url = "http://trailbase.internal:9400"
   
   [auth]
   email = "alex@example.com"
   # Password via environment variable MCP_TRAILBASE_PASSWORD
   # or ~/.config/mcp-trailbase/credentials (chmod 600)
   
   [mode]
   default = "read-only"
   
   [security]
   confirm_timeout_seconds = 60
   ```
   Then sets the env var: `export MCP_TRAILBASE_PASSWORD="s3cret"`
   And adds the stdio server to their `~/.claude.json`:
   ```json
   {
     "mcpServers": {
       "trailbase": {
         "command": "mcp-trailbase",
         "args": ["--mode", "read-only", "--url", "http://trailbase.internal:9400"]
       }
     }
   }
   ```

3. **Connect.** Alex starts a Claude Code session. On launch, Claude discovers MCP servers and connects to `trailbase`. The server receives `initialize` and responds with its capabilities filtered to read-only.

4. **First query.** Alex types: "What tables are in my TrailBase database?" Claude calls `trailbase://schema`, gets back table names and column summaries, and presents them:
   ```
   Your database has 4 tables:
   - users (id, email, name, role, created_at)
   - posts (id, title, body, author_id, published, created_at)
   - comments (id, post_id, author_name, body, created_at)
   - audit_log (id, action, table_name, record_id, timestamp)
   ```

5. **Query data.** Alex asks: "Show me the most recent posts." Claude calls `list_records("posts", {limit: 5, sort: "created_at desc"})` and renders results.

**Climax:** Alex realizes they don't need to describe their schema to the agent anymore. The server does it automatically, with the right level of detail for read-only. First query in under 5 minutes from download to result.

**Resolution:** Alex's confidence grows. They plan to switch to builder mode for test data creation later.

**Edge case — TrailBase unreachable:** `{ error: "Network", message: "trailbase:// unreachable at http://trailbase.internal:9400: connection refused" }` — Claude suggests checking if TrailBase is running and the URL is correct.

**Edge case — wrong credentials:** `{ error: "Auth", message: "401 Invalid credentials for alex@example.com" }` — Claude prompts Alex for the correct password.

---

### Flow 2: Schema Exploration — Agent reads, Alex asks

**Protagonist:** Alex (same as above), now 30 minutes into a coding session.

**Setup:** Alex is building a new feature ("user profiles") and needs to understand the existing `users` table before writing code.

**Steps:**

1. Alex asks: "What columns does the users table have, with types and constraints?"
2. Claude calls `trailbase://table/users`:
   ```json
   {
     "name": "users",
     "columns": [
       {"name": "id", "type": "uuid", "primary_key": true},
       {"name": "email", "type": "text", "unique": true, "nullable": false},
       {"name": "name", "type": "text", "nullable": false},
       {"name": "role", "type": "text", "default": "user"},
       {"name": "created_at", "type": "timestamptz", "default": "now()"}
     ]
   }
   ```
3. Claude summarizes: "The users table has 5 columns. Email is unique and required. Role defaults to 'user'. Primary key is UUID."
4. Alex: "Show me an example user." Claude calls `get_record("users", "<first-id-from-list>")` and renders the record as a formatted table.

**Climax:** Alex discovers the `role` column is just `text`, not an enum. They make a mental note to add a constraint in a migration later.

**Resolution:** Alex has full schema understanding without leaving their editor. They can now code the profile feature confidently.

**Edge case — table not found:** Alex types "comments" wrong — `trailbase://table/comment` returns `NotFound`. Claude says: "I couldn't find a table called 'comment'. Did you mean 'comments'?" — Alex corrects themselves.

---

### Flow 3: Builder Mutation — Alex's agent proposes, Alex confirms

**Protagonist:** Alex, now comfortable with the read-only flow. They restart the server in builder mode.

**Setup:** Alex stops the read-only server and restarts with `mcp-trailbase --mode builder`. They want to create test records for the new profile feature.

**Steps:**

1. Alex: "Create a test post in the posts table about MCP."
2. Claude calls `create_record("posts", {title: "MCP is great", body: "Testing via AI", author_id: "<alex-user-id>", published: false})`.
3. The server sees this is builder mode, checks the budget (99 remaining), and returns:
   ```
   confirmation_required("create-7", "Create record in 'posts': {title: 'MCP is great', body: 'Testing via AI', ...}")
   ```
4. Claude relays: "I need to create a post with title 'MCP is great'. Confirm? (60s timeout)"
5. Alex reviews the proposed data, types: "Looks good, confirm."
6. Claude calls `confirm_action("create-7")`. Server creates the record, decrements budget to 99, returns the new record.
7. Claude: "Post created (id: post-abc-456). 99 create operations remaining this session."

**Climax:** Alex sees the guard in action — nothing happens without explicit confirmation. This builds trust.

**Resolution:** Alex creates 3 more test posts, confirming each one. The guard feels just right — present but not annoying.

**Edge case — budget exhausted:** After 100 creates, Alex asks for one more. Server returns `BudgetExceeded`. Claude: "Your session budget for creates is exhausted (100/100). Reconnect to reset." Alex restarts the server and continues.

**Edge case — budget safety:** Budget counters use atomic operations. The counter is decremented only AFTER the TrailBase write succeeds. If the write fails (network, constraint, conflict), the budget is NOT consumed.

**Edge case — confirmation timeout:** Alex gets distracted by a Slack message. The 60s timer expires. Claude reports "Action 'create-7' timed out." The budget is not consumed. Alex simply asks again.

**Edge case — rejection:** Alex reviews the proposed data and spots a typo. "Reject that." Claude calls `reject_action("create-7")`. Budget is preserved. Alex corrects the data and retries.

---

### Flow 4: Migration Proposal — Alex generates SQL plan, reviews

**Protagonist:** Alex, now in builder mode, needs to add a `bio` column to `users`.

**Steps:**

1. Alex: "I want to add a bio text column to the users table. Can you generate the migration?"
2. Claude's agent uses `propose-change` prompt to structure the proposal, then calls `propose_migration("Add bio column to users", "ALTER TABLE users ADD COLUMN bio TEXT DEFAULT ''")`.
3. Server parses the SQL, classifies it as `risky` (contains `ALTER`), checks pending budget (0/5), and returns:
   ```
   confirmation_required("mig-1", "Migration: ALTER TABLE users ADD COLUMN bio TEXT DEFAULT '' [risk: risky]")
   ```
4. Claude presents the plan: "Risk level: **risky**. This ALTER adds a bio column (text, default empty string) to users. This is non-destructive and reversible. Confirm?"
5. Alex reviews: the SQL is exactly what they wanted. "Confirm."
6. Server stores the migration plan and returns:
   ```
   {"plan_id": "mig-1", "diff": "+COLUMN bio TEXT DEFAULT ''", "risk": "risky", "impact_summary": "Adds nullable text column with default. No existing data affected."}
   ```
7. Claude: "Migration 'mig-1' proposed. It's ready for admin review and application. Currently in builder mode, I can only propose — an admin needs to apply this."

**Climax:** Alex realizes the significance — the server separates proposal from execution. No SQL gets applied without explicit admin action.

**Resolution:** Alex switches to admin mode (or asks an admin colleague) to apply the migration in a future session.

**Edge case — syntax error in SQL:** Alex types `ALTER TABLE users ADD COLUMN bio TEXT DEFAUL ''` (typo). Server returns `Validation` with the failing position. Claude: "There's a syntax error near 'DEFAUL'. Did you mean 'DEFAULT'?"

**Edge case — max pending proposals:** Alex already has 5 pending proposals. They try to create a 6th. Server returns `BudgetExceeded`. Claude: "You have 5 pending migration proposals. Please resolve or reject one before creating a new one."

**Edge case — DROP statement (critical):** Alex tries `DROP TABLE old_posts`. Server classifies as `critical`. Confirmation message is emphatic: `"RISK: CRITICAL — This migration contains DROP TABLE. This is irreversible without a backup."` Alex still confirms. Plan is proposed but the critical flag is prominent for the admin who will review.

---

### Flow 5: Admin Diagnostics — Full visibility, audit review

**Protagonist:** Priya, the team lead and TrailBase admin. She checks on the server after Alex proposed migrations.

**Setup:** Alex asked Priya to apply migration `mig-1`. Priya wants to review everything first.

**Steps:**

1. Priya connects with `mcp-trailbase --mode admin`.
2. She asks: "Show me the full instance status." Agent calls `trailbase://instance` — returns version, health, uptime, capabilities, config (mode: admin), and recent log excerpts.
3. "Show me pending migrations." Agent calls `trailbase://schema` with admin depth — sees migration proposals including risk levels.
4. "Show me what Alex proposed." Agent reads `mig-1` plan data: diff, risk classification, timestamp, proposer.
5. Priya reviews the ALTER. It's safe. She notes the audit trail includes who proposed what.
6. "Show me the audit log for today." Server returns recent audit entries filtered by the admin scope.

**Climax:** Priya notices in the audit log that Alex attempted a DROP TABLE earlier but the guard caught it and rejected the confirmation. She appreciates the safety net.

**Resolution:** Priya decides to apply `mig-1` in the TrailBase dashboard (not via MCP in v1). She logs the approval. The MCP server's audit trail complements the dashboard logs.

**Edge case — no proposals to review:** Empty state. "No pending migration proposals. All caught up."

**Edge case — config exposed:** Admin sees the full server config including endpoint classifications and redaction rules. They verify everything is correct.

---

### Flow 6: Budget Exhaustion — Guard triggers, developer reconnects

**Protagonist:** Alex, in builder mode, aggressively testing the server.

**Setup:** Alex has been creating test records for an hour. They hit the 100-create budget.

**Steps:**

1. Alex: "Create one more test post." Claude sends `create_record(...)`.
2. Server returns: `{ error: "BudgetExceeded", message: "create_record: session budget exhausted (100/100). Reconnect to reset." }`
3. Claude: "The create budget is exhausted for this session (100/100 creates used). To continue creating, you need to restart the MCP server."
4. Alex stops the current server and starts a new one: `mcp-trailbase --mode builder --url http://trailbase.internal:9400`.
5. On reconnect, Claude re-authenticates (token in memory was lost). Fresh session, budget reset to 0/100.

**Climax:** Alex realizes budgets are per-session, not per-process — restarting resets them. This feels right: reconnect = conscious re-authorization.

**Resolution:** Alex continues working with a fresh budget. They make a mental note to ask about configurable budgets.

**Edge case — budget for different tools:** Each tool tracks independently. Alex exhausted creates (100/100) but can still call endpoints (42/50 remaining) and propose migrations (2/5 pending).

---

### Flow 7: Confirmation Timeout — 60s expires, action auto-denied

**Protagonist:** Alex, in builder mode, mid-session.

**Setup:** Alex triggers a create_record but gets pulled away by an urgent call.

**Steps:**

1. Alex: "Create a post titled 'Urgent update' with body 'Please review ASAP'."
2. Claude sends `create_record(...)`. Server returns `confirmation_required("create-9", ...)`.
3. Claude: "I need to create a post 'Urgent update'. Confirm? (60s timeout)"
4. Alex's phone rings. They step away for 3 minutes.
5. Back at the terminal. The 60s expired.
6. Claude: "The confirmation for action 'create-9' has timed out. No record was created."
7. Alex: "OK, do it now." Claude sends a fresh `create_record` — new confirmation prompt with a new ID.

**Climax:** The guard worked exactly as designed. No mutation happened without explicit confirmation.

**Resolution:** Alex confirms the new prompt. Record created.

**Edge case — timed out then confirm:** If Alex types "confirm" after timeout, `confirm_action` returns `ConfirmationRejected` with reason "timed out". Alex needs to re-trigger the original action.

---

### Flow 8: Configuration Upgrade — Developer changes mode, restarts

**Protagonist:** Alex, moving from read-only discovery to builder mutation.

**Setup:** Alex has been exploring the schema all morning. Now they need to create test data.

**Steps:**

1. Alex is running `mcp-trailbase --mode read-only`. They want to switch to builder mode.
2. There is no MCP tool to change mode — it's a config-level decision.
3. Alex stops the current process (Ctrl+C).
4. In their MCP client config (e.g., `~/.claude.json`), Alex changes `--mode read-only` to `--mode builder`.
   [ASSUMPTION: Mode is a startup argument; there is no runtime mode switch.]
5. Alternatively, Alex runs a new terminal: `mcp-trailbase --mode builder --url http://trailbase.internal:9400` and updates the MCP client config to point to the new process.
6. On reconnect, Claude discovers MCP tools again — now `create_record`, `update_record`, `propose_migration`, `call_endpoint` are available.
7. Claude calls `trailbase://capabilities` and sees the expanded set.
8. Alex: "Now I can create test data." They proceed with Flow 3.

**Climax:** The mode change is explicit and intentional. No accidental privilege escalation.

**Resolution:** Alex works in builder mode for the day, planning to return to read-only for routine exploration tomorrow.

**Edge case — invalid mode name:** Alex types `--mode superadmin`. Server returns a config error at startup. `"Config error: invalid mode 'superadmin'. Valid: read-only, builder, admin"`
**Edge case — missing URL:** `"Config error: missing [instance] url"`
**Edge case — invalid TOML:** `"Config error: failed to parse {path}: {parse_error}"`
**Edge case — trailing space in mode:** `"Config error: invalid mode 'builder ' (whitespace trimmed). Valid: read-only, builder, admin"`
**Edge case — binary arch mismatch:** `"Config error: binary architecture mismatch — expected {arch} but running on {system_arch}. Download the correct binary from {release_url}"`

**Edge case — downgrading from admin to read-only:** Alex switches back after applying everything. The agent loses `create_record` and friends. Old pending confirmations (if any) are lost with the process.

---

## Inspiration & Anti-patterns

### What to emulate

| Source | Why | What to steal |
|--------|-----|---------------|
| **Supabase MCP** | Market leader in BaaS MCP. Clean tool naming, good resource structure. | Resource URI patterns (`trailbase://...`), tool naming conventions (noun_verb). |
| **Postgres MCP server** | Excellent schema introspection. Returns detailed column info that agents use well. | Column detail format: name, type, constraints in a single flat structure. Risk classification of SQL operations. |
| **Pulumi's confirmation model** | `preview` then `up` — the industry standard for "show me what changes before committing." | Dry-run as a separate mode, diff output format. |
| **Terraform plan output** | `+`, `-`, `~` prefixes for adds, deletes, modifications in diffs. | Diff notation: `+COLUMN bio TEXT`, `~COLUMN role SET DEFAULT 'user'`. |
| **Git CLI error messages** | "fatal: not a git repository" — terse, precise, actionable. | Error message pattern: `{severity}: {action} — {reason} [{suggestion}]`. |

### Anti-patterns to avoid

| Anti-pattern | Why it fails | What to do instead |
|--------------|--------------|--------------------|
| **Overly verbose success messages** | Wastes terminal space, dilutes signal. | "Record created (id: post-1)". No celebration, no emoji. |
| **Silent failures** | Agent might assume success when it failed. | Always return typed errors. Never return `null` or `ok: true` on failure. |
| **Mode as a tool argument** | Developer could accidentally escalate privileges mid-session. | Mode is a config-only, restart-to-change property. |
| **No confirmation for mutations** | Agent could silently create/destroy data. | Confirmation required for every mutation. Always. |
| **Auto-retry on forbidden** | Agent keeps hammering a blocked operation. | Return `Forbidden` once. Don't retry unless developer changes mode. |
| **Vague budget messages** | "Operation limit reached" — developer doesn't know which limit. | `create_record: session budget exhausted (100/100)` — tool name, current, max. |
| **Persistent tokens on disk** (v1) | Security risk if the developer's machine is compromised. | Keep tokens in memory only. Login on each session start. |
| **Color-only error indicators** | Not accessible. Terminal might not support color. | Error type string + clear message. Color is a garnish, not the signal. |
| **Confirm action without showing the diff** | Developer confirms blind. | Always show the full payload or diff before asking for confirmation. |
| **No `_mode` in responses** | Developer may forget which mode they're in. | Include `"_mode": "<current-mode>"` in every tool and resource response. |
| **Unlimited endpoint calls** | An agent could hammer an expensive endpoint. | Budget per session (default 50). Configurable per-endpoint rate limits in v1.1. |
| **Silently dropping fields on mode downgrade** | Developer thinks they see full data but are getting redacted view. | Resource response should indicate the mode: `"_mode": "read-only"` in the returned metadata. |

---

## Display Patterns

The following `{design.*}` tokens reference DESIGN.md for the visual/rendering contract.
The server emits plain JSON/text with no ANSI codes. These tokens are for the **MCP client's rendering layer**.

- `{design.colors.error}` — Error message foreground
- `{design.colors.success}` — Success foreground
- `{design.colors.warning}` — Warning/risk highlight
- `{design.colors.info}` — Informational text
- `{design.colors.muted}` — Low-importance metadata
- `{design.colors.confirmPrompt}` — Confirmation prompt highlight
- `{design.typography.mono}` — Monospace font stack for JSON/resource output
- `{design.typography.body}` — Body font stack for narrative text (agent's framing)
- `{design.spacing.logIndent}` — Indentation for nested log/diff display
- `{design.spacing.sectionGap}` — Blank line between distinct output sections
- `{design.components.errorBlock}` — Error display: type header + message body + suggestion
- `{design.components.confirmationBanner}` — Confirmation: `[id] description [timeout] risk`
- `{design.components.resourceCard}` — Resource: URI header + key/value body + `_mode` footer
- `{design.components.toolResult}` — Tool output: tool name prefix + result body + `_mode`
