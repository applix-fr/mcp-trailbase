# Edge Case Hunter — Analyse exhaustive des chemins limites

**Cible :** Story 1.2 — Configuration et CLI du serveur
**Rôle :** Edge Case Hunter. Parcours chaque branche et condition limite.
Examine le code source actuel et signale uniquement les chemins non gérés,
les cas d'angle, les états inattendus qui pourraient causer des bugs.

---

## Résumé

| Sévérité | Nombre |
|----------|--------|
| Critical | 1 |
| Major    | 5 |
| Minor    | 7 |
| Nitpick  | 7 |
| **Total**| **20** |

---

## Critical

### C-1. Le mot de passe est sérialisé en clair dans la sortie JSON de `main()`

- **Path :** `crates/mcp-trailbase-cli/src/main.rs` (l. 78–79), `crates/mcp-trailbase-core/src/config.rs` (l. 20–22)
- **Condition :** Le champ `password` est `Some("…")` (fourni via `--password` ou `MCP_TRAILBASE_PASSWORD`).
- **Comportement attendu :** Le mot de passe ne doit jamais apparaître dans stdout (ni dans des logs, ni dans la sortie de débogage).
- **Comportement observé :**
  ```rust
  // main.rs
  println!("{}", serde_json::to_string_pretty(&config)?);
  ```
  ```rust
  // config.rs
  #[serde(skip_serializing_if = "Option::is_none")]
  pub password: Option<String>,
  ```
  `skip_serializing_if = "Option::is_none"` ne masque le champ que s'il est `None`. Si le mot de passe est fourni, il est imprimé textuellement dans stdout. Exemple concret :
  ```json
  {
    "mode": "admin",
    "url": "https://example.com",
    "transport": "stdio",
    "password": "s3cret!"  // ← fuite !
  }
  ```
- **Recommandation :** Remplacer `skip_serializing_if` par `#[serde(skip_serializing)]` sur le champ `password`, OU ajouter un filtre explicite dans `main()` avant la sérialisation qui met `config.password = None`. Ne jamais sérialiser un secret vers une sortie non protégée.
- **Sévérité : Critical**

---

## Major

### M-1. Les adresses IPv6 loopback (`::1`, `[::1]`) ne sont pas reconnues comme locales → HTTPS forcé à tort

- **Path :** `crates/mcp-trailbase-core/src/config.rs` (l. 162–163)
- **Condition :** L'utilisateur configure `url = "http://[::1]:4000"` (ou toute variante IPv6).
- **Comportement attendu :** `::1` est l'équivalent IPv6 de `127.0.0.1`. La connexion HTTP doit être acceptée.
- **Comportement observé :**
  ```rust
  let host = parsed_url.host_str().unwrap_or("");
  let is_local = host == "localhost" || host == "127.0.0.1";
  if !is_local && parsed_url.scheme() != "https" {
      return Err(ConfigError::InvalidUrl { … });
  }
  ```
  Avec `http://[::1]:4000`, `host_str()` retourne `"::1"` (sans crochets). Il n'est pas dans la liste → erreur `"HTTPS is required for non-local URLs"`.
- **Recommandation :** Ajouter `host == "::1"` et/ou utiliser `std::net::IpAddr::from_str` pour détecter toute adresse loopback (IPv4 + IPv6). Exemple :
  ```rust
  let is_local = host == "localhost"
      || host == "127.0.0.1"
      || host == "::1"
      || host.parse::<std::net::IpAddr>().map_or(false, |ip| ip.is_loopback());
  ```
- **Sévérité : Major**

### M-2. `PolicyError::MaxPendingConfirmations` mappé à `McpError::BudgetExceeded` — perte sémantique

- **Path :** `crates/mcp-trailbase-core/src/error.rs` (l. 103–114)
- **Condition :** Le système de permissions atteint le nombre maximum de confirmations en attente.
- **Comportement attendu :** Le client MCP reçoit une erreur distincte pour « trop de confirmations en attente » afin qu'il puisse adapter son comportement (attendre, annuler une confirmation pendante).
- **Comportement observé :**
  ```rust
  PolicyError::MaxPendingConfirmations(msg) => McpError::BudgetExceeded(msg),
  ```
  L'erreur est traduite en `BudgetExceeded`, ce qui signifie « vous avez dépassé votre quota d'appels ». Les deux concepts sont orthogonaux : on peut avoir 0 appels effectués et 10 confirmations en attente. Le client ne peut pas distinguer la cause réelle.
- **Recommandation :** Ajouter un variant `McpError::MaxPendingConfirmations` (ou `TooManyPending`). S'il n'y a pas de code d'erreur MCP standard, utiliser `McpError::Internal` avec un message descriptif plutôt que `BudgetExceeded` qui est trompeur.
- **Sévérité : Major**

### M-3. `retry_backoff_base_ms = 0` peut causer une division par zéro

- **Path :** `crates/mcp-trailbase-core/src/config.rs` (l. 169–192, fonction `validate`)
- **Condition :** L'utilisateur configure `retry_backoff_base_ms = 0` (via TOML, env var ou CLI).
- **Comportement attendu :** La validation rejette la valeur 0 avec un message explicite, ou l'implémentation du backoff gère `base = 0` sans paniquer.
- **Comportement observé :** Aucune validation de borne sur `retry_backoff_base_ms`. La valeur `0` passe la validation. Si le code de retry (implémenté dans une story ultérieure) fait une division par `base`, cela provoquera une panique à l'exécution.
- **Recommandation :** Ajouter une validation explicite dans `validate()` :
  ```rust
  if let Some(base) = self.retry_backoff_base_ms {
      if base == 0 {
          return Err(ConfigError::Validation(
              "retry_backoff_base_ms must be > 0".to_string()
          ));
      }
  }
  ```
- **Sévérité : Major**

### M-4. `http_timeout_secs = 0` rend toutes les connexions HTTP immédiatement impossibles

- **Path :** `crates/mcp-trailbase-core/src/config.rs` (l. 169–192, fonction `validate`)
- **Condition :** L'utilisateur configure `http_timeout_secs = 0` (volontairement ou par accident).
- **Comportement attendu :** La valeur est rejetée ou un minimum raisonnable (ex: 1 seconde) est appliqué.
- **Comportement observé :** `0` passe la validation. Un timeout HTTP de 0 seconde signifie que chaque requête expire instantanément. Le serveur devient totalement inutilisable avec une erreur peu claire (timeout).
- **Recommandation :** Ajouter une validation :
  ```rust
  if let Some(timeout) = self.http_timeout_secs {
      if timeout < 1 {
          return Err(ConfigError::Validation(
              "http_timeout_secs must be >= 1".to_string()
          ));
      }
  }
  ```
- **Sévérité : Major**

### M-5. La variable d'environnement `MCP_TRAILBASE_PASSWORD` est lue deux fois

- **Path :** `crates/mcp-trailbase-cli/src/main.rs` (l. 23–24, 47–51)
- **Condition :** `MCP_TRAILBASE_PASSWORD` est définie dans l'environnement ET l'utilisateur ne passe pas `--password` en CLI.
- **Comportement attendu :** La variable d'environnement n'est lue qu'une seule fois, idéalement par `Config::from_env()` (pour respecter la chaîne de priorité documentée).
- **Comportement observé :** La variable est lue *deux fois* :
  1. Par clap : `#[arg(long, env = "MCP_TRAILBASE_PASSWORD")]` remplit `args.password` depuis l'env var automatiquement.
  2. Par `Config::from_env()` qui lit aussi `MCP_TRAILBASE_PASSWORD`.
  
  La chaîne de fusion : `defaults ← TOML ← env_cfg ← CLI`. Puisque `args.password` (rempli par clap via l'env var) écrase `env_cfg.password` dans l'étape 4, la valeur de `from_env()` est redondante. Ce n'est pas une fuite ni un bug fonctionnel, mais :
  - Si l'utilisateur passe `--password` explicite, clap utilise la valeur CLI (correct). Mais l'étape `from_env()` lit quand même l'env var en parallèle, créant une valeur qui sera écrasée — gaspillage.
  - Si l'utilisateur *croit* que l'ordre de priorité est `CLI > env > TOML` (documenté), le fait que clap pré-remplisse `--password` depuis l'env var brouille la distinction.
- **Recommandation :** Retirer `env = "MCP_TRAILBASE_PASSWORD"` de l'attribut clap. Laisser `Config::from_env()` être l'unique source env. Ou, mieux, retirer `password` de `Config::from_env()` et le laisser géré uniquement par clap. Une seule source de vérité.
- **Sévérité : Major**

---

## Minor

### m-1. `MCP_TRAILBASE_REDACT_COLUMNS=email,,phone` produit des entrées vides

- **Path :** `crates/mcp-trailbase-core/src/config.rs` (l. 122–124)
- **Condition :** La variable contient deux virgules consécutives, ou une virgule en début/fin.
- **Comportement attendu :** Les entrées vides sont filtrées.
- **Comportement observé :**
  ```rust
  redact_columns: env_var("MCP_TRAILBASE_REDACT_COLUMNS")
      .map(|s| s.split(',').map(|c| c.trim().to_string()).collect()),
  ```
  `"email,,phone"` → `["email", "", "phone"]`. La chaîne vide pourrait être interprétée comme un pattern glob valide par la bibliothèque de matching, avec un comportement potentiellement inattendu.
- **Recommandation :** Filtrer les entrées vides avec `.filter(|c| !c.is_empty())` après le trim.
- **Sévérité : Minor**

### m-2. Les valeurs numériques invalides dans les variables d'environnement sont ignorées silencieusement

- **Path :** `crates/mcp-trailbase-core/src/config.rs` (l. 99–118)
- **Condition :** L'utilisateur définit `MCP_TRAILBASE_HTTP_TIMEOUT=abc` (valeur non numérique).
- **Comportement attendu :** Un avertissement est émis, ou la valeur est rejetée avec un message d'erreur clair.
- **Comportement observé :**
  ```rust
  http_timeout_secs: env_var("MCP_TRAILBASE_HTTP_TIMEOUT")
      .and_then(|s| s.parse().ok()),   // ← `.ok()` ignore l'erreur
  ```
  Retourne `None` silencieusement et la valeur par défaut (30s) est utilisée. L'utilisateur ne sait pas que sa configuration est ignorée.
- **Recommandation :** Envisager de loguer un avertissement via `tracing::warn!` quand un parse échoue, ou retourner une `Result<Self, ConfigError>` depuis `from_env()`.
- **Sévérité : Minor**

### m-3. `RecordId` accepte n'importe quelle chaîne non vide — aucun format ni limite de taille

- **Path :** `crates/mcp-trailbase-core/src/domain.rs` (l. 183–189)
- **Condition :** Un `RecordId` est créé avec une chaîne très longue (ex: 10 Mo), ou avec des caractères spéciaux (sauts de ligne, `/`, `..`, `null byte`).
- **Comportement attendu :** Le type valide le format attendu (UUID, limite de taille, caractères sûrs pour les URL/requêtes SQL).
- **Comportement observé :**
  ```rust
  impl RecordId {
      pub fn new(id: impl Into<String>) -> Result<Self, ParseRecordIdError> {
          let s = id.into();
          if s.is_empty() {
              Err(ParseRecordIdError { reason: "record ID cannot be empty".to_string() })
          } else {
              Ok(RecordId(s))
          }
      }
  }
  ```
  Aucune limite de taille, aucun filtre de caractères. Un ID de 100 Mo passerait la validation, consommant de la mémoire et pouvant causer des problèmes dans les requêtes HTTP/DB. Des caractères comme `../` pourraient causer des chemin traversals ou des injections SQL si l'ID est interpolé dans une chaîne.
- **Recommandation :** Ajouter une limite de taille (ex: 256 ou 512 octets) et, optionnellement, valider le format UUID si TrailBase utilise des UUID comme clés primaires.
- **Sévérité : Minor**

### m-4. `Intention` utilise `chars().count()` pour la limite — jusqu'à 4× la mémoire attendue

- **Path :** `crates/mcp-trailbase-core/src/domain.rs` (l. 129–131)
- **Condition :** L'intention contient 1024 caractères Unicode multi-octets (ex: emojis, CJK).
- **Comportement attendu :** Si la limite est de 1024 *caractères*, la mémoire sous-jacente peut atteindre ~4 Ko pour des caractères de 4 octets. C'est acceptable. Mais un système aval attendant une limite de 1024 *octets* pourrait allouer des buffers trop petits.
- **Comportement observé :**
  ```rust
  } else if trimmed.chars().count() > 1024 {
  ```
  Le code est correct dans son propre cadre (limite intentionnelle en caractères, pas en octets). Cependant, c'est un edge case car :
  - TrailBase ou MCP pourraient avoir des limites en octets en aval.
  - `1024` caractères × 4 octets = 4096 octets + overhead String = ~4 Ko par intention.
  - En batch, 100 intentions = 400 Ko juste pour les textes d'intention.
- **Recommandation :** Soit documenter clairement que la limite est en caractères Unicode (pas en octets), soit ajouter une limite secondaire en octets (ex: 4096). Ajouter un test explicite avec des caractères multi-octets à la limite.
- **Sévérité : Minor**

### m-5. `BackendError::Network` ne préserve pas l'erreur source

- **Path :** `crates/mcp-trailbase-core/src/error.rs` (l. 14–15)
- **Condition :** Une erreur réseau survient.
- **Comportement attendu :** L'erreur source (ex: `reqwest::Error`) devrait être accessible pour un diagnostic précis (DNS failure, connection refused, TLS handshake, timeout).
- **Comportement observé :**
  ```rust
  #[error("Network error: {0}")]
  Network(String),
  ```
  Seul un message est conservé. La cause racine est perdue. Impossible de distinguer un timeout d'une résolution DNS échouée sans analyser le texte du message.
- **Recommandation :** Utiliser `#[source]` pour chaîner l'erreur source :
  ```rust
  #[error("Network error: {message}")]
  Network {
      message: String,
      #[source]
      source: Option<Box<dyn std::error::Error + Send + Sync>>,
  },
  ```
  (Ou a minima, inclure le type d'erreur dans le message.)
- **Sévérité : Minor**

### m-6. Le `Debug` de `Config` expose le mot de passe en clair

- **Path :** `crates/mcp-trailbase-core/src/config.rs` (l. 6)
- **Condition :** `Config` est loggué via `tracing::debug!` (ou `{:?}`) pendant l'exécution.
- **Comportement attendu :** Le mot de passe ne doit pas apparaître dans les logs de débogage.
- **Comportement observé :** `#[derive(Debug)]` sur `Config` affiche tous les champs, y compris `password`. Si un développeur ajoute un log (`tracing::debug!("config = {:?}", config)`) ou si une erreur encapsule la config, le secret fuit dans les logs.
- **Recommandation :** Implémenter `Debug` manuellement en remplaçant le champ `password` par `"****"` :
  ```rust
  impl fmt::Debug for Config {
      fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
          f.debug_struct("Config")
              .field("mode", &self.mode)
              .field("url", &self.url)
              .field("transport", &self.transport)
              // … tous les autres champs …
              .field("password", &"****")
              .finish()
      }
  }
  ```
- **Sévérité : Minor**

### m-7. Noms des variables d'environnement : suffixes incohérents par rapport aux noms de champs

- **Path :** `crates/mcp-trailbase-core/src/config.rs` (l. 99–124)
- **Condition :** L'utilisateur cherche la variable d'environnement correspondant à un champ de config.
- **Comportement attendu :** Le nom de la variable d'environnement reflète le nom du champ pour faciliter la découverte.
- **Comportement observé :** Plusieurs variables d'environnement omettent le suffixe unitaire présent dans le champ struct :

  | Champ struct | Env var | Différence |
  |---|---|--:|
  | `schema_cache_ttl_secs` | `MCP_TRAILBASE_SCHEMA_CACHE_TTL` | manque `_SECS` |
  | `budget_creates_per_session` | `MCP_TRAILBASE_BUDGET_CREATES` | manque `_PER_SESSION` |
  | `budget_endpoint_calls_per_session` | `MCP_TRAILBASE_BUDGET_ENDPOINT_CALLS` | manque `_PER_SESSION` |
  | `confirmation_timeout_secs` | `MCP_TRAILBASE_CONFIRMATION_TIMEOUT` | manque `_SECS` |
  | `retry_backoff_base_ms` | `MCP_TRAILBASE_RETRY_BACKOFF_BASE` | manque `_MS` |
  | `http_timeout_secs` | `MCP_TRAILBASE_HTTP_TIMEOUT` | manque `_SECS` |
  | `payload_limit_bytes` | `MCP_TRAILBASE_PAYLOAD_LIMIT` | manque `_BYTES` |

  L'intention (« noms plus courts pour les env vars ») est défendable, mais :
  - `MCP_TRAILBASE_TRANSPORT` correspond exactement à `transport` (cohérent).
  - `MCP_TRAILBASE_MODE` correspond à `mode` (cohérent).
  - Les noms tronqués ne sont pas documentés dans `config.example.toml`.
- **Recommandation :** Soit aligner les noms d'env vars sur les noms de champs, soit documenter le mapping complet dans `config.example.toml` (ex: `# Env: MCP_TRAILBASE_CONFIRMATION_TIMEOUT`).
- **Sévérité : Minor**

---

## Nitpick

### N-1. `0.0.0.0` n'est pas reconnu comme adresse locale

- **Path :** `crates/mcp-trailbase-core/src/config.rs` (l. 162)
- **Condition :** `url = "http://0.0.0.0:4000"`
- **Détail :** `0.0.0.0` est une adresse « any » qui écoute sur toutes les interfaces. Dans un contexte de développement local, elle est souvent utilisée. Elle n'est pas `127.0.0.1` ni `localhost`, donc la règle HTTPS s'applique. C'est probablement correct (0.0.0.0 n'est pas strictement localhost), mais pourrait surprendre en dev.
- **Recommandation :** Aucune action nécessaire. Documenter dans l'exemple que `0.0.0.0` n'est pas considéré comme local.
- **Sévérité : Nitpick**

### N-2. La validation du transport ne trim pas les espaces : `"stdio "` est rejeté

- **Path :** `crates/mcp-trailbase-core/src/config.rs` (l. 167)
- **Condition :** `transport = "stdio "` (espace final, possible dans un TOML non attentif).
- **Comportement :** Le match `Some("stdio")` ne correspond pas. Erreur `"Invalid transport 'stdio '..."`. L'utilisateur pourrait ne pas voir l'espace.
- **Recommandation :** Trimmer la valeur avant validation, ou inclure un indice dans le message d'erreur.
- **Sévérité : Nitpick**

### N-3. `config.example.toml` ne documente pas les noms des variables d'environnement

- **Path :** `config.example.toml`
- **Condition :** L'utilisateur lit l'exemple et veut utiliser une variable d'environnement.
- **Détail :** Le fichier de configuration commente les équivalents CLI mais pas les noms des variables d'env. L'utilisateur doit deviner ou lire le code source.
- **Recommandation :** Ajouter pour chaque champ : `# Env equivalent: MCP_TRAILBASE_…` (comme partiellement fait pour `mode` et `url` mais pas pour les champs optionnels).
- **Sévérité : Nitpick**

### N-4. `--password ""` (chaîne vide) passe à travers sans être filtrée

- **Path :** `crates/mcp-trailbase-cli/src/main.rs` (l. 57)
- **Condition :** `mcp-trailbase --password ""`
- **Détail :** L'assignation `config.password = Some(password)` stocke une chaîne vide. Aucune validation ultérieure ne rejette un mot de passe vide. La fonction `env_var` filtre les chaînes vides, mais le CLI ne le fait pas.
- **Recommandation :** Ajouter un filtre : `if !password.is_empty() { config.password = Some(password); }` ou valider dans `validate()`.
- **Sévérité : Nitpick**

### N-5. `redact_columns = []` (tableau vide en TOML) vs `None` — sémantique ambiguë

- **Path :** `crates/mcp-trailbase-core/src/config.rs` (l. 127)
- **Condition :** `redact_columns = []` dans le fichier TOML.
- **Détail :** Un tableau vide donne `Some(vec![])` tandis qu'une absence donne `None`. Les deux seront probablement traités de la même façon par le code aval (aucune colonne à rédiger), mais ils pourraient être distingués accidentellement par un `if let Some(cols) = … if cols.is_empty()`.
- **Recommandation :** Normaliser dans `validate()` : si `Some(v)` et `v.is_empty()`, remplacer par `None`.
- **Sévérité : Nitpick**

### N-6. Aucune borne minimale sur les champs budgétaires et `payload_limit_bytes`

- **Path :** `crates/mcp-trailbase-core/src/config.rs` (l. 169–192)
- **Condition :** `budget_creates_per_session = 0`, `payload_limit_bytes = 0`, `schema_cache_ttl_secs = 0`.
- **Détail :** Ces valeurs sont syntaxiquement valides mais sémantiquement douteuses :
  - `budget_creates_per_session = 0` : aucune création possible (peut-être voulu en read-only, mais incohérent avec le mode builder/admin).
  - `payload_limit_bytes = 0` : aucune donnée record ne peut être lue/écrite.
  - `schema_cache_ttl_secs = 0` : le cache est invalidé immédiatement → re-fetch à chaque requête.
- **Recommandation :** Ajouter des warnings ou des rejets pour les valeurs extrêmes. Au minimum pour `payload_limit_bytes` qui devrait avoir une borne inférieure (ex: 1024).
- **Sévérité : Nitpick**

### N-7. Aucun test pour `Intention` avec des caractères multi-octets exactement à la limite

- **Path :** `crates/mcp-trailbase-core/src/domain.rs` (test `test_intention_new_boundary_1024`)
- **Condition :** 1024 caractères multi-octets (ex: 1024 emojis `🔥` de 4 octets chacun).
- **Détail :** Le test existant utilise `"界".repeat(1024)` (caractère CJK, 3 octets). Un test avec des caractères de 4 octets (ex: emoji) ou avec un mélange de 1-4 octets serait plus robuste pour valider que `chars().count()` fonctionne correctement avec tous les plans Unicode.
- **Recommandation :** Ajouter un cas de test avec 1024 emojis (U+1F525) et un cas avec 512 émojis + 512 caractères ASCII.
- **Sévérité : Nitpick**

---

## Analyse des branches de validation (`validate()`)

| Branche | Condition | Gérée ? | Edge case |
|---------|-----------|---------|-----------|
| `mode` manquant | `self.mode.is_none()` | ✅ | — |
| `url` manquant | `self.url.is_none()` | ✅ | — |
| `mode` invalide | `AccessMode::from_str` échoue | ✅ | — |
| `url` syntaxe invalide | `Url::parse` échoue | ✅ | — |
| URL non-local en HTTP | `!is_local && scheme != "https"` | ⚠️ | IPv6 `::1` non détecté (⚠️ M-1) |
| URL locale en HTTP | `is_local && scheme == "http"` | ✅ | — |
| `transport` invalide | `Some(t)` où `t != "stdio"` | ✅ | — |
| `transport == None` | Passe `None => {}` | ✅ | Le défaut `"stdio"` sera appliqué |
| `confirmation_timeout_secs` hors bornes | `<$30` ou `>$300` | ✅ | — |
| `retry_attempts = 0` | Validation absente | ❌ | Pas de borne inférieure |
| `retry_backoff_base_ms = 0` | Validation absente | ❌ | (⚠️ M-3) |
| `http_timeout_secs = 0` | Validation absente | ❌ | (⚠️ M-4) |
| `payload_limit_bytes = 0` | Validation absente | ❌ | (📌 N-6) |

---

## Analyse des chaînes de priorité et fusion

### Chaîne de fusion dans `main.rs`

```
defaults (priorité la plus basse)
  ← TOML (--config)
    ← Env vars (MCP_TRAILBASE_*)
      ← CLI args (--mode, --url, etc.) (priorité la plus haute)
```

### Edge cases dans `merge()`

| Scénario | Résultat | Correct ? |
|----------|----------|-----------|
| TOML + env définissent le même champ | env gagne | ✅ |
| CLI + env définissent le même champ | CLI gagne | ✅ |
| TOML a `password` | Rejeté par `validate_toml_source()` | ✅ |
| `MCP_TRAILBASE_PASSWORD` définie + `--password` en CLI | CLI gagne | ⚠️ Double-lecture (⚠️ M-5) |
| `password` dans TOML + mode/url dans env | Rejeté avant la fusion TOML | ⚠️ Correct mais frustrant (le TOML ne contient que le password, le reste viendrait d'ailleurs) |
| `transport = None` dans TOML (non spécifié) | Default `"stdio"` conservé | ✅ |
| `redact_columns` dans TOML + env | env gagne | ✅ |
| Tous les champs numériques à None | Defaults appliqués | ✅ |

---

## Analyse des erreurs et conversions

### BackendError → PolicyError

| Variant source | Cible | Correct ? |
|----------------|-------|-----------|
| `Auth(msg)` | `PolicyError::AccessDenied("auth: …")` | ✅ |
| `Forbidden(msg)` | `PolicyError::AccessDenied(msg)` | ✅ |
| `Network(msg)` | `PolicyError::Internal("network error during policy check: …")` | ✅ |
| `NotFound(msg)` | `PolicyError::Internal("not found during policy check: …")` | ⚠️ Perte de précision (« not found » ≠ « internal error ») |
| `Validation(msg)` | `PolicyError::Internal("validation error during policy check: …")` | ⚠️ Idem |
| `Internal(msg)` | `PolicyError::Internal(msg)` | ✅ |

### PolicyError → McpError

| Variant source | Cible | Correct ? |
|----------------|-------|-----------|
| `AccessDenied` | `McpError::Forbidden` | ✅ |
| `BudgetExceeded` | `McpError::BudgetExceeded` | ✅ |
| `ConfirmationRejected` | `McpError::ConfirmationRejected` | ✅ |
| `ConfirmationTimeout` | `McpError::ConfirmationTimeout` | ✅ |
| `MaxPendingConfirmations` | `McpError::BudgetExceeded` | ❌ (⚠️ M-2) |
| `Internal` | `McpError::Internal` | ✅ |

### BackendError → McpError

Un mapping 1:1 parfait. ✅

---

## Conclusions

1. **Un problème de sécurité critique** (fuite du mot de passe dans stdout) doit être corrigé immédiatement. C'est le seul finding bloquant pour une mise en production.

2. **Cinq problèmes majeurs** impactent la robustesse : deux concernent la validation IPv6 et des valeurs potentiellement dangereuses (`retry_backoff_base_ms = 0`, `http_timeout_secs = 0`), un concerne une perte sémantique dans les conversions d'erreurs, et un concerne une double lecture de `MCP_TRAILBASE_PASSWORD`.

3. **Les chemins principaux sont bien couverts** : la fusion, la validation des champs requis, la détection des champs inconnus en TOML via `#[serde(deny_unknown_fields)]`, et les tests unitaires offrent une bonne couverture fonctionnelle.

4. **La plupart des edge cases mineurs** concernent le traitement des entrées utilisateur malformées (virgules doubles, espaces, chaînes vides) et la cohérence de la documentation.
