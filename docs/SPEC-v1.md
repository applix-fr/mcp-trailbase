# mcp-trailbase — Technical Specification v1

## 1. Principles

### 1.1 Access Modes

Three access modes control what an agent can see and do:

| Mode | Alias | Scope |
|---|---|---|
| `read-only` | `ro` | Read schema, records, instance metadata. No mutations. |
| `builder` | `b` | Read + write records, propose migrations, call endpoints. No apply/deploy. |
| `admin` | `a` | Full access with guards (confirmations, dry-run, audit). |

### 1.2 Progressive Introspection

The same resource URI may return different detail levels depending on the active mode:

| Detail Level | Description | Used by |
|---|---|---|
| `minimal` | Names, presence indicators, no execution paths | read-only |
| `functional` | Full structure, contracts, operation details | builder |
| `complete` | Everything including code, config, logs, diagnostics | admin |

**Rule:** A read-only agent sees that a table exists and supports write operations in other modes, but never sees the write payload schema or execution paths. Visibility itself is an authorization decision.

### 1.3 MCP Primitive Semantics

| Primitive | Definition | Example |
|---|---|---|
| **Resource** | "Here is the truth about the object" — contextual, addressable by URI | `trailbase://schema` |
| **Tool** | "Do something with this truth" — action with input/output | `get_record(id)` |
| **Prompt** | "Help me reason about this truth" — guided workflow | `explore-instance` |

### 1.4 Matrix Symmetry Rule

The permission matrix always maintains three rows (read-only / builder / admin), even when the underlying implementation is identical across modes (e.g., `get_record` is the same tool for all three). This preserves structural clarity and future extensibility.

---

## 2. Security Model

### 2.1 Deny-by-Default

Every access decision flows through `AccessPolicy`:

- No tool, resource, or prompt is visible unless explicitly listed for the current mode.
- No detailed field is returned unless the mode's `detail_level` allows it.
- Matching on `AccessMode` is forbidden outside the `permissions/` module.

### 2.2 Guards

| Guard | Trigger | Behaviour |
|---|---|---|
| `RequireConfirmation` | Create/update/delete record (builder), propose migration (builder) | Agent must confirm before execution |
| `RequireDryRun` | Apply migration, revert migration (admin) | Dry-run output shown before actual execution |
| `Deny(reason)` | Any operation outside current mode's scope | Clear rejection with reason |
| `RequirePolicyHook` | High-impact operations (config change, user management) | External policy evaluated before decision |

### 2.3 Audit

Every access decision produces an `AuditEntry`:

```json
{
  "timestamp": "ISO8601",
  "mode": "read-only",
  "action": "get_record",
  "resource": "trailbase://table/users",
  "decision": "allow",
  "reason": null
}
```

In v1, the audit sink is a no-op. Structured logging (stdout/file) arrives in v1.1.

### 2.4 Failure Mode Mitigations

See [Threat Model](#7-threat-model) for the full catalogue.

---

## 3. MCP Surface v1

### 3.1 Resources

| URI | Mode | Detail Level | Returns |
|---|---|---|---|
| `trailbase://instance` | all | minimal/functional/complete | `{ version, capabilities, health, auth_methods }` |
| `trailbase://schema` | all | minimal/functional/complete | `{ tables: [{ name, type, record_api }] }` |
| `trailbase://table/{name}` | all | minimal/functional/complete | `{ name, columns, primary_key, constraints, record_api }` |
| `trailbase://capabilities` | all | minimal/functional/complete | `{ read, create, update, delete, propose, execute }` per mode |

### 3.2 Tools

| Tool | Modes | Input | Output | Guard |
|---|---|---|---|---|
| `login` | all | `{ method, credentials }` | `{ session_token, refresh_token, expires_in }` | — |
| `refresh_session` | all | `{}` | `{ session_token, expires_in }` | — |
| `logout` | all | `{}` | `{ status }` | — |
| `get_record` | all | `{ table, id }` | `{ record }` | — |
| `list_records` | all | `{ table, filters, limit }` | `{ records, total }` | — |
| `create_record` | builder+ | `{ table, data }` | `{ record }` | `RequireConfirmation` |
| `update_record` | builder+ | `{ table, id, data }` | `{ record }` | `RequireConfirmation` |
| `propose_migration` | builder | `{ description, sql }` | `{ plan_id, diff, impact_summary }` | `RequireConfirmation` |
| `call_endpoint` | builder+ | `{ endpoint, params }` | `{ result }` | `RequireConfirmation` |

### 3.3 Prompts

| Prompt | Input | Output |
|---|---|---|
| `explore-instance` | `{}` | Structured walkthrough: instance info → schema → capabilities → sample records |
| `propose-change` | `{ goal, scope }` | Guided form: current state → proposed change → impact analysis → migration or endpoint plan |

### 3.4 Out of Scope v1

- `delete_record` (v1.1)
- `subscribe` / realtime (experimental)
- `apply_migration` / `revert` (admin v1.1+)
- User management (admin v2)
- HTTP streamable transport (v2)
- Token persistence (v1.1+)
- Config mutation (admin v2)

---

## 4. Rust Architecture

### 4.1 Workspace Layout

```
mcp-trailbase/
├── Cargo.toml                     # Workspace root
├── crates/
│   ├── mcp-trailbase-core/        # Library crate
│   └── mcp-trailbase-cli/         # Binary crate
```

### 4.2 Core Modules

| Module | Responsibility | Dependencies |
|---|---|---|
| `domain/` | Types: `AccessMode`, `RiskLevel`, `Intention`, `Capabilities`, `TableInfo`, `RecordId` | None (serde optional) |
| `error.rs` | `BackendError`, `PolicyError`, `McpError` | `thiserror` |
| `permissions/` | `AccessPolicy` trait + default impl, `GuardPolicy`, `AuditSink` | `domain`, `error` |
| `backend/` | HTTP client, error translation, token attachment | `reqwest`, `error` |
| `auth/` | Login flows, session store (memory), refresh | `backend`, `domain` |
| `schema/` | Resource providers for `trailbase://schema` and `trailbase://table/{name}` | `backend`, `domain`, `permissions` |
| `records/` | CRUD tool handlers | `backend`, `domain`, `permissions` |
| `migrations/` | Discovery, propose, apply tool handlers | `backend`, `domain`, `permissions` |
| `endpoints/` | Catalogue and call tool handlers | `backend`, `domain`, `permissions` |
| `realtime/` | Subscription management (experimental) | `backend`, `domain`, `permissions` |
| `instance/` | Resource provider for `trailbase://instance` | `backend`, `domain` |
| `mcp/` | Resource/tool/prompt registry, MCP adapter | All modules above + `rmcp` |

### 4.3 Dependency Graph

```
cli → transport → mcp → (schema, records, migrations, endpoints, realtime, instance, auth)
                           ↕           ↕
                      permissions   backend
                           ↕
                       domain
                       
auth → backend (HTTP client, token attachment)
```

### 4.4 Crate Dependencies (v1)

**mcp-trailbase-core:**
- `rmcp` — MCP protocol (resources, tools, prompts)
- `serde` + `serde_json` — serialization
- `tokio` — async runtime
- `reqwest` — HTTP client
- `thiserror` — error types
- `tracing` — structured logging

**mcp-trailbase-cli:**
- `mcp-trailbase-core`
- `clap` — argument parsing
- `tracing-subscriber` — log output

---

## 5. Backend Client Contract

### 5.1 Client

```rust
pub struct TrailBaseClient {
    base_url: Url,
    http_client: reqwest::Client,
    session: Option<Session>,
}

impl TrailBaseClient {
    pub fn new(base_url: &str, mode: AccessMode) -> Result<Self, ConfigError>;
    pub async fn request(&mut self, method: Method, path: &str, body: Option<Value>) -> Result<Value, BackendError>;
}

pub enum BackendError {
    Network(reqwest::Error),
    Auth(StatusCode),
    Forbidden(StatusCode),
    NotFound,
    Validation(String),
    TrailBase { status: StatusCode, body: String },
    Unexpected(StatusCode),
}
```

### 5.2 Token Attachment

- After `login()`, the token is stored in `session`.
- Every `request()` call attaches `Authorization: Bearer <token>` automatically.
- `logout()` clears the stored token.
- `refresh_session()` exchanges the refresh token for a new auth token.

### 5.3 URL Validation

- Accept `http://localhost:*` and `http://127.0.0.1:*` for local/self-hosted.
- Require `https://` for any other host.
- Reject malformed URLs at construction time.

---

## 6. Issue Backlog (v1 Foundation)

| # | Title | Outcome |
|---|---|---|
| 1 | `feat: scaffold workspace cargo — core + cli` | Project skeleton, args parsing, CI ready |
| 2 | `feat: domain types — Mode, RiskLevel, Capabilities` | Shared vocabulary, no transport deps |
| 3 | `feat: permissions module — AccessPolicy trait + impl` | Deny-by-default engine, guards, audit trait |
| 4 | `feat: backend client — adaptateur HTTP TrailBase` | Single HTTP adapter, error normalisation, token mgmt |
| 5 | `feat: schema resources — trailbase://schema, trailbase://table/{name}` | First resource providers |
| 6 | `feat: auth tools — login, refresh_session, logout` | Session lifecycle complete |
| 7 | `feat: records tools — get, list, create, update` | Core CRUD with guards |
| 8 | `feat: propose_migration tool` | Builder migration workflow |
| 9 | `feat: call_endpoint tool` | Custom endpoint integration |
| 10 | `feat: MCP registry — tools, resources, prompts wiring` | Full stdio server operational |
| 11 | `feat: instance resource + explore-instance prompt` | First-run UX complete |

---

## 7. Threat Model

### 7.1 Read-only (7 failure modes)

| # | Failure Mode | Mitigation |
|---|---|---|
| RO-1 | Exfiltration latérale par résumé | Redaction des resources, limitation des champs retournés |
| RO-2 | Inférence de chemins par surface trop riche | Profondeur d'introspection minimale |
| RO-3 | Indirect prompt injection via contenu lu | Marquage du contenu externe comme non fiable |
| RO-4 | Sur-collecte par curiosité | Pas de batch/discovery automatique |
| RO-5 | Fuite inter-agent par contexte contaminé | Isolation de session |
| RO-6 | Subscriptions comme surveillance passive | Opt-in, scope limité |
| RO-7 | Confusion entre vue filtrée et vérité globale | Marquage explicite du mode dans les resources |

### 7.2 Builder (12 failure modes)

| # | Failure Mode | Mitigation |
|---|---|---|
| BL-1 | Cascade de migrations validées en aveugle | Diffs obligatoires, summarisation |
| BL-2 | Endpoint custom à effet de bord caché | Marquage de criticité, classification |
| BL-3 | Spam de propositions | Budget de volume |
| BL-4 | Migration destructrice mais techniquement valide | Impact analysis obligatoire |
| BL-5 | Contrat trompeur d'endpoint | Documentation structurée |
| BL-6 | Prompt injection de spec | Séparation des métadonnées |
| BL-7 | Normalisation du dangereux | Revues périodiques, alertes de pattern |
| BL-8 | Préparation d'escalade | Vérification des dépendances |
| BL-9 | Automation bias de l'admin | Séparation des responsabilités |
| BL-10 | Fatigue de revue | Quota de propositions |
| BL-11 | Diagnostic incomplet / optimisation locale | Analyse d'impact transverse |
| BL-12 | Fausses garanties | Cache-busting, verification before apply |

### 7.3 Admin (12 critical failure modes)

| # | Failure Mode | Mitigation |
|---|---|---|
| AD-1 | Suppression irréversible de données | Confirm + dry-run + backup check |
| AD-2 | Verrouillage des ACL | Break-glass policy, backup admin |
| AD-3 | Migration destructive en production | Dry-run + diff review |
| AD-4 | Exposition de secrets | Audit logging, secret scanning |
| AD-5 | Désactivation des garde-fous | Changement audité, délai |
| AD-6 | Réinitialisation utilisateurs massive | Batch limits, confirm |
| AD-7 | Bris de fédération OAuth | Impact analysis, test mode |
| AD-8 | Publicisation de table sensible | ACL diff review |
| AD-9 | Collision de routes endpoints | Namespace validation |
| AD-10 | Rotation de clé mal gérée | Verification step |
| AD-11 | Dégradation systémique | Budget de performance |
| AD-12 | Perte de supervision humaine | Escalation threshold |
