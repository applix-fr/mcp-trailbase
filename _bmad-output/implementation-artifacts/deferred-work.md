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
