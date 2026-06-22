---
title: "Product Brief — mcp-trailbase"
status: draft
created: 2026-06-21
updated: 2026-06-21
reviewed: editorial-review-structure, editorial-review-prose
---

# Product Brief : mcp-trailbase

## Executive Summary

**mcp-trailbase est le serveur MCP self-hosted-first qui expose TrailBase aux agents IA avec introspection progressive et sécurité par mode.**

Concrètement, c'est un serveur MCP (Model Context Protocol) en Rust qui permet à des agents IA d'interagir avec une instance TrailBase de manière utile et sécurisée. Il introduit une **introspection progressive** : l'agent ne voit que ce que son mode d'accès (read-only / builder / admin) l'autorise à voir, et ne peut exécuter que les actions que ce mode permet.

Ce brief documente le scope v1, le modèle de sécurité, l'architecture, et les décisions fondatrices pour lancer l'implémentation.

## The Problem

Les développeurs qui auto-hébergent TrailBase (ou tout BaaS) utilisent de plus en plus d'agents IA pour explorer des bases, générer des requêtes, proposer des migrations ou exécuter des endpoints. Aujourd'hui, ils n'ont aucun moyen standardisé, sûr et « agent-compatible » de le faire :

- **Dashboard manuel** : ils doivent basculer entre l'agent et l'admin UI, ce qui casse le flux.
- **Proxy HTTP brut** : ils exposent l'API REST directement à l'agent — aucun contrôle granulaire, risque de mutation accidentelle ou malveillante.
- **Pas de modèle de permissions agent-side** : un agent qui peut lire le schéma peut aussi écrire — tout ou rien.

Les solutions MCP existantes pour BaaS (Supabase, PocketBase, etc.) couvrent le cas cloud mais aucune n'est conçue **self-hosted-first avec un modèle de sécurité agent-side** :

- Supabase MCP est HTTP-based (cloud), nécessite OAuth Supabase et ne fonctionne pas en local.
- PocketBase MCP est communautaire, basique (CRUD + backup), sans modèle de permissions.
- À date, les serveurs MCP BaaS connus sont en Python ou TypeScript — Rust est un choix de différenciation technique (binaire unique, latence maîtrisée).

## The Solution

mcp-trailbase est un binaire Rust unique qui se connecte à une instance TrailBase via son API REST et expose ses capacités sous forme de **tools**, **resources** et **prompts** MCP.

### Cœur du modèle : introspection progressive

Plutôt qu'un proxy CRUD uniforme, le serveur adapte ce qu'il expose selon le mode d'accès de l'agent (le « execution substrate » — le runtime qui consomme les tools/resources/prompts) :

| Mode | Peut lire | Peut écrire |
|---|---|---|
| **Read-only** | Schéma (noms, types), métadonnées instance, capacités — pas de données utilisateur | Rien |
| **Builder** | Schéma complet, données, contrats endpoints, détails migrations | CRUD records (guard), proposer migrations, appeler endpoints |
| **Admin** | Tout (config, logs, endpoints custom) | Tout (avec confirmations, dry-run, audit) |

### Transport et distribution

- **stdio first** — compatible avec Claude Desktop, Cursor, tout client MCP local.
- **HTTP streamable** prévu en v2 pour les usages distants.
- **Distribution** : binaire unique (Rust, statically linked) + image Docker (alignée sur la distribution TrailBase).

## What Makes This Different

| Dimension | mcp-trailbase | Supabase MCP | PocketBase MCP | Appwrite MCP |
|---|---|---|---|---|
| **Self-hosted** | Oui, natif | Non (cloud) | Oui | Non (cloud) |
| **Modèle sécurité** | Deny-by-default, 3 modes, guards | Read-only mode + warning | Aucun | confirm_write flag |
| **Langage** | Rust (binaire unique) | TypeScript (HTTP) | TypeScript | Python |
| **Introspection** | Progressive (visibilité = permission) | Uniforme | Uniforme | Dynamique (2 tools) |
| **Migrations** | Proposer (builder) + appliquer (admin) | apply_migration | Non | Non |
| **Realtime** | Subscription via resource (opt-in) | Non | Non | Non |

**Notre avantage** : être — à notre connaissance — le premier serveur MCP BaaS conçu dès le départ pour le self-hosted, la sécurité agent-side, et l'architecture compilée.

## Why Now

Plusieurs tendances convergent :

- **Explosion des agents IA** : Claude, Cursor, Copilot, Windsurf — les développeurs utilisent quotidiennement des agents qui ont besoin d'accéder à leurs données et à leur infrastructure.
- **Maturité du protocole MCP** : le standard se stabilise, les clients natifs se multiplient, la catégorie « MCP pour BaaS » existe déjà (Supabase MCP ~2700★).
- **Boom du self-hosted** : la méfiance envers le cloud propriétaire pousse les équipes vers des solutions auto-hébergées (PocketBase, TrailBase, Coolify) — mais aucun MCP n'est conçu pour ce paradigme.
- **Absence d'un standard sûr** : les serveurs MCP BaaS existants sont soit cloud-only, soit des proxies CRUD sans modèle de permissions. Le marché attend un serveur self-hosted-first avec sécurité par conception.

## Who This Serves

### Primary technical operator — le développeur

Celui qui installe et configure le serveur MCP. Il utilise TrailBase pour son backend et veut connecter Cursor, Claude ou un agent maison à son instance. Il a besoin que ça marche en local, que ce soit sûr par défaut, et que ce soit simple à installer (un binaire, une config, un mode).

### Secondary stakeholder — l'équipe TrailBase

L'équipe qui maintient l'instance TrailBase. Elle a besoin d'un audit logging des actions MCP, de la certitude que le MCP ne peut pas faire de dégâts hors de son mode, et d'une architecture extensible pour ajouter de nouvelles capacités.

## Scope v1

### Resources (tous modes, profondeur variable)

| Resource | Description |
|---|---|
| `trailbase://instance` | Version, capacités, statut instance |
| `trailbase://schema` | Catalogue global des tables |
| `trailbase://table/{name}` | Détail colonnes/types par table |
| `trailbase://capabilities` | Vue des opérations autorisées par mode |

### Tools

| Tool | Modes | Description |
|---|---|---|
| `login` | Tous | Authentification (email/password, OAuth) |
| `refresh_session` | Tous | Renouvellement du token |
| `logout` | Tous | Fin de session |
| `get_record` | Tous | Lecture par ID |
| `list_records` | Tous | Query avec filtres |
| `create_record` | Builder+ | Création (guard volume) |
| `update_record` | Builder+ | Mise à jour (guard) |
| `propose_migration` | Builder | Génération de plan SQL |
| `call_endpoint` | Builder+ | Exécution d'endpoint custom |

### Prompts

| Prompt | Description |
|---|---|
| `explore-instance` | Guide la découverte initiale de l'instance |
| `propose-change` | Structure une proposition avant migration/endpoint |

### Non-objectifs

- **Pas de SQL brut** : le serveur expose des tools typés, pas un terminal SQL. L'agent ne peut pas exécuter de requêtes arbitraires.
- **Pas d'admin UI** : le MCP ne remplace pas le dashboard TrailBase pour la gestion d'instance.
- **Pas d'automatisation destructive** : aucune action irréversible (suppression, apply migration) sans confirmation humaine explicite en v1.
- **Pas de remplacement du backend** : mcp-trailbase est une couche d'accès agent — il ne modifie pas l'instance TrailBase elle-même.

### Hors scope v1

- `delete_record` → v1.1
- `subscribe` (realtime) → opt-in experimental v1.1
- `apply_migration` / `revert` → admin v1.1+
- Gestion utilisateurs → admin v2
- HTTP streamable transport → v2
- Persistance des tokens disque → v1.1+

## Use Cases

1. **Explorer une instance locale inconnue** — L'agent découvre le schéma, les tables, les capacités, et l'état de l'instance via les resources, sans rien modifier.
2. **Lire des données et comprendre le schéma** — L'agent liste des enregistrements, inspecte les colonnes, et peut répondre à des questions sur les données.
3. **Proposer une évolution de schéma** — Le builder propose une migration (plan SQL), qui est examinée par un humain avant application (admin).
4. **Exécuter un endpoint custom autorisé** — L'agent appelle un endpoint TrailBase déployé, avec les guards de sécurité du mode courant.
5. **Assister un développeur** — Session interactive où l'agent aide à comprendre l'état d'une instance auto-hébergée, à diagnostiquer des problèmes de config ou de données.

## Adoption Path

1. **Connecter** — le développeur installe le binaire, configure l'URL et le mode, et le MCP se connecte à l'instance locale. ~2 min.
2. **Explorer / lire** — l'agent découvre le schéma via les resources, interroge les données via les tools. L'utilisateur valide que tout fonctionne en mode read-only. ~5 min.
3. **Proposer / exécuter** — l'agent propose des migrations ou appelle des endpoints (builder), ou administre l'instance (admin). Le mode d'accès monte progressivement selon la confiance.

Cette progression permet d'adopter mcp-trailbase sans risque : on commence en lecture, on valide le comportement, on monte en privileges.

## Success Metrics

1. **Time to first query** : un développeur se connecte à une instance locale en moins de 5 minutes (binaire → config → premier `list_records`).
2. **Couverture des tâches v1** : 90% des opérations CRUD + discovery sont faisables sans sortir du MCP.
3. **Zéro mutation destructive non confirmée** : aucune suppression ou modification non intentionnelle via le MCP en read-only ou builder.
4. **Compréhension correcte du schéma** : l'agent décrit correctement la structure des tables et les contraintes (testé par évaluation).
5. **Adoption** : mesure ouverte — nombre d'instances, forks GitHub, retours d'utilisateurs.

## Risks & Limitations

- **Surface TrailBase évolutive** : une nouvelle fonctionnalité TrailBase (nouveau type d'auth, nouveau type d'endpoint) peut casser l'introspection — nécessite une veille.
- **Diversité des configs auth** : OAuth, email/password, SSO — chaque flow a des contraintes différentes pour le MCP.
- **Risque d'exfiltration via lecture** : un agent en read-only peut accumuler beaucoup de contexte sur le schéma et les métadonnées.
- **Endpoints custom difficilement classables** : un endpoint peut avoir n'importe quel effet de bord — le typage par risque (safe/risky/critical) est un pari.
- **Concurrence d'un futur MCP officiel TrailBase** : si l'équipe TrailBase décide de livrer son propre serveur MCP, mcp-trailbase doit être suffisamment avancé pour rester crédible (ou être adopté comme officiel).

## Vision

À 2-3 ans, mcp-trailbase est le serveur MCP de référence pour tout backend auto-hébergé. Il ne se limite pas à TrailBase : son architecture modulaire (trait `BackendAdapter`, permissions découplées) permet d'ajouter d'autres backends (PocketBase, Supabase self-hosted, voire PostgreSQL brut). Le modèle d'introspection progressive devient un standard de facto pour les MCP orientés données. La distribution est un binaire unique qui se configure en 30 secondes et devient le réflexe « MCP backend » des développeurs auto-hébergés.
