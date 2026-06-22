---
title: "mcp-trailbase — Serveur MCP Rust pour TrailBase"
status: draft
created: 2026-06-21
updated: 2026-06-21
---

# PRD : mcp-trailbase

> Serveur MCP self-hosted-first qui expose TrailBase aux agents IA avec introspection progressive et sécurité par mode.

## 1. Contexte et Problème

Les développeurs qui auto-hébergent TrailBase utilisent de plus en plus d'agents IA (Claude, Cursor, Copilot) pour explorer des bases, générer des requêtes, proposer des migrations ou exécuter des endpoints. Les solutions actuelles ne répondent pas au besoin :

- **Dashboard manuel** : l'utilisateur bascule entre l'agent et l'admin UI — le flux est cassé.
- **Proxy HTTP brut** : l'API REST TrailBase est exposée directement à l'agent — pas de contrôle granulaire, risque de mutation accidentelle.
- **Pas de modèle de permissions agent-side** : un agent peut lire et écrire sans distinction de mode.
- **Solutions MCP existantes** (Supabase, PocketBase, Appwrite) couvrent partiellement l'accès MCP aux backends, mais répondent mal au besoin self-hosted-first, local-first, avec introspection filtrée par mode et modèle de sécurité agent-side explicite.

**Notre réponse** : un serveur MCP Rust, binaire unique, qui se connecte à une instance TrailBase via son API REST et expose ses capacités avec un modèle de sécurité à trois modes (read-only / builder / admin) et introspection progressive deny-by-default.

## 2. Why Now

Plusieurs tendances convergent pour rendre ce projet pertinent maintenant :

- **Adoption des agents IA** : Claude Desktop, Cursor, Copilot, Windsurf — les développeurs utilisent quotidiennement des agents qui ont besoin d'accéder à leurs données et à leur infrastructure.
- **Maturité du protocole MCP** : le standard se stabilise, les clients natifs se multiplient, une catégorie « MCP pour BaaS » émerge.
- **Boom du self-hosted** : la méfiance envers le cloud propriétaire pousse les équipes vers des solutions auto-hébergées — mais aucun MCP n'est conçu pour ce paradigme avec un modèle de sécurité agent-side.
- **Absence d'un standard sûr pour le self-hosted** : les serveurs MCP BaaS existants répondent au cas cloud ou sont des proxies CRUD sans modèle de permissions. Le marché attend un serveur local-first avec sécurité par conception.

## 3. Objectifs Produit v1

| # | Objectif | Critère de succès |
|---|----------|-------------------|
| O-1 | Permettre à un agent IA de découvrir et explorer une instance TrailBase avec un niveau de détail adapté à son mode | L'agent peut lister les tables, leurs colonnes/types, les métadonnées et les capacités autorisées sans mutation non intentionnelle |
| O-2 | Permettre à un agent IA de lire et écrire des données avec des garde-fous explicites | CRUD records disponible en mode builder+ avec guards volume et confirmation |
| O-3 | Permettre à un agent IA de proposer des évolutions de schéma sans risque d'application non supervisée | `propose_migration` génère un plan SQL examinable — l'application est humaine ou admin (v1.1+) |
| O-4 | Fournir un modèle de sécurité agent-side explicite, deny-by-default, avec policy/guard/audit | 3 modes d'accès, politique centralisée (`AccessPolicy`), guards par mode, audit logging |
| O-5 | Distribution simple et immédiate | Binaire unique statically linked + image Docker — time to first query < 5 min |

## 4. Personas et Cas d'Usage

### 4.1 Primaire — Le Développeur

Développeur backend/fullstack qui auto-héberge TrailBase. Utilise des agents IA au quotidien pour coder, déboguer, explorer ses bases. Veut connecter Claude Desktop ou Cursor à son instance locale sans risque et avec une config minimale.

**JTBD :**
- « Je veux que mon agent comprenne le schéma de ma base sans que je lui explique. »
- « Je veux pouvoir lui demander de créer un enregistrement de test sans qu'il efface la prod. »
- « Je veux monter en privilèges progressivement selon ma confiance. »

### 4.2 Secondaire — L'Équipe TrailBase

Équipe qui maintient l'instance et les données. A besoin d'auditabilité et de certitude que le MCP ne peut pas outrepasser ses droits.

**JTBD :**
- « Je dois savoir ce que l'agent a fait. »
- « Par défaut, l'agent ne peut rien casser. »
- « Je veux pouvoir étendre le serveur pour couvrir de nouvelles capacités TrailBase. »

### 4.3 Exécution — L'Agent IA

Le runtime qui consomme les tools/resources/prompts MCP. Ce n'est pas un stakeholder humain mais un acteur technique central — le serveur est conçu pour lui fournir des primitives utiles, typées, sans ambiguïté. Son mode d'accès (read-only / builder / admin) détermine ce qu'il peut voir et faire.

### 4.4 Cas d'Usage

**CU-1 : Explorer une instance locale inconnue** — Le développeur demande à l'agent de découvrir le schéma, les tables, les capacités et l'état de l'instance via les resources. Mode read-only suffit. Réalise O-1.

**CU-2 : Lire des données et comprendre le schéma** — Le développeur interroge l'agent sur les données : l'agent liste les enregistrements (`list_records`), inspecte les colonnes (`trailbase://table/{name}`), et répond aux questions. Réalise O-1.

**CU-3 : Créer / modifier des données de test** — Le développeur demande à l'agent de créer un enregistrement de test. L'agent utilise `create_record` / `update_record` en mode builder, avec guards de volume. Réalise O-2.

**CU-4 : Proposer une évolution de schéma** — Le développeur utilise l'agent en mode builder pour générer un plan SQL via `propose_migration`. Le plan est examiné par un humain avant application (admin, v1.1+). Réalise O-3.

**CU-5 : Exécuter un endpoint custom autorisé** — Le développeur demande à l'agent d'appeler un endpoint autorisé via `call_endpoint` en mode builder+, avec guards du mode courant. Réalise O-2.

## 5. Glossaire

Les définitions suivantes s'appliquent à l'ensemble du document. Tout terme du domaine employé dans les FR, SMs, ou sections techniques renvoie à cette entrée.

- **AccessMode** — Mode d'accès de l'agent (read-only, builder, admin). Détermine ce qui est visible (introspection progressive) et exécutable (policy). Un mode supérieur hérite des droits des modes inférieurs.
- **Deny-by-default** — Principe de sécurité : toute opération non explicitement autorisée est refusée. Implémenté par le trait `AccessPolicy`.
- **Progressive introspection** — La profondeur d'exposition des resources et tools varie selon le mode : read-only reçoit une vue filtrée, builder le détail fonctionnel, admin tout voir.
- **Resource** — Primitive MCP qui expose l'état d'un objet (schéma, instance, capacités). Répond à "quelle est la vérité sur X ?".
- **Tool** — Primitive MCP qui déclenche une action (login, get_record, propose_migration). Répond à "fais quelque chose".
- **Prompt** — Primitive MCP qui guide le raisonnement de l'agent (explore-instance, propose-change). Répond à "aide-moi à raisonner".
- **Policy** — Couche de décision d'autorisation. Répond à "est-ce visible/exécutable/dans quelle mesure ?" via `AccessPolicy`. Deny-by-default.
- **Guard** — Couche de vérification avant exécution. Ajoute confirmation, dry-run, budget volume, séparation proposer/appliquer. Déclenché après la policy.
- **Audit** — Couche de journalisation. Enregistre toute décision (allow/deny) et toute action exécutée, avec timestamp, mode, payload redigé.
- **External Policy Hook** — Validation externe optionnelle pour les actions à fort impact. Format : fichier YAML, script, ou appel HTTP (v1 design, activé en v1.1+).
- **RLS** — Row Level Security. Mécanisme TrailBase qui restreint les lignes visibles selon l'identité du client. Dans mcp-trailbase, RLS est respectée pour l'identité du compte service utilisé par le serveur.
- **Rédaction** — Mécanisme de masquage de colonnes en mode read-only. Configurable par l'admin via glob de noms de colonnes.
- **Budget** — Limite quantitative par session (create_record, propose_migration, call_endpoint). Implémenté comme guard. Reset à la reconnexion.
- **Session** — Durée de vie d'une connexion MCP authentifiée. Délimite la validité du token en mémoire et le périmètre des budgets.
- **Token** — Jeton d'authentification (JWT) stocké en mémoire, attaché automatiquement aux requêtes HTTP vers TrailBase.
- **Dry-run** — Mode de prévisualisation : affiche le diff ou l'impact estimé d'une action avant exécution réelle.
- **Migration proposal** — Plan de modification de schéma (SQL) généré par `propose_migration`. Non exécutable en v1 — nécessite une application humaine ou admin (v1.1+).
- **Endpoint custom** — Endpoint déployé sur TrailBase par l'utilisateur. Classifié par risque (safe/risky/critical) pour le guard `call_endpoint`.
- **Capabilities** — Ensemble des opérations autorisées par le mode courant. Exposé via la resource `trailbase://capabilities`.
- **BackendAdapter** — Trait Rust définissant l'interface de communication avec le backend (TrailBase en v1). Permet une extension future à d'autres backends.
- **Execution substrate** — Runtime qui consomme les primitives MCP (l'agent IA : Claude, Cursor, etc.). Pas un stakeholder humain mais un acteur technique central du design.

## 6. Scope Fonctionnel v1

### 5.1 Resources

Toutes les resources disponibles dans tous les modes, avec un niveau de détail variable (introspection progressive). La règle : read-only reçoit une vue utile mais filtrée ; builder reçoit le détail fonctionnel complet ; admin reçoit tout.

| Resource | Read-only | Builder | Admin |
|----------|-----------|---------|-------|
| `trailbase://instance` | Version, statut, infos basiques | Détail instance | Complet (config, logs) |
| `trailbase://schema` | Noms des tables, résumé | Catalogue complet (colonnes, types, contraintes) | Complet |
| `trailbase://table/{name}` | Colonnes, types, contraintes | Détail complet | Complet |
| `trailbase://capabilities` | Opérations autorisées (sans mécanique d'exécution) | Opérations complètes | Opérations complètes |

#### FR-1: trailbase://instance

Le serveur expose les métadonnées de l'instance TrailBase (version, capacités, statut).

**Conséquences (testables) :**
- Retourne toujours une resource valide après connexion
- Les champs diffèrent selon le mode selon le contrat ci-dessous
- Format : JSON structuré avec `version`, `status`, `capabilities`

**Contrat champ par mode :**

| Champ | Read-only | Builder | Admin |
|-------|-----------|---------|-------|
| `version` | ✔ | ✔ | ✔ |
| `status` | ✔ | ✔ | ✔ |
| `capabilities` | ✔ (lecture seule) | ✔ (complet) | ✔ (complet) |
| `config` | — | — | ✔ |
| `logs` | — | — | ✔ |

#### FR-2: trailbase://schema / trailbase://table/{name}

Le serveur expose le catalogue global des tables et leur structure détaillée.

**Conséquences (testables) :**
- `trailbase://schema` liste toutes les tables accessibles par le mode
- `trailbase://table/{name}` retourne colonnes, types et contraintes
- Read-only : noms + types ; Builder : détails complets
- Table inexistante → `NotFound`

#### FR-3: trailbase://capabilities

Le serveur expose les opérations autorisées par le mode courant.

**Conséquences (testables) :**
- Retourne un tableau JSON de noms de tools disponibles dans le mode courant (format : `["get_record", "list_records", ...]`)
- Un agent read-only ne voit pas `create_record` ou `propose_migration`
- Le tableau correspond exactement aux tools que le mode autorise (vérifiable en cross-référence avec la matrice §8.1)

### 5.2 Tools

#### FR-4: Authentification (login, refresh_session, logout)

L'agent peut s'authentifier, rafraîchir sa session et se déconnecter.

| Tool | Modes | Comportement |
|------|-------|-------------|
| `login` | Tous | Authentification email/password. Retourne un token session en mémoire. OAuth est hors scope v1 (cf. §10.1). |
| `refresh_session` | Tous | Renouvellement du token avant expiration |
| `logout` | Tous | Fin de session, invalidation du token en mémoire |

**Conséquences (testables) :**
- `login` credentials valides → token ; invalides → `Auth`
- `logout` invalide le token : les appels suivants échouent avec `Auth`
- `refresh_session` prolonge la session (durée à définir)
- Les tokens ne sont pas persistés sur disque en v1 (cf. A-1)

#### FR-5: Lecture records (get_record, list_records)

L'agent peut lire des enregistrements dans tous les modes. Le mode read-only a accès aux données avec les contraintes suivantes :

- Les RLS (Row Level Security) TrailBase sont respectées pour l'identité du **compte service** utilisé par le serveur MCP pour se connecter à l'API TrailBase. En v1, le serveur n'agit pas au nom d'un utilisateur final — RLS est évaluée contre les droits du compte service configuré dans la connexion MCP. (cf. A-8)
- Un mécanisme de rédaction de champs peut être configuré par l'admin pour masquer des colonnes sensibles en mode read-only (cf. A-2)
- Pas d'export total sans filtre — pagination obligatoire

**Conséquences (testables) :**
- `get_record(table, id)` retourne l'enregistrement si existant et autorisé par RLS
- `list_records(table, filters)` retourne une liste paginée (taille de page max configurable)
- Table/ID inexistant → `NotFound`

#### FR-6: Écriture records (create_record, update_record)

L'agent peut créer et modifier des enregistrements en mode builder+ avec guards actifs.

**Conséquences (testables) :**
- `create_record(table, data)` insère et retourne l'enregistrement créé
- `update_record(table, id, data)` met à jour et retourne l'enregistrement modifié
- Read-only → `Forbidden`
- Dépassement du budget volume → guard déclenché
- Les types de champs sont validés avant envoi à TrailBase
- `delete_record` explicitement hors scope v1

#### FR-7: propose_migration

Le builder peut générer un plan SQL de migration. L'application du plan est réservée à admin (v1.1+).

**Conséquences (testables) :**
- `propose_migration(description, sql_or_ddl)` retourne un plan avec diff et impact estimé
- Le plan n'est pas exécuté — seulement enregistré et retourné
- Builder ne peut pas appliquer → `Forbidden`
- Budget de propositions : cf. §5.4

#### FR-8: call_endpoint

L'agent peut appeler un endpoint custom TrailBase déployé (builder+). Guards par classification de risque.

**Conséquences (testables) :**
- `call_endpoint(endpoint_name, payload)` exécute et retourne le résultat
- La classification de risque de l'endpoint (safe/risky/critical) est vérifiée avant exécution
- Endpoint « critique » → confirmation explicite requise
- Read-only → `Forbidden`
- Budget d'appels : cf. §5.4

### 5.3 Prompts

#### FR-9: explore-instance

Guide l'agent dans la découverte d'une instance : schéma, tables, capacités, état. S'adapte au mode courant.

**Conséquences (testables) :**
- Le prompt structure la découverte en étapes logiques
- Read-only reçoit un périmètre adapté
- La sortie est une synthèse exploitable par l'agent

#### FR-10: propose-change

Structure une proposition de changement (migration ou endpoint) avant soumission.

**Conséquences (testables) :**
- La sortie du prompt contient exactement trois sections : `Contexte` (>50 caractères), `Changement proposé` (SQL ou spec endpoint), `Impact estimé` (>20 caractères)
- Le format de sortie est compatible avec l'entrée de `propose_migration`
- L'absence d'une section obligatoire produit une sortie invalide détectable

### 5.4 Valeurs Initiales des Guards

> Paramètres de tuning, pas des exigences produit figées. À ajuster par l'implémenteur selon les retours d'usage.

| Guard | Valeur initiale | Notes |
|-------|-----------------|-------|
| Budget `create_record` / session | 100 ops | Compteur reset à la reconnexion |
| Budget `propose_migration` simultanées | 5 | Une soumise = une libérée |
| Budget `call_endpoint` (builder) | 50 calls / session | Admin : illimité |
| Classification endpoint par défaut | `risky` | L'admin peut marquer safe/risky/critical dans la config |
| Risque estimé migration | Heuristique simple | DROP/ALTER → critical ; CREATE → safe ; par défaut → risky |

## 7. Exigences Non Fonctionnelles

#### NFR-1: Temps de réponse

Opérations de lecture (get_record, list_records, resources) < 200ms sur instance locale. Mutations < 1s.

#### NFR-2: Concurrence

Au moins 10 requêtes MCP simultanées sans dégradation mesurable (tokio async).

#### NFR-3: Gestion d'erreurs

Toutes les erreurs typées et documentées au format MCP standard : `Network` / `Auth` / `Forbidden` / `NotFound` / `Validation` / `BudgetExceeded` / `ConfirmationRejected` / `Internal`.

#### NFR-4: Résilience

Timeouts, retries limités (3 tentatives, backoff exponentiel), reconnexion transparente.

#### NFR-5: Distribution

- Binaire unique statically linked (Rust stable)
- Image Docker multi-arch (linux/amd64, linux/arm64)
- Zero dépendance runtime (pas de Python, Node, JRE)

## 8. Contraintes de Sécurité

Le modèle de sécurité s'articule en quatre couches. La couche **Policy** décide ce qui est visible et exécutable ; **Guard** ajoute des vérifications avant exécution ; **Audit** enregistre toute décision ; **External Policy Hook** permet une validation additionnelle pour les actions à fort impact.

### 8.1 Modèle d'Introspection Progressive

La profondeur d'exposition varie par mode. Un mode supérieur hérite des capacités des modes inférieurs.

| Mode | Lecture données | Écriture |
|------|----------------|----------|
| **Read-only** | Schéma (noms, types, contraintes) + données utilisateur avec rédaction configurable | Aucune |
| **Builder** | Schéma complet, données, contrats endpoints, détails migrations | CRUD records (guards), proposer migrations, appeler endpoints |
| **Admin** | Tout (config, logs, endpoints, diagnostics) | Tout avec confirmations, dry-run, audit |

**Règle « read-only et données » :** read-only peut lire les données (nécessaire pour CU-2, CU-5), mais :
- Les RLS TrailBase sont respectées pour l'identité du compte service (cf. §6 FR-5)
- Un mécanisme de rédaction permet à l'admin de masquer des colonnes sensibles pour ce mode
- Pas d'export en masse — pagination et limites par défaut

### 8.2 Policy — Décision d'Autorisation

Couche centralisée qui répond à trois questions : « Est-ce visible ? », « Est-ce exécutable ? », « Quel niveau de détail ? ».

**Mécanisme :** Trait `AccessPolicy` avec une implémentation par mode. Deny-by-default : toute combinaison non explicitement autorisée est refusée.

**Règle d'implémentation :** les modules métier ne connaissent pas les modes directement — ils interrogent la policy. Aucun `match` sur `AccessMode` en dehors du module `permissions/`.

### 8.3 Guard — Confirmation et Budgets

Couche déclenchée avant exécution effective. Ajoute des vérifications pour les actions sensibles :

| Guard | Déclencheur | Action |
|-------|-------------|--------|
| Confirmation explicite | Action destructrice (DROP, DELETE, endpoint critical) | Agent reçoit un `confirmation_required(id, description)`. Le développeur confirme ou rejette via un second tool `confirm_action(id)` ou `reject_action(id)`. Timeout 60s → auto-deny. |
| Dry-run / preview | Migration, endpoint à effet de bord | Afficher le diff/l'impact avant exécution |
| Budget volume | Création, proposition, appel endpoint | Bloquer si le quota session est dépassé |
| Séparation proposer/appliquer | Migration | Le builder propose, l'admin applique (v1.1+) |

### 8.4 Audit — Journalisation

Toute décision (allow/deny) et toute action exécutée est enregistrée. Le format d'audit inclut :

- Timestamp, mode, tool/resource, payload (redigé si sensible)
- Décision de la policy
- Guards déclenchés et leur résultat
- Identifiant de session

### 8.5 External Policy Hook (v1 design)

Pour les actions à fort impact (apply_migration en v1.1+, endpoint critique), l'admin peut configurer un hook externe qui reçoit la décision proposée et peut la bloquer. Format à définir — fichier de politique YAML, script exécutable, ou appel HTTP.

**En v1 :** prévu dans l'architecture du module `permissions/` mais non activé par défaut.

### 8.6 Synthèse : Couches de Sécurité

| Couche | Rôle | Exemples |
|--------|------|----------|
| **Policy** | Décide visible/exécutable par mode | `AccessPolicy::is_visible(tool, mode)`, deny-by-default |
| **Guard** | Vérifie avant exécution | Confirmation, dry-run, budget, séparation proposer/appliquer |
| **Audit** | Enregistre décision + action | Log structuré : timestamp, mode, tool, décision |
| **External Hook** | Validation externe pour actions à fort impact | Fichier YAML, script, hook HTTP (v1 design, v1.1+ actif) |

## 9. Critères de Succès

#### SM-1 : Time to first query

Un développeur se connecte à une instance locale en moins de 5 minutes (téléchargement → config → premier `list_records`).

**Contre-métrique :** Ne pas sacrifier la sécurité. La config par défaut est read-only.

#### SM-2 : Couverture des scénarios de référence

Un set de 10 scénarios couvrant les cas d'usage v1 (CU-1 à CU-5) est défini. 8/10 sont réalisables sans sortir du MCP, 0 action destructive sans confirmation.

**Valide :** O-1, O-2, O-3

#### SM-3 : Zéro mutation destructive non confirmée

Aucune suppression ou modification non intentionnelle via le MCP en read-only ou builder. Audit logging vérifiable. Toute action destructive est précédée d'une confirmation explicite.

**Valide :** O-4

#### SM-4 : Qualité d'inférence du schéma

L'agent décrit correctement la structure des tables et les contraintes dans un benchmark standardisé de 5 questions sur un schéma de démo.

**Valide :** O-1

#### SM-5 : Métrique de diffusion

> 100 GitHub stars dans les 3 mois post-lancement.

**Note :** métrique de traction, pas un critère d'acceptation pour la v1.

## 10. Hors Scope et Risques

### 10.1 Hors Scope v1

| Item | Déferred vers | Raison |
|------|---------------|--------|
| `delete_record` | v1.1 | Opération à risque — nécessite guards forts et validation |
| `subscribe` (realtime) | Opt-in expérimental v1.1 | Complexité additionnelle, pas critique pour la v1 |
| `apply_migration` / `revert` | Admin v1.1+ | Application destructive — nécessite cycle complet de validation |
| Gestion utilisateurs | Admin v2 | Hors scope MCP — le dashboard TrailBase gère cela |
| HTTP streamable transport | v2 | stdio suffit pour les clients de la v1 (Claude Desktop, Cursor) |
| Persistance tokens disque | v1.1+ | Acceptable en mémoire pour des sessions < 24h |
| Support OAuth (login social, SSO) | v1.1+ | Complexité de flow, redirections et gestion de consentement hors scope d'un serveur stdio local en v1 |

### 10.2 Non-Objectifs par Principe

Ces limites sont durables, pas seulement v1 :

- **Pas de SQL arbitraire exécutable** : le serveur n'expose pas de terminal SQL. En v1, le SQL apparaît uniquement comme artefact de proposition dans `propose_migration`, sans exécution directe sur l'instance. L'agent ne peut pas exécuter de requêtes arbitraires.
- **Pas d'autonomie destructive** : aucune action irréversible sans confirmation humaine explicite, quel que soit le mode.
- **Pas de remplacement du dashboard** : mcp-trailbase est une couche d'accès agent. L'admin UI TrailBase reste l'outil de gestion d'instance.
- **Pas de promesse multi-backend en v1** : le serveur est conçu exclusivement pour TrailBase. L'architecture modulaire (`BackendAdapter`) ouvre la voie à d'autres backends dans la vision 2-3 ans, mais ce n'est pas un objectif v1.

### 10.3 Mode Admin en v1

Le mode admin existe en v1 comme modèle d'autorisation et de visibilité (lecture complète de l'instance, configuration, logs), mais **son jeu d'actions reste volontairement limité**. Les capacités destructrices (apply_migration, revert, gestion utilisateurs, modification config) sont repoussées en v1.1+. En v1, admin peut :
- Voir tout ce que builder voit, plus les détails d'instance et de configuration
- Utiliser `create_record`, `update_record`, `call_endpoint` avec les mêmes guards que builder (sans limite de volume)
- Bénéficier d'audit logging complet

En v1, admin ne peut **pas** :
- Appliquer une migration
- Supprimer des données
- Modifier la configuration TrailBase
- Gérer les utilisateurs

### 10.4 Risques

| # | Risque | Impact | Mitigation |
|---|--------|--------|------------|
| R-1 | Surface TrailBase évolutive — nouvelle fonctionnalité peut casser l'introspection | Élevé | Veille technique, tests d'intégration, abstraction `BackendAdapter` |
| R-2 | Diversité des configs auth (OAuth, email/password, SSO) | Moyen | Commencer par email/password, étendre progressivement |
| R-3 | Exfiltration via lecture en read-only | Faible | RLS respectées, rédaction configurable, pas d'export en masse |
| R-4 | Endpoints custom difficilement classables par risque | Moyen | Défaut = `risky` ; l'admin peut configurer la classification par endpoint |
| R-5 | Concurrence d'un futur MCP officiel TrailBase | Moyen | Être suffisamment avancé pour rester crédible — ou être adopté comme officiel |

## 11. Dépendances Techniques

### 11.1 Stack

| Technologie | Usage |
|-------------|-------|
| Rust (stable) | Langage principal |
| `rmcp` | Protocole MCP |
| `reqwest` | Client HTTP |
| `clap` | CLI |
| `serde` / `serde_json` | Sérialisation |
| `tokio` | Runtime async |
| `thiserror` | Erreurs typées |

### 11.2 Architecture

Deux crates : `mcp-trailbase-core` (domaine, permissions, backend, modules métier, couche MCP) et `mcp-trailbase-cli` (point d'entrée, args, transport stdio). Transport stdio first ; HTTP streamable en v2. Voir `decisions.md` pour le détail des modules et dépendances.

## 12. Questions Ouvertes

| # | Question | Impact |
|---|----------|--------|
| Q-1 | Budgets de volume : les valeurs par défaut (§5.4) sont-elles acceptables ? | Configuration sécurité |
| Q-2 | Classification des endpoints : comment l'admin marque-t-il un endpoint comme safe/risky/critical ? | Précision du guard |
| Q-3 | Persistance mémoire des tokens : acceptable pour des sessions > 24h ? | UX vs sécurité |
| Q-4 | Format des politiques externes (hook) : YAML, script exécutable, appel HTTP ? | Architecture |
| Q-5 | Durée de validité des sessions (refresh_session) ? | UX |

> **Note :** Le support OAuth (login social, SSO) est explicitement hors scope v1. Réévalué en v1.1+ lorsque le transport HTTP et la gestion de session distante seront introduits.

## Assumptions Index

- **A-1** : Persistance des tokens sur disque repoussée en v1.1+.
- **A-2** : Mécanisme de rédaction de champs configurable par l'admin pour le mode read-only (format : glob de noms de colonnes dans la config du serveur).
- **A-3** : Budgets volume (§5.4) : valeurs initiales à valider par l'usage.
- **A-4** : Heuristique de risque migration basée sur des mots-clés SQL (DROP, ALTER → critical ; CREATE → safe).
- **A-5** : Classification par défaut des endpoints custom = `risky` (l'admin peut rétrograder en `safe` ou monter en `critical`).
- **A-6** : Performances (NFR-1, NFR-2) à valider par benchmark sur instance réelle avant release.
- **A-7** : Tokio comme runtime async (standard Rust, validé par l'écosystème MCP).
- **A-8** : RLS évaluée contre l'identité du compte service TrailBase configuré dans la connexion MCP. Pas d'impersonation d'utilisateur final en v1.
