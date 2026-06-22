---
stepsCompleted: [1, 2, 3, 4, 5, 6]
status: complete
documents:
  prd:
    type: sharded
    path: prds/prd-mcp-trailbase-2026-06-21/prd.md
    supporting:
      - prds/prd-mcp-trailbase-2026-06-21/validation-report.md
      - prds/prd-mcp-trailbase-2026-06-21/decisions.md
      - prds/prd-mcp-trailbase-2026-06-21/.decision-log.md
  architecture:
    type: whole
    path: architecture.md
  epics:
    type: whole
    path: epics.md
  ux:
    type: sharded
    path: ux-designs/ux-mcp-trailbase-2026-06-21/
    files:
      - DESIGN.md
      - EXPERIENCE.md
  brief:
    type: sharded
    path: briefs/brief-mcp-trailbase-2026-06-21/brief.md
duplicates_found: false
missing_documents: []
---

# Implementation Readiness Assessment Report

**Date:** 2026-06-21
**Project:** mcp-trailbase

## PRD Analysis

### Functional Requirements

FR1: trailbase://instance — Expose les métadonnées de l'instance TrailBase (version, statut, capacités). Retourne une resource valide après connexion. Champs diffèrent selon le mode. Format JSON structuré avec `version`, `status`, `capabilities`.

FR2: trailbase://schema / trailbase://table/{name} — Expose le catalogue global des tables et leur structure détaillée. `trailbase://schema` liste toutes les tables accessibles par le mode. `trailbase://table/{name}` retourne colonnes, types et contraintes. Read-only : noms + types. Table inexistante → NotFound.

FR3: trailbase://capabilities — Expose les opérations autorisées par le mode courant. Retourne un tableau JSON de noms de tools disponibles. Un agent read-only ne voit pas les tools d'écriture.

FR4: Authentification (login, refresh_session, logout) — login email/password retourne un token session en mémoire. refresh_session prolonge la session. logout invalide le token. OAuth hors scope v1.

FR5: Lecture records (get_record, list_records) — Tous les modes. RLS respectée pour l'identité du compte service. Rédaction configurable en read-only. Pagination obligatoire. Table/ID inexistant → NotFound.

FR6: Écriture records (create_record, update_record) — Mode builder+ avec guards actifs. Read-only → Forbidden. Budget volume. Validation des types avant envoi. delete_record hors scope v1.

FR7: propose_migration — Builder génère un plan SQL de migration. Plan non exécuté — seulement retourné. Builder ne peut pas appliquer → Forbidden. Budget de propositions.

FR8: call_endpoint — Builder+ appelle un endpoint custom TrailBase. Classification de risque (safe/risky/critical). Endpoint critique → confirmation explicite. Read-only → Forbidden. Budget d'appels.

FR9: explore-instance — Prompt guidant l'agent dans la découverte d'une instance. S'adapte au mode courant. Synthèse exploitable par l'agent.

FR10: propose-change — Prompt structurant une proposition de changement. Sortie : 3 sections (Contexte >50 car., Changement proposé, Impact estimé >20 car.). Compatible avec l'entrée de propose_migration.

Total FRs: 10

### Non-Functional Requirements

NFR1: Temps de réponse — Opérations de lecture < 200ms sur instance locale. Mutations < 1s.

NFR2: Concurrence — Au moins 10 requêtes MCP simultanées sans dégradation mesurable (tokio async).

NFR3: Gestion d'erreurs — Toutes les erreurs typées au format MCP standard : Network, Auth, Forbidden, NotFound, Validation, BudgetExceeded, ConfirmationRejected, Internal.

NFR4: Résilience — Timeouts, retries limités (3 tentatives, backoff exponentiel), reconnexion transparente.

NFR5: Distribution — Binaire unique statically linked (Rust stable). Image Docker multi-arch (linux/amd64, linux/arm64). Zero dépendance runtime.

Total NFRs: 5

### Additional Requirements

**Security Constraints:**
- Modèle 4 couches : Policy (deny-by-default) → Guard (confirmation, budget, dry-run) → Audit (tracing stdout) → External Policy Hook (v1 design, v1.1+ actif)
- Aucun match sur AccessMode hors du module permissions/
- `_mode` systématique dans toute réponse tool/resource structurée
- Pas de SQL arbitraire exécutable
- Pas d'autonomie destructive

**Success Metrics:**
- SM-1: Time to first query < 5 min (download → config → first list_records)
- SM-2: 10 scénarios de référence, 8/10 réalisables sans sortir du MCP, 0 action destructive sans confirmation
- SM-3: Zéro mutation destructive non confirmée
- SM-4: Qualité d'inférence du schéma (5 questions benchmark)
- SM-5: > 100 GitHub stars dans les 3 mois (traction, pas critère d'acceptation)

**Out of Scope v1:** delete_record, subscribe/realtime, apply_migration/revert, user management, HTTP streamable transport, token disk persistence, OAuth

**Assumptions:** A-1 to A-8 documented (token persistence, column redaction, budgets, SQL heuristic risk, endpoint risk default, performance validation, tokio, RLS service account)

## Epic Coverage Validation

### Coverage Matrix

| FR # | PRD Requirement | Epic Coverage | Status |
|------|----------------|---------------|--------|
| FR1 | trailbase://instance | Epic 2 (Story 2.3) | ✓ Covered |
| FR2 | trailbase://schema / trailbase://table/{name} | Epic 2 (Story 2.4) | ✓ Covered |
| FR3 | trailbase://capabilities | Epic 2 (Story 2.5) | ✓ Covered |
| FR4 | Authentification (login, refresh, logout) | Epic 1 (Stories 1.6, 1.7) | ✓ Covered |
| FR5 | Lecture records (get_record, list_records) | Epic 2 (Story 2.6) | ✓ Covered |
| FR6 | Écriture records (create_record, update_record) | Epic 3 (Story 3.4) | ✓ Covered |
| FR7 | propose_migration | Epic 3 (Story 3.6) | ✓ Covered |
| FR8 | call_endpoint | Epic 3 (Story 3.5) | ✓ Covered |
| FR9 | explore-instance prompt | Epic 2 (Story 2.7) | ✓ Covered |
| FR10 | propose-change prompt | Epic 3 (Story 3.7) | ✓ Covered |

### Missing Requirements

Aucun FR manquant. Tous les 10 FRs du PRD sont couverts par les epics.

### Coverage Statistics

- Total PRD FRs: 10
- FRs covered in epics: 10
- Coverage percentage: 100%

## UX Alignment Assessment

### UX Document Status

**Found** — Sharded dans `ux-designs/ux-mcp-trailbase-2026-06-21/` :
- `DESIGN.md` — Design tokens pour le rendu terminal (couleurs, typographie, composants texte)
- `EXPERIENCE.md` — Experience spine complète (723 lignes) : patterns d'état, flows utilisateur, taxonomie d'erreurs

Les deux documents sont alignés avec le PRD et l'architecture. Note : `epics.md` contient encore une mention historique "Aucun document UX Design trouvé" — mettre à jour.

### UX ↔ PRD Alignment ✅

- Les 10 FRs sont tous reflétés dans la hiérarchie des primitives MCP
- Les 5 cas d'usage (CU-1 à CU-5) sont cartographiés en flows dédiés (Flow 1→5)
- Les 3 modes d'accès et leurs périmètres correspondent exactement au PRD
- Les budgets (§5.4 PRD) sont repris à l'identique
- La taxonomie d'erreurs (NFR-3) est détaillée avec patterns de message
- Les guards (confirmation, dry-run, budget) sont alignés avec le PRD §8.3

### UX ↔ Architecture Alignment ✅

- Architecture headless confirmée — pas de conflit UI, pas de composants frontend à supporter
- `_mode` systématique dans les réponses — présent dans les deux documents
- Gestion des tokens en mémoire uniquement — aligné avec A-1
- Hiérarchie de configuration (CLI > env > TOML) — alignée
- Timeouts, budgets, RLS — tous supportés par l'architecture 3 couches

## Epic Quality Review

### Epic Structure Validation

| Épic | User-Centric | Valeur Utilisateur | Indépendance |
|------|-------------|-------------------|--------------|
| Epic 1 — Fondation du Serveur et Authentification | ⚠️ Fondation technique | Permet à l'utilisateur de lancer le serveur et connecter un agent. Acceptable comme Epic 1 greenfield. | ✅ Autonome |
| Epic 2 — Exploration et Lecture (Read-Only) | ✅ Oui | L'agent explore instance, schéma et lit des données | ✅ Dépend d'Epic 1 (backward) |
| Epic 3 — Écriture, Endpoints et Évolution (Builder+) | ✅ Oui | L'agent crée/modifie des données, appelle endpoints, propose migrations | ✅ Dépend d'Epic 1+2 (backward) |

**Verdict :** Aucune dépendance forward. Epic 1 est technique mais constitue le socle nécessaire d'un projet greenfield — acceptable.

### Story Quality Assessment

**Sizing :** Toutes les 21 stories sont bien dimensionnées — aucune n'est trop large (pas d'« epic-sized stories »).

**Acceptance Criteria :**
- ✅ Testables, concrets (ex: `cargo build --workspace` compile, commandes CLI, codes d'erreur)
- ✅ Couvrent les cas d'erreur (NotFound, Forbidden, BudgetExceeded, validation)
- ✅ Scope in/out clairement défini pour chaque story
- ✅ Dépendances explicites entre stories
- ⚠️ Format liste (pas Given/When/Then BDD strict) — les ACs restent testables

### Dependency Analysis

**Within-Epic :** Toutes les dépendances sont backward (Story N utilise N-1, N-2...), aucune forward reference.

**Cross-Epic :**
- Epic 1 → aucune dépendance ✅
- Epic 2 → dépend d'Epic 1 (serveur + auth) ✅
- Epic 3 → dépend d'Epic 1 + 2 ✅

**Aucune violation de dépendance.**

### Special Implementation Checks

**Starter Template :** Custom Cargo workspace scaffold (pas de starter template existant pour MCP + BaaS Rust). Story 1.1 couvre le scaffold initial. ✅

**Greenfield :** Projet greenfield. CI/CD pipeline (GitHub Actions) mentionné dans l'architecture mais non couvert par une story explicite — gap mineur.

### Best Practices Compliance Checklist

- [x] Epic 1 délivre une valeur utilisateur (fondation nécessaire)
- [x] Epic 2 peut fonctionner avec Epic 1 uniquement
- [x] Epic 3 peut fonctionner avec Epic 1 + 2
- [x] Stories correctement dimensionnées (aucune trop large)
- [x] Aucune dépendance forward
- [x] ACs testables (format bullet points, pas BDD strict mais acceptables)
- [x] Traçabilité aux FRs maintenue (FR Coverage Map)

### Correctifs intégrés depuis la validation initiale

Plusieurs points soulevés dans les revues étaient déjà traités dans les documents `DESIGN.md` et `EXPERIENCE.md` :

| Sujet | Ancien constat | État actuel |
|-------|---------------|-------------|
| Secrets | Mot de passe en clair dans TOML | ✅ EXPERIENCE.md : "Passwords must NEVER be stored in config TOML" — env var ou fichier credentials dédié |
| Timeout confirmation | 60s hardcodé | ✅ `confirm_timeout_seconds` configurable dans `config.toml` (min 30s, max 300s) |
| `_mode` systématique | Pas toujours visible | ✅ Requis dans chaque réponse structurée (DESIGN.md + EXPERIENCE.md) |
| Design tokens | DESIGN.md vide/squelette | ✅ Tokens couleurs, typographie, composants textuels, règles plaintext documentés |
| Payload limits | Non définis | ✅ SQL 1MB, record data 256KB, endpoint params 256KB, credentials 4KB (EXPERIENCE.md) |
| Budgets atomiques | Race condition / perte après échec | ✅ Atomicité CAS, décrément après succès uniquement, max 10 pending (EXPERIENCE.md) |
| Rendu ANSI | Risque accessibilité | ✅ Serveur émet JSON brut, couleur jamais seul indicateur (DESIGN.md) |

### Issues Résiduelles

#### 🟠 Modéré — Classification SQL par heuristique de mots-clés

`propose_migration` utilise encore une heuristique DROP/ALTER/CREATE (epics.md Story 3.6). Pas de parsing par statements ou AST. Faux positifs/négatifs possibles.

**Recommandation :** Remplacer par un parsing SQL minimal (statement-level) avant la release d'Epic 3. Si conservé en v1, documenter explicitement les limites.

#### 🟠 Modéré — Attestation serveur des confirmations (client-trusté)

`confirm_action` repose sur la discipline du client MCP (EXPERIENCE.md le reconnaît). Pas d'attestation serveur en v1. Atténué par le fait que Claude Desktop, Opencode et Cursor implémentent tous une confirmation utilisateur explicite.

**Recommandation :** Documenter le risque. Envisager HMAC/nonce en v1.1.

#### 🟡 Mineur — Audit v1 : SPEC-v1.md en décalage

`SPEC-v1.md` §2.3 dit "no-op en v1, stdout/file en v1.1", alors qu'`architecture.md` et `epics.md` disent tracing stdout en v1.

**Recommandation :** Mettre à jour `SPEC-v1.md` §2.3 pour refléter la décision réelle.

#### 🟡 Mineur — Architecture : `decisions.md` en décalage

`decisions.md` décrit une structure plate (auth/, schema/, records/ sous src/), alors qu'`architecture.md` valide le modèle 3 couches (mcp/ → services/ → ports/).

**Recommandation :** Mettre à jour ou marquer `decisions.md` comme obsolète.

#### 🟡 Mineur — CI/CD non capturé en story

Workflows GitHub Actions documentés dans l'architecture mais pas dans les stories.

**Recommandation :** Ajouter à Story 1.1 ou story dédiée.

#### 🟡 Mineur — `epics.md` mentions historiques non alignées

`epics.md` contient "Aucun document UX Design trouvé" et "analyse heuristique du risque SQL" qui ne reflètent plus l'état réel.

**Recommandation :** Mettre à jour `epics.md`.

#### 🔵 Info — Expiration des confirmations

`expires_at` et `remaining_ms` ne sont pas exposés dans les réponses `confirmation_required`. `list_pending_confirmations` n'existe pas comme tool.

**Recommandation :** Ajout souhaitable pendant Epic 3 pour améliorer l'ergonomie agent.

## Summary and Recommendations

### Overall Readiness Status

**PRÊT POUR L'IMPLÉMENTATION** — sous réserve que les documents de référence alignés (`architecture.md`, `epics.md`, `DESIGN.md`, `EXPERIENCE.md`) soient considérés comme la baseline finale, et que les correctifs issus des revues de validation (secrets hors TOML, timeout configurable, `_mode` systématique, budgets atomiques, limites de payload, rendu plaintext accessible) soient bien reflétés dans les stories et critères d'acceptation.

### Issues Résiduelles par Sévérité

| Sévérité | Issues | Action requise |
|----------|--------|----------------|
| 🟠 Modéré | Classification SQL par heuristique mots-clés | Remplacer par parsing statement-level |
| 🟠 Modéré | Attestation serveur confirmations (client-trusté) | Documenter risque ; HMAC/nonce en v1.1 |
| 🟡 Mineur | Audit v1 : SPEC-v1.md en décalage (no-op vs tracing) | Mettre à jour `SPEC-v1.md` §2.3 |
| 🟡 Mineur | Architecture : `decisions.md` en décalage (plate vs 3 couches) | Mettre à jour ou marquer obsolète |
| 🟡 Mineur | CI/CD GitHub Actions non capturé en story | Ajouter à Story 1.1 |
| 🟡 Mineur | `epics.md` mentions historiques non alignées | Mettre à jour |
| 🔵 Info | `expires_at` / `remaining_ms` non exposés | Amélioration souhaitable Epic 3 |

### Recommandations

1. **🔵 Démarrer par Epic 1, Story 1.1** — Le scaffold workspace Cargo est le point d'entrée logique. Aucun blocage.
2. **🟡 Avant la Story 1.4 (Repository traits) :** vérifier que le modèle 3 couches (`mcp/ → services/ → ports/`) est le référentiel unique. Mettre à jour `decisions.md`.
3. **🟡 Avant les stories 3.4–3.6 (écriture) :** figer la stratégie d'audit v1 et la classification SQL. Ces deux points impacteront la conception des services/migrations.
4. **🟠 Avant la release d'Epic 3 :** Résoudre la classification SQL (statement-level) et documenter explicitement le risque d'attestation client-trustée.

### Final Note

Cette évaluation identifie **2 issues modérés** et **4 issues mineurs** après intégration des correctifs déjà présents dans les documents UX. Aucun blocage pour démarrer l'implémentation d'Epic 1. Les points modérés (classification SQL, attestation confirmations) doivent être résolus avant la release d'Epic 3, pas avant le premier `cargo build`.

### PRD Completeness Assessment

Le PRD est complet et détaillé :
- 10 FRs clairement numérotés avec conséquences testables
- 5 NFRs avec seuils mesurables
- Modèle de sécurité 4 couches documenté
- 5 success metrics, 5 risques avec mitigations
- Assumptions index et questions ouvertes
- Scope v1 et deferred clairement délimités
- Glossaire complet (20 termes)
