# mcp-trailbase

**MCP server for TrailBase** — a native Rust bridge between MCP-compatible clients (AI assistants, agents, tools) and TrailBase instances.

Connect any MCP client to a local or self-hosted TrailBase instance with structured discovery, filtered visibility, and controllable access levels.

## Why

TrailBase is a lightweight, self-hosted backend (SQLite + Record APIs + auth + realtime + custom endpoints). `mcp-trailbase` adds a standardised MCP layer so that AI agents can:

- Discover an instance schema and capabilities
- Read and query records
- Authenticate and maintain sessions
- Propose schema migrations
- Call custom endpoints
- Understand what they're allowed to do, and what they're not

All through a clean, auditable, deny-by-default security model.

## Quick Start

```bash
# Connect to a local instance in read-only mode
mcp-trailbase --url http://localhost:4000 --mode read-only --transport stdio

# Connect as builder (read + write records, propose migrations)
mcp-trailbase --url http://localhost:4000 --mode builder --transport stdio

# Connect as admin (full access with guards)
mcp-trailbase --url https://my-instance.example.com --mode admin --transport stdio
```

## Access Modes

| Mode | Read | Write Records | Propose Migrations | Call Endpoints | Manage Config |
|---|---|---|---|---|---|
| read-only | ✅ | — | — | — | — |
| builder | ✅ | ✅ (guarded) | ✅ | ✅ (guarded) | — |
| admin | ✅ | ✅ | ✅ | ✅ | ✅ |

## Scope v1

### Resources
| URI | Description |
|---|---|
| `trailbase://instance` | Instance metadata (version, capabilities, health) |
| `trailbase://schema` | Global table catalog |
| `trailbase://table/{name}` | Column/type details per table |
| `trailbase://capabilities` | Allowed operations per access mode |

### Tools
| Tool | Modes | Description |
|---|---|---|
| `login` | all | Authenticate (email/password, OAuth) |
| `refresh_session` | all | Refresh auth token |
| `logout` | all | End session |
| `get_record` | all | Read record by ID |
| `list_records` | all | Query with filters |
| `create_record` | builder+ | Create record (guarded) |
| `update_record` | builder+ | Update record (guarded) |
| `propose_migration` | builder | Generate SQL migration plan |
| `call_endpoint` | builder+ | Call custom endpoint (guarded) |

### Prompts
| Prompt | Description |
|---|---|
| `explore-instance` | Guided instance discovery |
| `propose-change` | Structured change proposal workflow |

## Architecture

```
mcp-trailbase/
├── Cargo.toml
├── crates/
│   ├── mcp-trailbase-core/        # Domain types, permissions, backend, MCP registry
│   │   ├── src/
│   │   │   ├── domain/            # Mode, RiskLevel, Capabilities, Table, Record
│   │   │   ├── permissions/       # AccessPolicy trait, guards, audit sink
│   │   │   ├── backend/           # HTTP client, error translation, token attachment
│   │   │   ├── auth/              # Login, session, refresh, logout
│   │   │   ├── schema/            # Table discovery and introspection
│   │   │   ├── records/           # CRUD operations
│   │   │   ├── migrations/        # Propose, dry-run, apply
│   │   │   ├── endpoints/         # Custom endpoint catalogue and calls
│   │   │   ├── realtime/          # Subscriptions (experimental)
│   │   │   ├── instance/          # Instance metadata
│   │   │   └── mcp/               # Tools, resources, prompts registry
│   │   └── Cargo.toml
│   └── mcp-trailbase-cli/         # CLI args, config loading, stdio transport
│       └── src/
│           ├── main.rs
│           ├── cli/
│           └── transport/
```

### Key design decisions

- **Introspection is filtered by mode** — visibility is an authorization decision. Read-only sees enough to reason, not enough to hallucinate actions.
- **Deny-by-default** — every tool/resource/prompt access passes through `AccessPolicy`. No scattered `match` statements on access mode.
- **Single HTTP adapter** — `backend/` centralises all TrailBase communication. No `reqwest` imports outside this module.
- **Stdio first, HTTP streamable later** — stdio is the standard MCP transport and the simplest integration path.
- **Memory sessions** — tokens live in memory only in v1. Optional persistence later.

## Security

The security model is built on **progressive introspection** and **separation of concerns**:

- Read-only: redacted resources, minimal capability hints, no execution paths visible
- Builder: volume budgets, mandatory diffs, strict propose/approve separation
- Admin: explicit confirmations, dry-run requirements, audit logging, external policy hooks

A full threat model (~40 failure modes across 3 access modes) is documented in the [session archive](_bmad-output/brainstorming/brainstorming-session-2026-06-21-2013.md).

## Roadmap

| Version | Focus |
|---|---|
| v1 | Scaffold, domain types, permissions, backend client, schema/records/migrations tools, stdio transport |
| v1.1 | delete_record, apply_migration revert, subscribe (opt-in), token persistence |
| v2 | HTTP streamable transport, user management, config management, full admin tools |

## License

MIT
