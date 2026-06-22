---
stepsCompleted:
  - step-01-validate-prerequisites
  - step-02-design-epics
  - step-03-create-stories
inputDocuments:
  - planning-artifacts/prds/prd-mcp-trailbase-2026-06-21/prd.md
  - planning-artifacts/architecture.md
fr_count: 10
nfr_count: 5
arch_req_count: 1
ux_req_count: 0
epics_count: 3
epics_approved: true
---

# mcp-trailbase - Epic Breakdown

## Overview

This document provides the complete epic and story breakdown for mcp-trailbase, decomposing the requirements from the PRD, UX Design if it exists, and Architecture requirements into implementable stories.

## Requirements Inventory

### Functional Requirements

FR1: trailbase://instance — Expose les métadonnées de l'instance TrailBase (version, statut, capacités)
FR2: trailbase://schema / trailbase://table/{name} — Expose le catalogue des tables et leur structure détaillée
FR3: trailbase://capabilities — Expose les opérations autorisées par le mode courant
FR4: Authentification (login, refresh_session, logout)
FR5: Lecture records (get_record, list_records)
FR6: Écriture records (create_record, update_record)
FR7: propose_migration
FR8: call_endpoint
FR9: explore-instance — Prompt guidant l'agent dans la découverte d'une instance
FR10: propose-change — Prompt structurant une proposition de changement

### NonFunctional Requirements

NFR1: Temps de réponse — Lecture < 200ms, mutation < 1s sur instance locale
NFR2: Concurrence — Au moins 10 requêtes MCP simultanées sans dégradation mesurable
NFR3: Gestion d'erreurs — Toutes les erreurs typées au format MCP standard (Network, Auth, Forbidden, NotFound, Validation, BudgetExceeded, ConfirmationRejected, Internal, RateLimited)
NFR4: Résilience — Timeouts, retries limités (3 tentatives, backoff exponentiel), reconnexion transparente
NFR5: Distribution — Binaire unique statically linked + image Docker multi-arch (linux/amd64, linux/arm64), zero dépendance runtime

### Additional Requirements

- Workspace Cargo 2 crates : mcp-trailbase-core (lib) + mcp-trailbase-cli (bin)
- Architecture 3 couches strictes : `mcp/` (exposition) → `services/` (orchestration) → `ports/` (interfaces), avec `backend/` pour l'implémentation HTTP concrète
- Organisation par modules métier dans chaque couche : auth, schema, records, migrations, endpoints, instance — pas de fourre-tout
- AppContext (global, partagé) + SessionContext (par connexion) — deux structures distinctes, Send + Sync
- 5 repository traits : SchemaRepository, RecordRepository, AuthRepository, EndpointRepository, InstanceRepository
- TrailBaseClient **stateless** (ne stocke aucun token). Le token est porté par SessionContext et injecté à chaque requête. Pas de couplage client/session.
- Cache schéma avec TTL configurable (défaut 60s)
- Retry strategy : 3 tentatives, backoff exponentiel 1s/2s/4s
- Configuration : CLI args > env vars > config TOML > defaults (credentials jamais dans le TOML)
- CI/CD GitHub Actions : build.yml, test.yml, release.yml (cross-compilation + Docker multi-arch)
- Docker multi-arch : image basée scratch ou alpine, ghcr.io/herold/mcp-trailbase
- Stack : rmcp 1.7.0 (features schemars, macros, server), reqwest 0.13.4 (rustls), clap 4.6.1, tokio 1.52.3 (full), serde 1.0.228, thiserror 2.0.18, tracing 0.1.44, schemars 1.2.1
- Transport stdio first (Claude Desktop, Cursor, Opencode), HTTP streamable deferré v2
- Auth email/password v1, OAuth/SSO deferré v1.1+
- Audit v1 : AuditSink trait + implémentation tracing structuré **stdout obligatoire** (session_id, mode, action, decision, reason, timestamp). Pas de no-op. Persistance disque deferrée v1.1+.
- Modèle sécurité 4 couches : Policy (deny-by-default) → Guard (confirmation, budget, dry-run) → Audit (tracing stdout) → External Policy Hook (v1 design, v1.1+ actif)
- 9 types d'erreur standardisés avec 3 niveaux (BackendError → ServiceError → McpError), conversion via From traits
- `_mode` systématique dans toute réponse tool/resource structurée ; `_budget` quand pertinent (création, appel endpoint, proposition migration)

### UX Design Requirements

Aucun document UX Design trouvé.

### FR Coverage Map

### FR Coverage Map

FR1 (trailbase://instance): Epic 2 - Exploration et Lecture (Read-Only)
FR2 (trailbase://schema/table): Epic 2 - Exploration et Lecture (Read-Only)
FR3 (trailbase://capabilities): Epic 2 - Exploration et Lecture (Read-Only)
FR4 (Auth login/refresh/logout): Epic 1 - Fondation du Serveur et Authentification
FR5 (Lecture records): Epic 2 - Exploration et Lecture (Read-Only)
FR6 (Écriture records): Epic 3 - Écriture, Endpoints et Évolution (Builder+)
FR7 (propose_migration): Epic 3 - Écriture, Endpoints et Évolution (Builder+)
FR8 (call_endpoint): Epic 3 - Écriture, Endpoints et Évolution (Builder+)
FR9 (explore-instance prompt): Epic 2 - Exploration et Lecture (Read-Only)
FR10 (propose-change prompt): Epic 3 - Écriture, Endpoints et Évolution (Builder+)

### Epic 1: Fondation du Serveur et Authentification
Le développeur peut lancer le serveur MCP, le configurer via CLI/env/config, et connecter un agent IA avec authentification email/password.
**FRs couverts:** FR4
**Dépendances:** Aucune — épic autonome

#### Story 1.1: Scaffold workspace Cargo, types domaine et hiérarchie d'erreurs

**Objectif :** initialiser le socle du projet Rust avec un workspace propre, les crates mcp-trailbase-core et mcp-trailbase-cli, les types de domaine fondamentaux et une hiérarchie d'erreurs utilisable par toutes les couches.

**Scope :**
- Workspace Cargo à 2 crates : mcp-trailbase-core et mcp-trailbase-cli
- Dépendances minimales viables côté core et cli, cohérentes avec la stack cible Rust + rmcp + reqwest + tokio + clap + serde + thiserror
- Types domaine initiaux : AccessMode, RiskLevel, Intention, Capabilities, TableInfo, RecordId, RecordData
- Hiérarchie d'erreurs 3 niveaux : BackendError, PolicyError, McpError
- Réexports publics de base dans lib.rs

**Hors scope :** Aucune implémentation backend réelle. Aucun flow d'auth. Aucun transport MCP fonctionnel. Aucune policy concrète.

**Dépendances :** Aucune.

**Critères d'acceptation :**
- `cargo build --workspace` compile sans erreur
- `cargo clippy --workspace -- -D warnings` passe
- `cargo test --workspace` passe avec au moins un test par crate
- Le workspace contient exactement les deux crates prévues et une structure de modules de base référençable par les stories suivantes
- `AccessMode::from_str("read-only")`, `("builder")`, `("admin")` fonctionnent, et une valeur invalide retourne une erreur claire
- Les types de domaine sont agnostiques du transport et du backend, sans dépendance directe à reqwest ou rmcp
- Les trois types d'erreur existent, implémentent Display et std::error::Error, et peuvent être convertis proprement dans les couches supérieures

#### Story 1.2: Configuration et CLI du serveur

**Objectif :** fournir une configuration exploitable par un développeur local via CLI, variables d'environnement et fichier TOML, avec une règle de priorité claire.

**Scope :**
- Parsing CLI avec clap pour au moins : `--mode`, `--url`, `--transport`, `--config`
- Support des env vars principales
- Lecture d'un fichier config TOML
- Fusion des sources selon la priorité : CLI > env vars > TOML > defaults
- Validation de config minimale avant démarrage
- Interdiction des credentials sensibles dans le TOML, conformément à l'architecture cible

**Hors scope :** Aucun secret manager. Aucune persistance de session. Aucun démarrage de serveur MCP réel.

**Dépendances :** Story 1.1.

**Critères d'acceptation :**
- Le binaire accepte `--mode read-only|builder|admin` et `--transport stdio`, et refuse toute valeur invalide avec un message explicite via clap
- Une config peut être fournie par CLI, env vars ou TOML, et la priorité de fusion est testée
- Les valeurs par défaut sont appliquées si une option non obligatoire n'est pas fournie
- Les credentials ne peuvent pas être chargés depuis le fichier TOML si cette règle est retenue pour v1
- `cargo run -- --mode read-only --transport stdio --url http://localhost:4000` affiche une configuration résolue valide et exit 0
- Une URL non valide ou un mode manquant retourne une erreur de validation claire avant tout démarrage
- Des tests couvrent la fusion CLI / env / TOML et les cas d'erreur principaux

#### Story 1.3: Client HTTP TrailBase et traduction d'erreurs backend

**Objectif :** créer la couche unique de communication HTTP avec TrailBase, avec validation d'URL, timeouts, retries bornés et mapping d'erreurs standardisées.

**Scope :**
- TrailBaseClient **stateless** (ne stocke aucun token, aucune session), avec base_url, reqwest::Client, timeout configurable
- Validation d'URL : `http://localhost` et `http://127.0.0.1` autorisés, `https` requis ailleurs
- Méthode générique de requête HTTP qui reçoit le token en paramètre à chaque appel (pas de stockage interne)
- Retry limité sur erreurs réseau / 5xx selon la policy retenue
- Mapping HTTP → BackendError : Auth, Forbidden, NotFound, Validation, Network, Unexpected

**Hors scope :** Aucun login/logout. Aucun stockage de token. Aucun repository métier concret. Aucune intégration MCP.

**Dépendances :** Story 1.1.

**Critères d'acceptation :**
- `TrailBaseClient::new("https://example.com", ...)` construit un client valide, et `http://localhost:4000` est autorisé pour usage local
- Une URL non autorisée ou malformée est rejetée à la construction avec une erreur explicite
- Une réponse 401 est mappée en `BackendError::Auth`, 403 en `Forbidden`, 404 en `NotFound`
- Les timeouts et retries sont configurables et couverts par tests mockés
- Le client ne stocke pas le token — chaque méthode de requête reçoit un `Option<&str>` ou `&str` pour l'auth
- Aucun module hors backend n'importe `reqwest` directement
- `cargo test --workspace` passe avec des tests HTTP mockés pour les erreurs principales
- La couche backend ne dépend pas encore de `rmcp`

#### Story 1.4: Repository traits et frontières applicatives

**Objectif :** définir les ports d'accès aux capacités TrailBase pour éviter que le reste du code dépende directement du client HTTP concret.

**Scope :**
- Traits de repository ou ports applicatifs : AuthRepository, InstanceRepository, SchemaRepository, RecordRepository, EndpointRepository
- Signatures minimales des opérations v1 nécessaires à Epic 1 et aux epics suivants
- Contrats d'erreur basés sur BackendError
- Mocks ou fakes simples pour tests

**Hors scope :** Aucune implémentation complète de lecture/écriture métier. Aucun handler MCP. Aucune logique de permission.

**Dépendances :** Stories 1.1 et 1.3.

**Critères d'acceptation :**
- Les 5 repository traits existent et couvrent les surfaces v1 prévues par le PRD
- Les signatures sont suffisamment stables pour supporter login, refresh_session, logout, lecture instance et extension future vers records/schema/endpoints
- Les traits ne dépendent pas de `rmcp` ni de types liés au transport MCP
- Une implémentation mock ou fake permet de tester les couches supérieures sans HTTP réel
- Le code applicatif futur peut dépendre des traits plutôt que de `TrailBaseClient` directement
- `cargo clippy --workspace -- -D warnings` passe

#### Story 1.5: AppContext et SessionContext

**Objectif :** structurer proprement l'état global de l'application et l'état lié à une session agent, pour éviter que backend, auth, budgets et policy soient mélangés. SessionContext est le **seul propriétaire des tokens** — TrailBaseClient ne les stocke pas.

**Scope :**
- AppContext pour l'état partagé global : config résolue, repositories/backend (stateless), audit sink, cache commun
- SessionContext pour l'état de session : mode courant, session_id, token(s) en mémoire, budget state initial, pending confirmations
- APIs de création / reset / invalidation de session
- Préparation du support du refresh et du logout

**Hors scope :** Aucune policy complète. Aucun flow auth TrailBase réel. Aucun tool MCP public.

**Dépendances :** Stories 1.1 à 1.4.

**Critères d'acceptation :**
- AppContext et SessionContext sont séparés clairement entre état global et état sessionnel
- Le mode d'accès (read-only, builder, admin) est stocké dans le contexte de session, pas dupliqué dans plusieurs couches
- SessionContext est le seul endroit où les tokens résident — TrailBaseClient ne contient pas de champ token
- Les tokens sont stockés en mémoire uniquement, sans persistance disque
- Le logout logique peut invalider l'état de session local sans dépendre encore d'un transport MCP
- Les structures sont Send + Sync ou compatibles avec l'usage async visé si nécessaire
- Des tests couvrent la création, la mutation contrôlée et la remise à zéro de session

#### Story 1.6: Authentification et gestion de session

**Objectif :** implémenter les capacités d'auth v1 — login, refresh_session, logout — en s'appuyant sur les endpoints TrailBase email/password et le modèle de tokens en mémoire.

**Scope :**
- login email/password v1 seulement, conformément au resserrage du scope
- Utilisation de l'endpoint TrailBase `api/auth/v1/login` qui échange credentials valides contre des tokens (auth, csrf, refresh)
- refresh_session selon la mécanique retenue par TrailBase et le client
- logout avec invalidation locale de session au minimum, et appel backend si retenu
- Stockage des tokens en mémoire dans SessionContext
- Gestion des erreurs auth : credentials invalides, session expirée, refresh impossible

**Hors scope :** OAuth / PKCE / SSO en v1. MFA avancé si non retenu explicitement pour la v1. Persistance disque des tokens.

**Dépendances :** Stories 1.3 à 1.5.

**Critères d'acceptation :**
- `login(email, password)` utilise le endpoint TrailBase password auth et stocke les tokens retournés en mémoire
- Des credentials invalides retournent une erreur Auth claire
- `logout()` invalide la session locale, et les appels protégés suivants échouent tant qu'aucun nouveau login n'a eu lieu
- `refresh_session()` met à jour la session si le refresh réussit, et invalide proprement la session si le refresh échoue définitivement
- Aucun token n'est écrit sur disque
- OAuth n'apparaît pas dans le comportement v1 de la story
- Des tests mockés couvrent au minimum : login succès, login échec, refresh succès, refresh échec, logout

#### Story 1.7: Initialisation du serveur MCP et transport stdio

**Objectif :** rendre le serveur MCP réellement lançable en local via stdio, avec enregistrement des capacités initiales et handshake de base.

**Scope :**
- ServerHandler MCP
- Initialisation `initialize()` et métadonnées de serveur
- Transport stdio only pour v1
- Enregistrement des capacités exposées au stade de l'Epic 1 : au minimum auth tools si prêts, structure pour resources/tools/prompts futurs
- Bootstrap depuis le CLI et wiring avec AppContext

**Hors scope :** HTTP transport. Resources et tools complets de lecture/écriture des epics suivants. Prompt logic complète autre qu'un placeholder si nécessaire.

**Dépendances :** Stories 1.1 à 1.6.

**Critères d'acceptation :**
- Le binaire peut être lancé en mode stdio et initialise correctement un serveur MCP local
- `initialize()` retourne les capacités cohérentes avec l'état actuel du serveur et le mode configuré
- Le serveur enregistre au minimum les handlers nécessaires pour les tools d'auth si ceux-ci sont disponibles
- Le wiring passe par AppContext plutôt que par des singletons implicites
- Le démarrage échoue proprement avec une erreur explicite si la configuration est invalide
- Le transport HTTP n'est pas requis ni implémenté dans cette story, conformément au scope v1
- Un smoke test local valide que le binaire démarre, initialise le serveur et se ferme proprement

### Epic 2: Exploration et Lecture (Mode Read-Only)
L'agent IA peut explorer l'instance TrailBase (schéma, tables, capacités) et lire des enregistrements en mode read-only, avec rédaction configurable et RLS respectées.
**FRs couverts:** FR1, FR2, FR3, FR5, FR9
**Dépendances:** Nécessite Epic 1 (serveur + auth)

#### Story 2.1: ReadOnlyPolicy et visibilité filtrée

**Objectif :** implémenter la policy read-only comme première vraie policy fonctionnelle, avec deny-by-default et contrôle centralisé de la visibilité/exécutabilité, sans match dispersé sur AccessMode.

**Scope :**
- Implémentation ReadOnlyPolicy
- Méthodes de décision pour : visibilité des resources, visibilité des tools, niveau de détail exposé, colonnes redigées/masquées
- Matrice explicite des opérations autorisées en mode read-only
- Refus systématique des opérations non listées

**Critères d'acceptation :**
- Toute décision de visibilité ou d'exécution en mode read-only passe par ReadOnlyPolicy
- Les tools d'écriture et de mutation ne sont ni visibles ni exécutables en mode read-only, notamment create_record, update_record, propose_migration, call_endpoint
- Les resources read-only exposent moins de détails que builder/admin, conformément au principe d'introspection progressive
- La policy supporte la redaction de colonnes via configuration ou règles centralisées
- Aucun match direct sur AccessMode n'est introduit hors du module permissions/
- Des tests couvrent au minimum : allow read resource, allow read tools, deny write tools, filtre de détail, redaction de colonnes

#### Story 2.2: Cache schéma TTL et repository d'introspection

**Objectif :** construire la couche de découverte de schéma performante, avec cache mémoire TTL pour éviter les appels répétés et soutenir l'objectif de lecture < 200ms en local.

**Scope :**
- Repository d'introspection schéma
- Cache mémoire TTL 60s pour catalogue et détail table
- Clés de cache cohérentes pour schema global et table/{name}
- Expiration automatique
- Fallback backend si miss ou expiration

**Critères d'acceptation :**
- Le catalogue de schéma et le détail table passent par une couche de cache TTL mémoire
- Le TTL par défaut est 60 secondes, conformément à la décision architecturale
- Une lecture dans la fenêtre TTL n'effectue pas de nouvel appel backend pour la même ressource
- Une lecture après expiration du TTL recharge la donnée depuis le backend et remplace le cache
- Une table inexistante retourne NotFound et n'est pas cachée comme succès
- Des tests couvrent cache hit, cache miss, expiration TTL, et gestion de NotFound

#### Story 2.3: Resource trailbase://instance

**Objectif :** exposer les métadonnées de l'instance TrailBase dans un format MCP stable, exploitable par un agent pour comprendre l'environnement courant.

**Scope :**
- Provider MCP pour trailbase://instance
- Format JSON structuré incluant au minimum version, status, capabilities, avec _mode dans la réponse
- Filtrage du niveau de détail via ReadOnlyPolicy

**Critères d'acceptation :**
- La resource trailbase://instance est déclarée et lisible via MCP
- Elle retourne toujours un JSON structuré valide après connexion backend réussie
- La réponse inclut _mode comme indiqué dans les patterns de format
- En mode read-only, seules les informations basiques prévues sont exposées, pas les détails réservés à builder/admin
- En cas d'indisponibilité backend, une erreur MCP typée (Network ou Internal) est retournée
- Des tests couvrent succès nominal, filtrage read-only et erreur backend

#### Story 2.4: Resources trailbase://schema et trailbase://table/{name}

**Objectif :** fournir l'introspection du catalogue et du détail table, cœur de la découverte agent-side de TrailBase.

**Scope :**
- Provider MCP trailbase://schema
- Provider MCP trailbase://table/{name}
- Utilisation du cache TTL défini en story 2.2
- Filtrage read-only : schema (tables accessibles + résumé), table/{name} (colonnes, types, contraintes autorisées)

**Critères d'acceptation :**
- trailbase://schema retourne la liste des tables accessibles dans le mode courant
- trailbase://table/{name} retourne colonnes, types et contraintes autorisées pour une table existante
- Une table inexistante retourne NotFound
- Le niveau de détail est filtré par policy read-only, sans fuite d'information réservée à des modes supérieurs
- Les réponses incluent _mode
- Les lectures de schéma utilisent effectivement le cache TTL au lieu d'appeler systématiquement le backend
- Des tests couvrent catalogue, détail table, NotFound, cache hit, et filtrage read-only

#### Story 2.5: Resource trailbase://capabilities

**Objectif :** exposer à l'agent la liste des opérations autorisées dans le mode courant, afin qu'il adapte son comportement sans tenter d'actions interdites.

**Scope :**
- Provider MCP trailbase://capabilities
- Génération dynamique à partir de AccessPolicy / ReadOnlyPolicy, et non d'une liste hardcodée dispersée
- Inclusion des resources visibles, tools visibles et prompts visibles si souhaité dans le format

**Critères d'acceptation :**
- trailbase://capabilities retourne la liste des opérations disponibles dans le mode courant
- En mode read-only, les capacités de mutation ne sont pas présentes
- La resource est dérivée depuis la policy centrale, pas depuis une duplication manuelle de règles
- Le format retourné est structuré et directement exploitable par un agent pour choisir sa prochaine action
- La réponse inclut _mode
- Des tests valident que read-only n'expose ni create_record, ni update_record, ni propose_migration, ni call_endpoint

#### Story 2.6: Tools get_record et list_records avec redaction configurable

**Objectif :** rendre la lecture de données réellement utile, tout en conservant les garde-fous read-only, la pagination et la redaction de colonnes sensibles.

**Scope :**
- Tool get_record(table, id)
- Tool list_records(table, filters, pagination, sort?) selon ce qui est retenu en v1
- Respect des permissions TrailBase côté backend, y compris restrictions de lecture de données
- Pagination obligatoire ou par défaut bornée
- Redaction configurable de colonnes sensibles dans les réponses
- _mode dans les réponses structurées

**Critères d'acceptation :**
- get_record retourne un enregistrement si la table et l'ID existent et si TrailBase autorise la lecture
- list_records retourne une liste paginée et bornée, sans export illimité par défaut
- Une table inexistante ou un ID inexistant retourne NotFound
- Les colonnes configurées comme sensibles sont redigées ou masquées dans les réponses
- Le comportement de redaction passe par la policy ou une couche centrale, pas par des conditions dispersées dans les handlers
- Les réponses incluent _mode
- Des tests couvrent succès nominal, pagination, NotFound, redaction colonnes, et propagation d'erreurs auth/forbidden/network

#### Story 2.7: Prompt explore-instance et wiring MCP read-only

**Objectif :** fournir au runtime agent un prompt de découverte initiale cohérent avec les resources et tools read-only déjà disponibles.

**Scope :**
- Prompt MCP explore-instance
- Séquence de découverte recommandée : trailbase://instance → trailbase://capabilities → trailbase://schema → trailbase://table/{name} → list_records ciblé si pertinent
- Adaptation du prompt au mode read-only
- Wiring final dans le registre MCP des resources, tools et prompt de l'Epic 2

**Critères d'acceptation :**
- Le prompt explore-instance est enregistré dans le serveur MCP
- Le prompt guide l'agent en étapes logiques de découverte, conformément au FR9
- Le prompt est compatible avec le mode read-only et ne suggère pas d'opérations de mutation
- Les 4 resources MCP et les 2 tools de lecture de l'Epic 2 sont visibles dans le registre MCP quand le serveur tourne en read-only
- Le prompt mène à une synthèse exploitable de l'instance, du schéma et des capacités
- Un smoke test valide le wiring complet read-only : resources + tools + prompt

### Epic 3: Écriture, Endpoints et Évolution de Schéma (Builder+)
L'agent IA peut créer/modifier des enregistrements, appeler des endpoints custom et proposer des migrations de schéma, avec guards de sécurité, budgets et audit.
**FRs couverts:** FR6, FR7, FR8, FR10
**Dépendances:** Nécessite Epic 1 (serveur + auth) et Epic 2 (lecture)

#### Story 3.1: BuilderPolicy et AdminPolicy

**Objectif :** implémenter les deux policies restantes (builder, admin) avec la matrice d'autorisation étendue couvrant les écritures, les endpoints et les migrations, en conservant deny-by-default et l'héritage implicite des modes.

**Scope :**
- Implémentation BuilderPolicy : autorise les resources complètes, les tools d'écriture (create_record, update_record), call_endpoint et propose_migration
- Implémentation AdminPolicy : hérite de BuilderPolicy, ajoute la visibilité totale (config, logs instance) et les capacités supplémentaires (suppression des limites de budget)
- Mécanisme d'héritage implicite : AdminPolicy inclus BuilderPolicy inclus ReadOnlyPolicy
- Matrice complète des opérations pour les 3 modes (lecture, écriture, endpoints, migrations)
- Refus systématique des opérations non listées par mode

**Hors scope :** Aucun guard concret. Aucune implémentation de tool. Aucune intégration audit.

**Dépendances :** Story 2.1 (ReadOnlyPolicy).

**Critères d'acceptation :**
- BuilderPolicy autorise create_record, update_record, call_endpoint et propose_migration
- AdminPolicy autorise tout ce que builder autorise, plus la visibilité complète de l'instance
- Les tools de mutation ne sont ni visibles ni exécutables en mode read-only (vérifié via l'héritage)
- Aucun match direct sur AccessMode hors du module permissions/
- L'héritage est testable : AdminPolicy.applies_to("get_record") retourne vrai si ReadOnlyPolicy l'autorise
- Des tests couvrent : allow/deny par mode pour chaque type d'opération, héritage, deny-by-default pour les opérations non listées

#### Story 3.2: Audit infrastructure

**Objectif :** mettre en place la couche d'audit v1 réelle avec AuditSink trait, implémentation tracing structuré sur stdout, et support de payloads potentiellement rédigés.

**Scope :**
- Trait AuditSink avec méthode record(entry: AuditEntry)
- Structure AuditEntry : timestamp, session_id, mode, action (tool/resource), decision (allow/deny), reason, payload (redigé si sensible)
- Implémentation v1 : tracing::info! structuré sur stdout via tracing-subscriber avec format JSON
- Rédaction de payloads sensibles avant journalisation (mots-clés : password, token, secret, key)
- Intégration dans AppContext via Arc<dyn AuditSink>

**Hors scope :** Persistance disque ou base de données. Tableau de bord d'audit. Rotation de logs. Query d'audit. **Pas de no-op ou d'implémentation mémoire — l'audit v1 est obligatoirement tracing stdout.**

**Dépendances :** Story 1.5 (AppContext).

**Critères d'acceptation :**
- AuditSink trait est défini avec record(AuditEntry)
- AuditEntry contient timestamp, session_id, mode, action, decision, reason, et payload optionnel
- L'implémentation v1 produit un log JSON structuré sur stdout via tracing, pas de no-op par défaut
- Les champs sensibles (password, token, secret, key) sont automatiquement rédigés dans le payload avant journalisation
- AuditSink est accessible depuis AppContext
- Des tests couvrent : enregistrement d'une entrée, rédaction de champs sensibles, format du log produit

#### Story 3.3: Guards : budget volume, confirmation explicite, classification de risque, infrastructure dry-run

**Objectif :** implémenter la couche guard centralisée qui protège les opérations sensibles avant exécution, avec budgets atomiques, confirmations explicites, classification de risque et infrastructure dry-run.

**Scope :**
- BudgetGuard : compteur atomique par session pour create_record (100 ops/session), propose_migration (5 simultanées), call_endpoint builder (50 calls/session), admin illimité
- ConfirmationGuard : mécanisme de confirmation explicite avec generation d'un UUID, stockage dans SessionContext.pending_confirmations (max 10 pendantes), timeout monotone 60s → auto-deny, invalidation de toutes les confirmations pendantes au logout
- RiskClassification : heuristique basée sur mots-clés SQL (DROP→critical, ALTER→risky, CREATE→safe, défaut→risky). Classification endpoints : défaut risky, configurable par l'admin en safe/risky/critical
- Infrastructure dry-run : contrat technique pour prévisualiser l'impact avant exécution (diff SQL, estimation lignes affectées). Wiring prêt mais activation réelle repoussée à la story applicative qui en a besoin.
- Integration dans services/ via des guards composables

**Hors scope :** Application dry-run réelle sur les tools (faite dans les stories 3.4–3.6). External Policy Hook (v1.1+).

**Dépendances :** Stories 1.5 (SessionContext), 3.1 (BuilderPolicy).

**Critères d'acceptation :**
- BudgetGuard maintient des compteurs atomiques par session, reset à la reconnexion
- create_record au-delà de 100 ops/session → BudgetExceeded
- propose_migration au-delà de 5 simultanées → BudgetExceeded
- ConfirmationGuard génère un UUID, stocke PendingAction avec timeout monotone 60s, auto-deny à expiration
- Maximum 10 confirmations pendantes par session — la 11e est refusée
- Le logout invalide toutes les confirmations pendantes de la session
- confirm_action(id) valide et proceed, reject_action(id) annule
- RiskClassification classe DROP→critical, ALTER→risky, CREATE→safe
- La classification par défaut d'un endpoint non configuré est risky
- L'infrastructure dry-run pose le trait/utilitaire de preview sans l'activer sur un tool concret
- Des tests mockés couvrent budget avant/dépasse, confirmation acceptée/refusée/timeout, max pending atteint, invalidation au logout, classification risque

#### Story 3.4: Tools create_record et update_record avec guards

**Objectif :** exposer les outils d'écriture de données en mode builder+, avec guards de budget, confirmation pour les actions sensibles, et intégration complète audit.

**Scope :**
- Tool create_record(table, data) avec validation de types avant envoi
- Tool update_record(table, id, data) avec validation de types avant envoi
- Guards actifs : BudgetGuard (décrémente **uniquement après succès backend**), ConfirmationGuard (déclenché si impact jugé sensible)
- Audit : enregistrement de chaque création/mise à jour (allow/deny, payload redigé)
- `_mode` et `_budget` (remaining ops) dans les réponses
- Read-only → Forbidden (via BuilderPolicy)

**Hors scope :** delete_record (v1.1). Import en masse. Rollback.

**Dépendances :** Stories 1.4 (RecordRepository), 2.1 (ReadOnlyPolicy), 3.1 (BuilderPolicy), 3.2 (Audit), 3.3 (Guards).

**Critères d'acceptation :**
- create_record(table, data) insère un enregistrement et retourne l'enregistrement créé avec son ID
- update_record(table, id, data) met à jour un enregistrement existant et retourne l'enregistrement modifié
- En mode read-only, les deux tools retournent Forbidden
- BudgetGuard est décrementé **après succès backend uniquement** (pas sur échec)
- ConfirmationGuard est déclenché si la classification de l'opération le requiert
- Les types de champs sont validés avant envoi à TrailBase (erreur Validation si type incorrect)
- Table/ID inexistant → NotFound
- Chaque opération est enregistrée via AuditSink avec payload redigé
- Les réponses incluent `_mode` et `_budget` (remaining)
- Des tests couvrent : création, mise à jour, forbidden read-only, budget exceeded, confirmation requise, validation types, NotFound

#### Story 3.5: Tool call_endpoint avec classification de risque

**Objectif :** exposer l'appel aux endpoints custom TrailBase, avec classification de risque par endpoint et déclenchement des guards appropriés.

**Scope :**
- Tool call_endpoint(endpoint_name, payload)
- Classification de risque : safe (pas de confirmation), risky (confirmation requise), critical (confirmation + dry-run si applicable)
- Classification par défaut : risky. Configurable par l'admin dans la config serveur.
- Guards : BudgetGuard (50 calls/session builder, illimité admin, décrémenté après succès uniquement), ConfirmationGuard (risky+)
- Audit : enregistrement de chaque appel
- `_mode` et `_budget` (remaining calls) dans les réponses
- Read-only → Forbidden

**Hors scope :** Découverte dynamique des endpoints disponibles. Gestion des webhooks. Endpoint runtime management.

**Dépendances :** Stories 1.4 (EndpointRepository), 3.1 (BuilderPolicy), 3.2 (Audit), 3.3 (Guards).

**Critères d'acceptation :**
- call_endpoint(endpoint_name, payload) exécute l'endpoint et retourne le résultat
- Un endpoint safe ne nécessite pas de confirmation
- Un endpoint risky ou non configuré nécessite une confirmation explicite
- Un endpoint critical nécessite une confirmation + dry-run si applicable
- BudgetGuard est décrementé après chaque appel réussi (builder), pas sur échec
- Read-only → Forbidden
- Endpoint inexistant → NotFound
- Chaque appel est enregistré via AuditSink
- Les réponses incluent `_mode` et `_budget` (remaining)
- Des tests couvrent : appel nominal, classification safe/risky/critical, budget exceeded, forbidden, NotFound

#### Story 3.6: Tool propose_migration avec estimation d'impact

**Objectif :** exposer la capacité de proposition d'évolution de schéma, avec analyse de risque SQL, estimation d'impact, et guards de budget/confirmation — sans exécution.

**Scope :**
- Tool propose_migration(description, sql)
- Analyse heuristique du risque SQL : DROP→critical, ALTER→risky, CREATE→safe
- Estimation d'impact : nombre de tables affectées, type d'opération, risque
- Guards : BudgetGuard (5 simultanées, décrémenté après soumission réussie), ConfirmationGuard (toujours requise pour proposer)
- Résultat : plan de migration structuré (description, diff, impact, risque) sans exécution
- Audit : enregistrement de chaque proposition (payload SQL redigé si sensible)
- `_mode` et `_budget` (remaining slots) dans les réponses
- Builder peut proposer mais pas appliquer → Forbidden si tentative d'application

**Hors scope :** apply_migration (admin v1.1+). revert. SQL arbitraire exécutable sur l'instance. Parsing SQL avancé (heuristique basée sur mots-clés suffit en v1).

**Dépendances :** Stories 3.1 (BuilderPolicy), 3.2 (Audit), 3.3 (Guards).

**Critères d'acceptation :**
- propose_migration(description, sql) retourne un plan avec description, diff SQL, impact estimé, classification risque
- Le plan n'est pas exécuté — seulement analysé et retourné
- Builder ne peut pas appliquer → Forbidden
- BudgetGuard limite à 5 propositions simultanées, décrémenté après soumission réussie
- ConfirmationGuard est déclenché (proposer une migration est toujours une action sensible)
- DROP TABLE → critical, ALTER TABLE → risky, CREATE TABLE → safe
- Chaque proposition est enregistrée via AuditSink
- Les réponses incluent `_mode` et `_budget` (remaining slots)
- Des tests couvrent : proposition CREATE/ALTER/DROP, budget exceeded, forbidden si tentative d'apply, audit logging

#### Story 3.7: Prompt propose-change et wiring MCP builder complet

**Objectif :** fournir le prompt de structuration de changement et finaliser le wiring MCP de toutes les capacités builder (tools + resources étendues + guards + audit).

**Scope :**
- Prompt MCP propose-change : structure la proposition en 3 sections (Contexte, Changement proposé, Impact estimé)
- Format de sortie compatible avec l'entrée de propose_migration
- Wiring final du registre MCP builder : resources complètes (instance détaillée), tous les tools (auth + lecture + écriture + endpoints + migrations), prompts (explore-instance + propose-change)
- Intégration des guards et de l'audit dans le pipeline de chaque tool builder
- _mode dans toutes les réponses

**Hors scope :** Mode admin complet (v1.1+). External Policy Hook (v1.1+). HTTP transport (v2).

**Dépendances :** Stories 3.1 à 3.6, 2.7 (wiring read-only existant).

**Critères d'acceptation :**
- Le prompt propose-change est enregistré dans le serveur MCP
- La sortie du prompt contient exactement 3 sections : Contexte (>50 caractères), Changement proposé (SQL ou spec endpoint), Impact estimé (>20 caractères)
- Le format de sortie est compatible avec l'entrée de propose_migration
- L'absence d'une section obligatoire produit une sortie invalide détectable
- Tous les tools de l'Epic 3 (create_record, update_record, call_endpoint, propose_migration) sont enregistrés et visibles en mode builder
- Les guards (budget, confirmation) et l'audit sont actifs sur tous les tools d'écriture
- Les resources exposent le niveau de détail builder complet
- Un smoke test valide le wiring complet builder : resources étendues + tous les tools + prompts + guards + audit
- En mode read-only, les tools builder ne sont pas visibles dans le registre MCP
