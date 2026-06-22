# Edge Case Hunter — Analyse exhaustive des chemins limites

**Cible :** Story 1.1 — Scaffold workspace Cargo, types domaine et hiérarchie d'erreurs
**Basé sur :** Code actuel (post-blind-hunter fixes) dans `crates/mcp-trailbase-core/src/domain.rs`, `error.rs`, `config.rs`, et `crates/mcp-trailbase-cli/src/main.rs`
**Date :** 2026-06-22

---

## Résumé

| Severité | Nombre |
|---|---|
| Critical | 2 |
| Major | 4 |
| Minor | 5 |
| Nitpick | 4 |
| **Total** | **15** |

---

## Findings

### 🔴 Critical 1 — La désérialisation Serde contourne la validation de `Intention`

- **Path :** `crates/mcp-trailbase-core/src/domain.rs` — `struct Intention(String)` + `#[derive(Deserialize)]`
- **Condition :** Désérialisation JSON de l'intention avec une chaîne vide ou invalide
- **Comportement attendu :** `Intention::new("")` retourne une erreur. La désérialisation devrait appliquer la même contrainte.
- **Comportement observé :** `#[derive(Deserialize)]` produit une `Intention` directement sans passer par `Intention::new`. Un JSON `{"intention": ""}` désérialise en `Intention("".to_string())` — une chaîne vide qui viole l'invariant du domaine.
- **Recommandation :** Remplacer `#[derive(Deserialize)]` par une implémentation manuelle qui appelle `Intention::new`, ou utiliser `#[serde(try_from = "String")]` :

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Intention(String);

impl<'de> Deserialize<'de> for Intention {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Intention::new(&s).map_err(serde::de::Error::custom)
    }
}
```

---

### 🔴 Critical 2 — La désérialisation Serde contourne la validation de `RecordId`

- **Path :** `crates/mcp-trailbase-core/src/domain.rs` — `struct RecordId(String)` + `#[derive(Deserialize)]`
- **Condition :** Désérialisation JSON avec un `RecordId` vide (`""`)
- **Comportement attendu :** `RecordId::new("")` retourne une erreur. La désérialisation ne devrait pas permettre de créer un `RecordId` vide.
- **Comportement observé :** `#[derive(Deserialize)]` construit directement `RecordId("".to_string())`, court-circuitant la validation de `new()`. Un ID vide pourrait se propager silencieusement jusqu'à la base de données.
- **Recommandation :** Implémentation manuelle de `Deserialize` qui valide via `RecordId::new`, ou utiliser `#[serde(try_from = "String")]` :

```rust
impl<'de> Deserialize<'de> for RecordId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        RecordId::new(s).map_err(serde::de::Error::custom)
    }
}
```

---

### 🟠 Major 1 — `From<BackendError> for PolicyError` perd la cause racine du `BackendError::Network`

- **Path :** `crates/mcp-trailbase-core/src/error.rs` — `impl From<BackendError> for PolicyError`, ligne `Network(_) =>`
- **Condition :** Conversion de `BackendError::Network(…)` en `PolicyError`
- **Comportement attendu :** La cause racine (l'erreur réseau originale, par ex. `ConnectionRefused`, `DnsFailure`) devrait être préservée dans la conversion pour le diagnostic.
- **Comportement observé :** `BackendError::Network(_) => PolicyError::Internal("network error during policy check".to_string())` — l'erreur interne typée (`Box<dyn Error + Send + Sync>`) est **complètement jetée** et remplacée par une chaîne statique. Aucun détail sur la nature exacte de l'erreur réseau (timeout, DNS, refused, TLS) ne survit à la conversion.
- **Recommandation :** Ajouter un variant `PolicyError::BackendUnavailable(String)` ou utiliser `format!("network error during policy check: {}", err)` pour au moins préserver le message. Si le typage est important, changer `PolicyError::Internal` pour accepter un `Box<dyn Error>` optionnel comme source.

---

### 🟠 Major 2 — `Intention` n'a AUCUNE limite de taille maximale

- **Path :** `crates/mcp-trailbase-core/src/domain.rs` — `Intention::new`
- **Condition :** Création d'une intention avec une chaîne de 1 Mo, 10 Mo, ou plus
- **Comportement attendu :** Une limite raisonnable (512 bytes, 1024 bytes, etc.) devrait protéger les logs d'audit, le stockage DB, et les buffers de transport.
- **Comportement observé :** `Intention::new` valide seulement la non-vacuité après trim. Aucune limite haute. Une intention de 50 000 caractères est acceptée. Cela peut causer : déni de service mémoire, corruption de base de données (champ VARCHAR trop petit), logs d'audit illisibles, ou dépassement de taille de message MCP.
- **Recommandation :** Ajouter une limite haute documentée. Exemple : 1024 caractères, soit via `.chars().count()` pour les caractères Unicode, soit via `.len()` pour les bytes — mais documenter clairement le choix.

```rust
pub fn new(s: &str) -> Result<Self, ParseIntentionError> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return Err(ParseIntentionError {
            reason: "intention cannot be empty".to_string(),
        });
    }
    if trimmed.chars().count() > 1024 {
        return Err(ParseIntentionError {
            reason: "intention must not exceed 1024 characters".to_string(),
        });
    }
    Ok(Intention(trimmed.to_string()))
}
```

---

### 🟠 Major 3 — `BackendError` n'implémente pas `Clone`

- **Path :** `crates/mcp-trailbase-core/src/error.rs` — `enum BackendError`
- **Condition :** Tentative de cloner une erreur BackendError pour retry logic, cache, ou partage entre threads
- **Comportement attendu :** Pour un système qui fera des retries réseau (indiqué par les champs `retry_attempts` et `retry_backoff_base_ms` dans `Config`), les erreurs devraient être clonables pour les stratégies de retry.
- **Comportement observé :** `BackendError::Network` contient `Box<dyn std::error::Error + Send + Sync>` qui n'implémente pas `Clone`. La présence de ce variant empêche `Clone` sur tout l'enum (et `Copy`). Les patterns de retry (ex: stocker la dernière erreur pour backoff exponentiel) sont impossibles sans wrapper externe.
- **Recommandation :** Solution conservative : garder le trait-objet pour `Network` mais dériver `Clone` manuellement (en requerant `Clone` sur le trait-objet via `Box<dyn Error + Send + Sync + Clone>` — complexe). Solution pragmatique : remplacer `Network` par `Network(String)` comme tous les autres variants, car les deux conversions `From` jettent déjà le type. Solution intermédiaire : rendre `BackendError` clonable en excluant `Network` et en utilisant un wrapper `Arc` si nécessaire.

---

### 🟠 Major 4 — `FromStr` et Serde `AccessMode` ont des ensembles d'entrée différents

- **Path :** `crates/mcp-trailbase-core/src/domain.rs` — `AccessMode::from_str` vs `#[serde(rename_all = "kebab-case")]`
- **Condition :** Un utilisateur fournit `"ro"` comme mode d'accès — accepté par `FromStr` mais rejeté par Serde
- **Comportement attendu :** Les deux interfaces devraient accepter le même ensemble d'entrées pour éviter la confusion.
- **Comportement observé :** `AccessMode::from_str` accepte les abréviations (`"ro"`, `"b"`, `"a"`). `#[serde(rename_all = "kebab-case")]` n'accepte que les noms complets (`"read-only"`, `"builder"`, `"admin"`). Un utilisateur qui configure `mode = "ro"` dans un fichier TOML (qui utilise Serde) recevra une erreur de désérialisation, alors que `"ro".parse::<AccessMode>()` fonctionne. La différence n'est pas documentée.
- **Recommandation :** Une des deux approches :
  1. Supprimer les abréviations de `FromStr` pour aligner avec Serde (perte de confort CLI)
  2. Ajouter `#[serde(alias = "ro")]` sur les variants Serde pour accepter les abréviations aussi
  3. Documentation explicite de la différence si on garde les deux comportements

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AccessMode {
    #[serde(alias = "ro")]
    ReadOnly,
    #[serde(alias = "b")]
    Builder,
    #[serde(alias = "a")]
    Admin,
}
```

---

### 🔶 Minor 1 — `Capabilities` accepte silencieusement des champs inconnus dans le JSON

- **Path :** `crates/mcp-trailbase-core/src/domain.rs` — `struct Capabilities`
- **Condition :** JSON d'entrée avec une faute de frappe (`"reads"` au lieu de `"read"`)
- **Comportement attendu :** Les typos devraient être détectées au moment de la désérialisation.
- **Comportement observé :** `Capabilities` n'a pas `#[serde(deny_unknown_fields)]`. Un JSON `{"read": [], "writes": [], ...}` ignore silencieusement `"writes"` et produit des capabilities vides pour `write` (champ manquant → erreur, mais si le champ est présent avec un nom différent, il est ignoré).
- **Recommandation :** Ajouter `#[serde(deny_unknown_fields)]` sur `Capabilities`.

---

### 🔶 Minor 2 — `ParseAccessModeError.valid` contient une liste de modes codée en dur

- **Path :** `crates/mcp-trailbase-core/src/domain.rs` — `AccessMode::from_str`
- **Condition :** Ajout d'un nouveau variant à `AccessMode` (par ex. `SuperAdmin`)
- **Comportement attendu :** La liste des modes valides dans le message d'erreur devrait être dérivée automatiquement de l'enum.
- **Comportement observé :** La chaîne `"read-only, builder, admin"` est codée en dur. Un nouveau variant `SuperAdmin` ajouté à l'enum passera la compilation, mais le message d'erreur n'inclura pas `"super-admin"` à moins que quelqu'un ne pense à mettre à jour manuellement cette chaîne.
- **Recommandation :** Utiliser `AccessMode::all()` pour générer dynamiquement la liste :

```rust
_ => Err(ParseAccessModeError {
    provided: s.to_string(),
    valid: AccessMode::all()
        .iter()
        .map(|m| m.to_string())
        .collect::<Vec<_>>()
        .join(", "),
})
```

---

### 🔶 Minor 3 — `BackendError` utilise `thiserror 1` alors que `thiserror 2` est disponible (et présent dans le diff original)

- **Path :** `crates/mcp-trailbase-core/Cargo.toml` — dépendance `thiserror`
- **Condition :** Le Cargo.toml indique `thiserror = "1"` (pas de version mineure spécifique → la dernière 1.x est utilisée)
- **Comportement attendu :** Cohérence avec l'intention originale. Le blind hunter a montré `thiserror = "2.0.18"` dans le diff initial.
- **Comportement observé :** Dans le code final, `thiserror = "1"`. `thiserror 1` supporte `#[source]`, `#[error]`, et `#[from]`. La différence principale entre v1 et v2 est que v2 nécessite `std::error::Error` en trait bound. Le code fonctionne avec la v1, mais la version est moins récente que ce qui était prévu.
- **Recommandation :** Mettre à jour vers `thiserror = "2"` si aucune raison de rester en v1, ou préciser `thiserror = "1"` avec la version exacte (ex: `"1.0.69"`).

---

### 🔶 Minor 4 — Les tests de couverture Serde pour `RiskLevel` omettent le variant `Risky`

- **Path :** `crates/mcp-trailbase-core/src/domain.rs` — `test_risk_level_serde`
- **Condition :** Le test Serde roundtrip couvre `Safe` et `Critical` mais pas `Risky`
- **Comportement attendu :** Tous les variants d'un enum devraient être testés en roundtrip Serde pour détecter les régressions.
- **Comportement observé :** `Risky` n'est pas testé. Bien que le pattern soit le même, c'est une omission qui pourrait masquer un problème de dérive future (ex: si quelqu'un change `rename_all` et oublie un variant).
- **Recommandation :** Ajouter le test manquant :

```rust
let json = serde_json::to_string(&RiskLevel::Risky).unwrap();
assert_eq!(json, "\"risky\"");
let deserialized: RiskLevel = serde_json::from_str("\"risky\"").unwrap();
assert_eq!(deserialized, RiskLevel::Risky);
```

---

### 🔶 Minor 5 — `PolicyError` et `McpError` n'implémentent pas `Clone` non plus

- **Path :** `crates/mcp-trailbase-core/src/error.rs` — `enum PolicyError`, `enum McpError`
- **Condition :** Tous les variants contiennent des `String` (clonables), mais l'enum ne dérive pas `Clone`
- **Comportement attendu :** Des enums d'erreur qui ne contiennent que des `String` devraient dériver `Clone` pour faciliter les patterns de programmation courants (clonage dans les closures, `Arc<Mutex<…>>`, etc.).
- **Comportement observé :** Ni `PolicyError` ni `McpError` ne dérivent `Clone`. Puisque tous les variants sont `String` (pas de trait-objet), il n'y a aucune raison technique de ne pas le faire.
- **Recommandation :** Ajouter `Clone` aux derives :

```rust
#[derive(Error, Debug, Clone)]
pub enum PolicyError { ... }

#[derive(Error, Debug, Clone)]
pub enum McpError { ... }
```

---

### ⚪ Nitpick 1 — `BackendError` manque `#[non_exhaustive]` sur l'enum (alors que `PolicyError` et `McpError` l'ont)

- **Path :** `crates/mcp-trailbase-core/src/error.rs`
- **Condition :** Ajout futur d'un variant à `BackendError`
- **Comportement attendu :** Tous les enums d'erreur devraient avoir `#[non_exhaustive]` pour permettre l'ajout de variants sans breaking change pour les downstream consumers.
- **Comportement observé :** `PolicyError` et `McpError` ont `#[non_exhaustive]`, mais `BackendError` ne l'a pas. Les conversions `From<BackendError>` sont exhaustive match, donc un nouveau variant compilera mais cassera ces conversions (ce qui est OK car c'est dans la même crate — mais le `#[non_exhaustive]` envoie un signal aux downstream crates).
- **Recommandation :** Ajouter `#[non_exhaustive]` à `BackendError` pour la cohérence.

---

### ⚪ Nitpick 2 — `Capabilities` n'a pas de getter pour l'itération sur toutes les catégories

- **Path :** `crates/mcp-trailbase-core/src/domain.rs` — `struct Capabilities`
- **Condition :** Itération sur toutes les capacités pour construire une liste MCP resources/tools
- **Comportement attendu :** Une méthode utilitaire `Capabilities::categories()` ou une implémentation d'itération faciliterait la consommation.
- **Comportement observé :** Chaque champ est un `Vec<String>` public, mais il n'y a pas de moyen standardisé d'itérer sur toutes les catégories (read, write, migrate, endpoints, auth, prompts). Chaque consommateur doit le faire manuellement.
- **Recommandation :** Optionnel mais ergonomique :

```rust
impl Capabilities {
    pub fn iter_categories(&self) -> impl Iterator<Item = (&str, &[String])> {
        [
            ("read", self.read.as_slice()),
            ("write", self.write.as_slice()),
            ("migrate", self.migrate.as_slice()),
            ("endpoints", self.endpoints.as_slice()),
            ("auth", self.auth.as_slice()),
            ("prompts", self.prompts.as_slice()),
        ].into_iter()
    }
}
```

---

### ⚪ Nitpick 3 — `TableInfo.columns_count` utilise `usize` qui est architecture-dépendant

- **Path :** `crates/mcp-trailbase-core/src/domain.rs` — `TableInfo.columns_count: usize`
- **Condition :** Serialisation sur architecture 32-bit vs 64-bit
- **Comportement attendu :** Un nombre de colonnes devrait avoir une taille fixe pour la sérialisation inter-plateforme.
- **Comportement observé :** `usize` est 8 bytes sur 64-bit et 4 bytes sur 32-bit. Un fichier JSON produit sur un système 64-bit pourrait avoir un nombre de colonnes qui ne rentre pas dans un `usize` 32-bit. En pratique, le nombre de colonnes ne dépassera jamais 2^32, donc c'est théorique — mais c'est une bonne pratique d'utiliser `u32` ou `u64` pour les protocoles réseaux.
- **Recommandation :** Remplacer `usize` par `u32` pour la portabilité.

---

### ⚪ Nitpick 4 — `Config::validate` vérifie `confirmation_timeout_secs` mais pas les autres bornes numériques

- **Path :** `crates/mcp-trailbase-core/src/config.rs` — `Config::validate`
- **Condition :** Validation partielle des champs numériques
- **Comportement attendu :** Tous les champs numériques avec des contraintes documentées devraient être validés au même endroit.
- **Comportement observé :** `confirmation_timeout_secs` est validé (30–300), mais `retry_attempts`, `http_timeout_secs`, `payload_limit_bytes`, `retry_backoff_base_ms` n'ont aucune validation dans `validate()`. Par exemple, `retry_attempts = 0` est accepté (pas de retry), `http_timeout_secs = 0` aussi (timeout immédiat). Certaines valeurs peuvent être intentionnelles, mais d'autres (ex: `payload_limit_bytes = 0`) casseraient le système de façon silencieuse.
- **Recommandation :** Ajouter des validations pour tous les champs numériques avec des bornes documentées, ou documenter que `0` est accepté (et son interprétation).

---

## Analyse détaillée par focus area

### 1. AccessMode::from_str

| Entrée | Comportement | Statut |
|---|---|---|
| `"read-only"` | `ReadOnly` | ✅ Testé |
| `"ro"` | `ReadOnly` | ✅ Testé |
| `"builder"` | `Builder` | ✅ Testé |
| `"b"` | `Builder` | ✅ Testé |
| `"admin"` | `Admin` | ✅ Testé |
| `"a"` | `Admin` | ✅ Testé |
| `""` (vide) | `ParseAccessModeError` | ✅ Fonctionnel (non testé) |
| `"   "` (whitespace) | `ParseAccessModeError` | ✅ Fonctionnel |
| `"READ-ONLY"` | `ParseAccessModeError` (case-sensitive) | ✅ Mais UX perfectible |
| `"ReadOnly"` | `ParseAccessModeError` | ✅ |
| `"read_only"` | `ParseAccessModeError` | ✅ |
| `"read-only\n"` | `ParseAccessModeError` (newline) | ✅ |
| `"read-only\0"` | `ParseAccessModeError` (null byte) | ✅ |
| `"réad-only"` | `ParseAccessModeError` (unicode) | ✅ |
| `"a"` via `Serde` | ❌ **Erreur Serde** — abréviation non reconnue | 🔶 Minor 4 |

### 2. Intention::new

| Entrée | Comportement | Statut |
|---|---|---|
| `""` (vide) | `ParseIntentionError` | ✅ Testé |
| `"   "` (whitespace) | `ParseIntentionError` | ✅ Testé |
| `"a"` (1 caractère) | `Ok(Intention("a"))` | ✅ |
| `"x" × 500` (500 chars) | `Ok(…)` | ✅ |
| `"x" × 10_000` (10k chars) | `Ok(…)` | ✅ Aucune limite haute |
| `"x" × 1_000_000` (1M chars) | `Ok(…)` | 🟠 Major 2 |
| `"hello\nworld"` (newline interne) | `Ok(Intention("hello\nworld"))` | ✅ |
| `"hello\0world"` (null byte) | `Ok(Intention("hello\0world"))` | ⚠️ Possible problème d'affichage |
| `""` via Serde | `Ok(Intention(""))` **contournement** | 🔴 Critical 1 |

### 3. BackendError::Network — boxed source

| Condition | Comportement | Statut |
|---|---|---|
| `Display` de l'erreur interne | `"Network error: {inner_display}"` | ✅ |
| `Error::source()` | `Some(&inner_error)` | ✅ (via `#[source]`) |
| Chaîne complexe (reqwest → io → TLS) | `Display` montre le niveau supérieur; `source()` chaîne OK | ✅ |
| Conversion `→ PolicyError` | **Perte totale** du contexte (chaîne statique) | 🟠 Major 1 |
| Conversion `→ McpError` | `err.to_string()` préserve le message mais pas le type | ⚠️ |
| `Clone` sur `BackendError` | ❌ Impossible (trait-objet) | 🟠 Major 3 |

### 4. Conversions From — matrice complète

| Source → Cible | Variant Source | Variant Cible | Message | Statut |
|---|---|---|---|---|
| `BackendError→PolicyError` | `Auth(msg)` | `AccessDenied("auth: {msg}")` | Préservé avec préfixe | ✅ |
| | `Forbidden(msg)` | `AccessDenied(msg)` | Préservé | ✅ |
| | `NotFound(msg)` | `Internal("not found during policy check: {msg}")` | Préservé avec contexte | ✅ |
| | `Validation(msg)` | `Internal("validation error during policy check: {msg}")` | Préservé avec contexte | ✅ |
| | `Network(_)` | `Internal("network error during policy check")` | **Perte totale** | 🟠 Major 1 |
| | `Internal(msg)` | `Internal(msg)` | Préservé | ✅ |
| `BackendError→McpError` | `Auth(msg)` | `Auth(msg)` | Direct | ✅ |
| | `Forbidden(msg)` | `Forbidden(msg)` | Direct | ✅ |
| | `NotFound(msg)` | `NotFound(msg)` | Direct | ✅ |
| | `Validation(msg)` | `Validation(msg)` | Direct | ✅ |
| | `Network(_)` | `Network(err.to_string())` | Message OK, type perdu | ⚠️ |
| | `Internal(msg)` | `Internal(msg)` | Direct | ✅ |
| `PolicyError→McpError` | `AccessDenied(msg)` | `Forbidden(msg)` | Direct | ✅ |
| | `BudgetExceeded(msg)` | `BudgetExceeded(msg)` | Direct | ✅ |
| | `ConfirmationRejected(msg)` | `ConfirmationRejected(msg)` | Direct | ✅ |
| | `ConfirmationTimeout(msg)` | `ConfirmationTimeout(msg)` | Direct | ✅ (corrigé) |
| | `MaxPendingConfirmations(msg)` | `BudgetExceeded(msg)` | Mappage sémantique | ✅ |
| | `Internal(msg)` | `Internal(msg)` | Direct | ✅ |

### 5. Serde roundtrips

| Type | Comportement | Statut |
|---|---|---|
| `AccessMode` JSON → kebab-case | Accepte `"read-only"`, `"builder"`, `"admin"` | ✅ |
| `AccessMode` JSON → unknown variant (`"super-admin"`) | Erreur Serde | ✅ |
| `RiskLevel` JSON → snake_case | Accepte `"safe"`, `"risky"`, `"critical"` | ✅ |
| `Intention` JSON → validation contournée | Accepte `""` | 🔴 Critical 1 |
| `RecordId` JSON → validation contournée | Accepte `""` | 🔴 Critical 2 |

### 6. Capabilities — champs manquants / nuls

| Condition | Comportement | Statut |
|---|---|---|
| JSON `{}` (tous champs manquants) | Erreur Serde: `missing field 'read'` | ✅ |
| JSON avec `"read": null` | Erreur Serde: `invalid type: null` | ✅ |
| JSON avec champ inconnu `"reads": [...]` | Ignoré silencieusement | 🔶 Minor 1 |
| JSON avec `"redact": ["email"]` (typo) | Ignoré — pas de `deny_unknown_fields` | 🔶 Minor 1 |

### 7. RecordId — edge cases

| Condition | Comportement | Statut |
|---|---|---|
| `RecordId::new("")` | `Err` | ✅ |
| `RecordId::new("abc-123")` | `Ok(RecordId("abc-123"))` | ✅ |
| `RecordId::new("x".repeat(10_000))` | `Ok(…)` | ✅ |
| `RecordId::new("héllo")` | `Ok(RecordId("hÃ©llo"))` | ⚠️ Problème d'encodage si la chaîne n'est pas NFC normalisée |
| `""` via Serde | `Ok(RecordId(""))` **contournement** | 🔴 Critical 2 |

### 8. RecordData — edge cases

| Condition | Comportement | Statut |
|---|---|---|
| `serde_json::Value::Null` | `RecordData(Null)` | ✅ |
| Nombre (`42`, `3.14`) | `RecordData(Number(…))` | ✅ |
| Tableau profond (`[[[[…]]]]`) | Stack recursion limit 128 — erreur si trop profond | ⚠️ Dépend de `serde_json` |
| Objet avec clés dupliquées | Dernière valeur gagne (comportement JSON standard) | ✅ |
| `From<Value>` | Conversion directe | ✅ |
| `as_ref()` | Référence vers `Value` interne | ✅ |
| Valeur non-JSON (texte binaire) | `serde_json::from_str` refuse le non-UTF-8 | ✅ |

---

## Priorités d'action

1. **[Critical]** Corriger la désérialisation Serde de `Intention` et `RecordId` pour appliquer les validations constructeur
2. **[Major]** Préserver la cause racine réseau dans `From<BackendError> for PolicyError` (au moins le message)
3. **[Major]** Ajouter une limite haute de taille pour `Intention`
4. **[Major]** Rendre `BackendError` clonable ou documenter l'impact
5. **[Major]** Aligner `FromStr` et Serde pour `AccessMode` (via `#[serde(alias)]` ou documentation)
6. **[Minor]** Ajouter `#[serde(deny_unknown_fields)]` sur `Capabilities`
7. **[Minor]** Rendre les messages d'erreur de `ParseAccessModeError` dynamiques via `AccessMode::all()`
