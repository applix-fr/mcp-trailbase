# Acceptance Auditor — Spec compliance review

**Target:** Story 1.2 — Configuration et CLI du serveur
**Role:** You are an Acceptance Auditor. Review this diff against the spec/story file and context docs. Check for: violations of acceptance criteria, deviations from spec intent, missing implementation of specified behavior, contradictions between spec constraints and actual code.

## Diff to review

(Voir `review-1-2-blind-hunter.md` pour le contenu complet de la diff.)

## Spec / Story file

Le fichier de story est à `_bmad-output/implementation-artifacts/1-2-configuration-et-cli-du-serveur.md`.

### Acceptance Criteria

1. **Parsing CLI** — Le binaire accepte `--mode read-only|builder|admin`, `--url <URL>`, `--transport stdio`, `--config <PATH>` et refuse toute valeur invalide avec un message explicite via clap
2. **Env vars** — Les variables d'environnement `MCP_TRAILBASE_MODE`, `MCP_TRAILBASE_URL`, `MCP_TRAILBASE_TRANSPORT` sont lues et fusionnées correctement
3. **Config TOML** — Un fichier TOML peut être chargé avec `--config <PATH>` et contient les mêmes champs (sauf credentials)
4. **Priorité de fusion** — CLI args > env vars > TOML > defaults — chaque source surcharge la précédente
5. **Defaults** — Les valeurs par défaut sont appliquées si une option non obligatoire n'est pas fournie
6. **Credentials interdits dans TOML** — `password` ne peut PAS être chargé depuis le fichier TOML ; une erreur de validation est levée si détecté
7. **Validation minimale** — `url` valide (http://localhost:* et http://127.0.0.1:* acceptés, https:// requis ailleurs), `mode` requis, `transport` = "stdio" pour v1
8. **Smoke test** — `cargo run -- --mode read-only --transport stdio --url http://localhost:4000` affiche une configuration résolue valide et exit 0
9. **Erreur claire** — Une URL non valide ou un mode manquant retourne une erreur de validation explicite avant tout démarrage
10. **Tests** — Des tests couvrent la fusion CLI / env / TOML, les cas d'erreur principaux, et l'interdiction des credentials dans TOML

### Key constraints from story details

- Priorité strictement décroissante : CLI args > env vars > TOML > defaults
- `password` ne peut PAS être chargé depuis le TOML (règle de sécurité)
- `#[serde(deny_unknown_fields)]` sur Config — champs inconnus dans TOML → erreur
- Transport stdio only pour v1
- URL locale (localhost, 127.0.0.1) : http accepté ; ailleurs : https requis
- Config::validate() vérifie les bornes numériques (confirmation_timeout_secs 30-300)
- Ne PAS exposer Config au format MCP (sauf debug)
- password jamais dans Config::default()
- Éviter unwrap() sur les options de config

## Output format

Produce a Markdown findings list. Each finding should have:
- **AC violated:** Which acceptance criterion or spec constraint
- **Title:** One-line descriptive title
- **Evidence:** From the diff — file, line, code snippet
- **Issue:** Description of the deviation
- **Severity:** Violation / Warning / Observation

---

## Findings

### Finding 1

- **AC violated:** AC #1 — Parsing CLI (« refuse toute valeur invalide avec un message explicite **via clap** »)
- **Title:** Validation différée au lieu de clap `value_parser` — le message d'erreur n'est pas formaté par clap
- **Evidence:**
  `crates/mcp-trailbase-cli/src/main.rs` lignes 11-28 :
  ```rust
  #[arg(long, value_name = "MODE")]
  mode: Option<String>,

  #[arg(long, value_name = "URL")]
  url: Option<String>,

  #[arg(long, value_name = "TRANSPORT")]
  transport: Option<String>,
  ```
  Aucun `value_parser` ni `possible_values` n'est configuré. La validation réelle se fait plus tard dans `Config::validate()` :
  ```rust
  // crates/mcp-trailbase-core/src/config.rs, validate()
  AccessMode::from_str(mode)
      .map_err(|_| ConfigError::InvalidMode { mode: mode.to_string() })?;
  ```
  L'erreur est affichée via `eprintln!("Config error: {e}")` dans `main.rs` — ce n'est pas un message formaté par clap.
- **Issue:** L'AC #1 exige explicitement que les valeurs invalides soient refusées « avec un message explicite **via clap** ». L'implémentation actuelle laisse clap accepter n'importe quelle chaîne (ex: `--mode super-admin`) et la validation est déportée après la fusion, avec un affichage manuel via `eprintln!`. Les messages d'erreur `ConfigError` sont informatifs mais ne suivent pas le formatage clap (sans le préfixe `error:` ni l'usage `--help`). De plus, l'option `--mode` n'affiche pas les valeurs possibles dans `--help`.
- **Severity:** Warning

### Finding 2

- **AC violated:** AC #1 — Parsing CLI, AC #5 — Defaults
- **Title:** Absence de `default_value = "stdio"` sur l'argument `--transport` (contrairement au spec)
- **Evidence:**
  `crates/mcp-trailbase-cli/src/main.rs` ligne 20 :
  ```rust
  #[arg(long, value_name = "TRANSPORT")]
  transport: Option<String>,
  ```
  Alors que le spec story (section 7, Main.rs) montre :
  ```rust
  #[arg(long, value_name = "TRANSPORT", default_value = "stdio")]
  ```
- **Issue:** La valeur par défaut est correctement appliquée via `Config::default()`, donc le comportement au runtime est identique (transport = "stdio"). Cependant, sans `default_value` dans la déclaration clap : (a) `--help` n'indique pas que "stdio" est la valeur par défaut, (b) `args.transport` reste `None` quand l'utilisateur ne passe pas `--transport`, ce qui est en fait **plus correct** sémantiquement (la priorité TOML/env peut fournir la valeur). L'absence de `default_value` est un choix d'implémentation défendable mais diverge du spec.
- **Severity:** Observation

### Finding 3

- **AC violated:** AC #8 — Smoke test, AC #10 — Tests
- **Title:** Aucun test d'intégration CLI automatisé pour le smoke test et les cas d'erreur
- **Evidence:**
  `crates/mcp-trailbase-cli/src/main.rs` — le module `#[cfg(test)]` ne contient qu'un seul test :
  ```rust
  #[cfg(test)]
  mod tests {
      /// Vérifie que le CLI peut importer et utiliser les types du core.
      #[test]
      fn test_can_import_core_types() { ... }
  }
  ```
  Aucun répertoire `tests/` n'existe dans le crate CLI ni dans le workspace. La spec story liste explicitement dans ses « Testing Requirements » :
  - `cargo run -- --mode read-only --transport stdio --url http://localhost:4000` → exit 0
  - `cargo run -- --mode invalid --url http://localhost:4000` → exit non-0
  - `cargo run -- --url http://localhost:4000` (sans mode) → exit non-0
  - `cargo run -- --config non-existent.toml` → exit non-0
- **Issue:** Bien que les tâches « Test d'intégration CLI » soient cochées dans la story (peut-être vérifiées manuellement), aucun test automatisé n'existe dans le code. Les AC #8 (smoke test garantissant exit 0) et #10 (tests couvrant les cas d'erreur) ne sont pas vérifiés par une suite de tests reproductible. Une régression pourrait casser ces comportements sans que `cargo test` ne la détecte.
- **Severity:** Warning

### Finding 4

- **AC violated:** AC #6 — Credentials interdits dans TOML, contrainte architecturale « Ne PAS exposer les secrets »
- **Title:** Le mot de passe est affiché en clair dans la sortie JSON de la config résolue
- **Evidence:**
  `crates/mcp-trailbase-core/src/config.rs` ligne 56 :
  ```rust
  #[serde(skip_serializing_if = "Option::is_none")]
  pub password: Option<String>,
  ```
  `crates/mcp-trailbase-cli/src/main.rs` ligne 70 :
  ```rust
  println!("{}", serde_json::to_string_pretty(&config)?);
  ```
  Le `skip_serializing_if` masque le champ quand `password` est `None`, mais **l'affiche en clair** dans stdout quand il est fourni.
- **Issue:** La story spécifie « Serialize avec `skip_serializing_if` ou impl Display qui masque le password » et « Les secrets (`password`) ne doivent jamais fuiter ». Actuellement, si l'utilisateur lance `mcp-trailbase --password s3cret`, le mot de passe apparaît en clair dans le JSON imprimé sur stdout. C'est un risque de fuite dans les logs du terminal, les pipes, ou les redirections. Il faudrait soit (a) masquer le password dans la sortie (`"password": "****"`), soit (b) ne pas inclure le password dans l'affichage de la config résolue, soit (c) utiliser un type d'affichage séparé (Display vs Serialize).
- **Severity:** Violation

### Finding 5

- **AC violated:** AC #1 — Parsing CLI
- **Title:** `--transport` accepte n'importe quelle valeur au niveau clap (pas de `value_parser`)
- **Evidence:**
  `crates/mcp-trailbase-cli/src/main.rs` lignes 19-21 :
  ```rust
  /// MCP transport (stdio for v1)
  #[arg(long, value_name = "TRANSPORT")]
  transport: Option<String>,
  ```
- **Issue:** Comme pour `--mode`, l'absence de `value_parser` (ex: `possible_values(["stdio"])`) signifie que clap accepte `--transport http` sans broncher. L'erreur n'est détectée qu'après la fusion complète dans `validate()`. L'utilisateur reçoit un message d'erreur différé au lieu d'un refus immédiat de clap. La spec story montrait `--transport stdio` comme seule valeur acceptée — ce serait mieux validé au niveau clap pour un retour utilisateur plus rapide.
- **Severity:** Observation

### Finding 6

- **AC violated:** AC #3 — Config TOML
- **Title:** `serde_json` dans la CLI est une dépendance transitive non déclarée explicitement (non-bloquant)
- **Evidence:**
  `crates/mcp-trailbase-cli/src/main.rs` ligne 70 :
  ```rust
  println!("{}", serde_json::to_string_pretty(&config)?);
  ```
  `crates/mcp-trailbase-cli/Cargo.toml` :
  ```toml
  [dependencies]
  mcp-trailbase-core = { path = "../mcp-trailbase-core" }
  serde_json = "1.0"
  ...
  ```
  OK, `serde_json` est bien déclaré. Ce n'est pas un problème finalement.
- **Issue:** Aucun problème — `serde_json` est correctement listé dans `Cargo.toml` du CLI. (Constat erroné lors de la relecture du diff — l'examen du fichier réel confirme sa présence.)
- **Severity:** N/A (rétracté)

### Finding 7

- **AC violated:** Contrainte « Éviter `unwrap()` sur les options de config »
- **Title:** `unwrap_or("")` dans `validate()` pour extraire le host de l'URL
- **Evidence:**
  `crates/mcp-trailbase-core/src/config.rs` ligne 173 :
  ```rust
  let host = parsed_url.host_str().unwrap_or("");
  ```
- **Issue:** `url::Url::parse` garantit qu'une URL valide a toujours un host après un parse réussi — donc `host_str()` ne retourne `None` que pour des cas très exotiques (URL sans host comme `"relative/path"`). Le `unwrap_or("")` est un fallback correct qui ne paniquera pas en pratique. Cependant, l'esprit de la contrainte « éviter unwrap() sur les options de config » est respecté ici car c'est un `unwrap_or` avec fallback sûr, pas un `unwrap()` nu. Pas de violation réelle.
- **Severity:** Observation (mineur)

### Finding 8

- **AC violated:** Aucune — conformité
- **Title:** Le mode est validé via `AccessMode::from_str` (correction par rapport au diff de la Blind Hunter)
- **Evidence:**
  `crates/mcp-trailbase-core/src/config.rs` lignes 159-163 :
  ```rust
  AccessMode::from_str(mode)
      .map_err(|_| ConfigError::InvalidMode {
          mode: mode.to_string(),
      })?;
  ```
- **Issue:** Le diff présenté dans la Blind Hunter montrait `let _ = mode;` (validation du mode stubée), mais le code réel implémente correctement la validation via `AccessMode::from_str`. La divergence indique que la review Blind Hunter a été faite sur une version intermédiaire du code. Le code final est correct sur ce point.
- **Severity:** N/A (conforme)

### Finding 9

- **AC violated:** AC #4 — Priorité de fusion
- **Title:** L'ordre de fusion dans `main.rs` est correct (defaults ← TOML ← env ← CLI)
- **Evidence:**
  `crates/mcp-trailbase-cli/src/main.rs` lignes 33-60 :
  ```rust
  let mut config = Config::default();           // defaults (priorité la plus basse)
  // ...
  config = config.merge(toml_cfg);              // TOML
  // ...
  config = config.merge(env_cfg);               // env vars
  // ...
  // CLI args (assignations explicites)          // CLI (priorité la plus haute)
  ```
- **Issue:** L'implémentation de la fusion respecte strictement la priorité décroissante spécifiée. La méthode `Config::merge(self, higher: Self)` est correcte : elle prend les valeurs de `higher` (source prioritaire) et comble les trous avec `self` (source moins prioritaire). L'enchaînement dans `main.rs` suit l'ordre inverse attendu. Aucun problème.
- **Severity:** N/A (conforme)

### Finding 10

- **AC violated:** AC #7 — Validation minimale
- **Title:** `confirmation_timeout_secs` validé dans les bornes 30-300 — conforme
- **Evidence:**
  `crates/mcp-trailbase-core/src/config.rs` lignes 188-193 :
  ```rust
  if let Some(timeout) = self.confirmation_timeout_secs {
      if !(30..=300).contains(&timeout) {
          return Err(ConfigError::Validation(format!(
              "confirmation_timeout_secs must be between 30 and 300, got {timeout}"
          )));
      }
  }
  ```
- **Issue:** La validation est correcte et exhaustive. Les tests `test_validate_confirmation_timeout_bounds` couvrent les trois cas (trop bas, trop haut, dans les bornes). Conforme à la contrainte « Config::validate() vérifie les bornes numériques (confirmation_timeout_secs 30-300) ».
- **Severity:** N/A (conforme)

### Finding 11

- **AC violated:** AC #6 — Credentials interdits dans TOML
- **Title:** Double lecture de `MCP_TRAILBASE_PASSWORD` — via clap ET via `Config::from_env()`
- **Evidence:**
  `crates/mcp-trailbase-cli/src/main.rs` ligne 25 :
  ```rust
  #[arg(long, value_name = "PASSWORD", env = "MCP_TRAILBASE_PASSWORD")]
  password: Option<String>,
  ```
  `crates/mcp-trailbase-core/src/config.rs` ligne 88 :
  ```rust
  password: env_var("MCP_TRAILBASE_PASSWORD"),
  ```
- **Issue:** La variable d'environnement `MCP_TRAILBASE_PASSWORD` est lue deux fois : une fois par clap (dans `args.password`) et une fois par `Config::from_env()`. Le résultat est correct car la valeur CLI (via clap) écrase la valeur env (via `from_env()`) dans la fusion finale. Mais la redondance est source de confusion : quel mécanisme est le « propriétaire » de cette variable ? La réponse est que la valeur de `args.password` (provenant de clap) finit par primer — mais la même valeur transite aussi par `env_cfg.password`. Aucun bug fonctionnel, mais la conception aurait gagné à ne lire la variable qu'à un seul endroit (soit clap, soit `from_env()`).
- **Severity:** Observation

### Finding 12

- **AC violated:** Aucune — constat positif
- **Title:** Couverture de tests unitaires exhaustive dans config.rs
- **Evidence:**
  `crates/mcp-trailbase-core/src/config.rs`, module `#[cfg(test)]` contient les tests suivants :
  - Merge : 4 tests (priorité, complément, None, indépendance)
  - Default values : 1 test (tous les champs)
  - Validation : 11 tests (config valide, mode manquant, URL manquante, mode invalide, http local, 127.0.0.1, non-local https requis, non-local https ok, URL invalide, transport uniquement stdio, bornes confirmation_timeout)
  - TOML source validation : 2 tests (password rejeté, password absent accepté)
  - from_env : 8 tests (mode, url, password, var undefined, var vide, var numérique, var numérique invalide, redact_columns)
  - from_toml : 4 tests (fichier inexistant, TOML invalide, config partielle valide, champ inconnu rejeté)
  - Fusion complète : 1 test (chaîne de priorité complète)
- **Issue:** La couverture de tests unitaires est exhaustive et conforme à l'AC #10. Les cas nominaux, les cas d'erreur, les chemins limites sont tous couverts. Aucune lacune dans les tests unitaires de `config.rs`. Le seul point manquant est l'absence de tests d'intégration CLI (voir Finding 3).
- **Severity:** N/A (conforme — positif)

---

## Summary

| Severité | Nombre |
|----------|--------|
| Violation | 1 |
| Warning | 2 |
| Observation | 4 |
| Conforme | 5 |

### Violations

1. **(Finding 4)** Le mot de passe est affiché en clair dans la sortie JSON de la config résolue (`serde_json::to_string_pretty(&config)?`). La contrainte de non-fuite des secrets n'est pas respectée.

### Warnings

1. **(Finding 1)** AC #1 non satisfaite : les valeurs invalides (`--mode`, `--transport`) ne sont pas refusées « via clap » avec un message formaté par clap. La validation est déportée après fusion.
2. **(Finding 3)** AC #8 et #10 partiellement non satisfaites : aucun test d'intégration CLI automatisé ne vérifie le smoke test (exit 0) ni les cas d'erreur (exit non-0).

### Observations

1. **(Finding 2)** `default_value = "stdio"` omis sur `--transport` dans la déclaration clap. Comportement runtime identique mais `--help` n'affiche pas la valeur par défaut.
2. **(Finding 5)** `--transport` n'a pas de `value_parser` clap. L'erreur est détectée mais différée.
3. **(Finding 7)** `unwrap_or("")` sur `host_str()` dans validate() — acceptable mais style discutable.
4. **(Finding 11)** Double lecture de `MCP_TRAILBASE_PASSWORD` (clap + `from_env()`). Correct mais redondant.
