# Deferred Work

This file tracks items deferred during code reviews for follow-up in later stories or maintenance.

---

## Deferred from: code review of 1-2-configuration-et-cli-du-serveur (2026-06-22)

- Champs sensibles incomplets api_key/oauth_token — Ces champs n'existent pas encore dans Config ; seront protégés à l'ajout
- Env vars vides ignorées silencieusement — Comportement intentionnel ; un warning pourrait être ajouté
- Magic number payload_limit_bytes — Style ; pourrait être extrait en constante nommée
- RecordId sans validation de format — Pré-existant Story 1.1
- Intention chars().count() mémoire — Pré-existant Story 1.1
- BackendError::Network source perdu — Pré-existant Story 1.1
- Noms env vars incohérents — Convention de nommage, pas bloquant
- Bornes budgétaires non validées — Pas dans la spec actuelle
- Tests multi-octets Intention manquants — Pré-existant Story 1.1

## Deferred from: code review of 1-3-client-http-trailbase-et-traduction-derreurs-backend (2026-06-22)

- Duplication validation URL entre config.rs et backend.rs — refactor à faire après stabilisation du code
- `host == "::1"` redondant avec `ip.is_loopback()` — inoffensif, nettoyage cosmétique
- Tests with_env_vars contamination parallèle dans config.rs — pré-existant, à adresser dans PR dédiée avec serial_test
- AC #4 du spec Story 1.3 à corriger : `request()` n'est pas `pub` — le code est correct, le spec surestime la visibilité

## Deferred from: code review of 1-4-repository-traits-et-frontieres-applicatives (2026-06-22)

- Pas de validation d'entrée aux frontières des traits — Les paramètres `&str` (table, id, name) acceptent des chaînes vides. La validation appartient à la couche service au-dessus des ports. Choix délibéré d'architecture hexagonale.
