# Décisions d'Architecture et de Design

> Annexe technique au PRD. Contient les décisions d'implémentation, la structure de modules, et les dépendances précises — le PRD produit n'en a pas besoin.

## Structure des Modules Rust

```
mcp-trailbase/
├── Cargo.toml
├── crates/
│   ├── mcp-trailbase-core/
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── domain/            # Mode, RiskLevel, Capabilities, TableInfo, RecordId
│   │       ├── error.rs           # BackendError, PolicyError, McpError
│   │       ├── permissions/       # AccessPolicy trait + impl par mode
│   │       ├── backend/           # Client HTTP TrailBase, retries, token attachment
│   │       ├── auth/              # Login, session mémoire, refresh, logout
│   │       ├── schema/            # Catalogue global + table detail
│   │       ├── records/           # CRUD records
│   │       ├── migrations/        # Découvrir, proposer
│   │       ├── endpoints/         # Catalogue, contrat, appel
│   │       ├── realtime/          # Subscriptions (opt-in v1.1)
│   │       ├── instance/          # Métadonnées instance
│   │       └── mcp/               # MCP : registry, tools, resources, prompts
│   └── mcp-trailbase-cli/
│       └── src/
│           ├── main.rs
│           ├── cli/               # Args, config, mode
│           └── transport/         # stdio (HTTP streamable en v2)
```

## Dépendances

| Crate | Usage |
|-------|-------|
| `rmcp` | Protocole MCP |
| `reqwest` | Client HTTP |
| `clap` | CLI |
| `serde` / `serde_json` | Sérialisation |
| `tokio` | Runtime async |
| `thiserror` | Erreurs typées |
| `wiremock` | Tests HTTP (dev) |

## Règle Architecturale

Les modules métier ne connaissent pas les modes directement — ils interrogent `AccessPolicy`. Aucun `match` sur `AccessMode` en dehors du module `permissions/`.
