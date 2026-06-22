# Triage — Story 1.3 Code Review

**28 findings bruts → 21 after dedup → 3 decision_needed + 15 patch + 3 defer + 0 dismiss**

---

## 🔴 decision_needed (3)

### DN-1: `request()` est privée alors que AC #4 la définit comme publique
| Champ | Valeur |
|-------|--------|
| **Sources** | ✅ Acceptance Auditor |
| **Location** | `backend.rs` — méthode `request()` sans `pub` |
| **Détail** | AC #4 : *"request(Method, path, body, token) -> Result<Value, BackendError> est la primitive publique"*. Dans l'implémentation, `request()` est une fn non-pub. Paradoxalement, la section "Implementation Details" du spec montre aussi le code sans `pub`. Il y a une contradiction interne dans le spec lui-même. |
| **Question** | Faut-il rendre `request()` publique (corriger le code) ou corriger AC #4 du spec ? |

### DN-2: `config.rs` modifié malgré le spec qui dit "inchangé"
| Champ | Valeur |
|-------|--------|
| **Sources** | ✅ Acceptance Auditor |
| **Location** | `config.rs` — 114 lignes de changements |
| **Détail** | Le spec est explicite : *"Aucun autre fichier n'est modifié. config.rs, error.rs [...] restent inchangés."* Pourtant, le diff ajoute : validation d'URL renforcée, `parse_env_number`, `impl Debug` manuelle, trimming transport, validation de bornes sur les champs numériques. Ces améliorations sont utiles mais hors-scope story 1-3. |
| **Question** | Faut-il garder ces changements (étendre le scope de la story) ou les retirer du commit ? |

### DN-3: Scope creep — fichiers hors périmètre modifiés/créés
| Champ | Valeur |
|-------|--------|
| **Sources** | ✅ Acceptance Auditor |
| **Location** | `main.rs`, `tests/cli.rs` (nouveau), `config.example.toml` |
| **Détail** | Le spec liste 3 fichiers : `backend.rs`, `lib.rs`, `Cargo.toml`. Le commit modifie aussi `main.rs` (+31 lignes : parse_mode, parse_transport, password masking), crée `tests/cli.rs` (+176 lignes), et modifie `config.example.toml` (+13 lignes, ajout commentaires Env:). |
| **Question** | Faut-il garder ces changements (améliorations CLI utiles) ou les retirer ? |

---

## 🟠 patch (15)

### P-1: PolicyError::MaxPendingConfirmations régressé de BudgetExceeded → Internal
| | |
|---|---|
| **Sources** | 🔎 Blind Hunter + 🕵️ Edge Case Hunter + ✅ Acceptance Auditor |
| **Location** | `error.rs:143-145` |
| **Fix** | Revenir à `McpError::BudgetExceeded(msg)` — la condition "trop de confirmations en attente" est une limite de capacité, pas une erreur interne. |

### P-2: SSRF via `url::Url::join` dans `request()`
| | |
|---|---|
| **Sources** | 🕵️ Edge Case Hunter |
| **Location** | `backend.rs:154` — `self.base_url.join(path)` |
| **Fix** | Rejeter (ou échapper) les chemins commençant par `//` qui sont interprétés comme scheme-relative par `url::Url::join`, permettant une redirection vers un hôte arbitraire. |

### P-3: HTTP 429 (Rate Limited) non géré
| | |
|---|---|
| **Sources** | 🕵️ Edge Case Hunter |
| **Location** | `backend.rs:215-234` — `map_status()` |
| **Fix** | Ajouter un mapping pour 429 → `BackendError::RateLimited` (et retry avec backoff). `McpError::RateLimited` existe déjà en `error.rs`. |

### P-4: Backoff shift overflow pour retry_attempts élevé
| | |
|---|---|
| **Sources** | 🔎 Blind Hunter + 🕵️ Edge Case Hunter |
| **Location** | `backend.rs:274` — `1u64 << exponent` panique en debug si exponent ≥ 64 |
| **Fix** | Ajouter `saturating_sub` et `saturating_mul`/`min(exponent, 63)` ou valider `retry_attempts ≤ 10` dans `Config::validate()`. |

### P-5: Backoff multiplication overflow
| | |
|---|---|
| **Sources** | 🕵️ Edge Case Hunter |
| **Location** | `backend.rs:274` |
| **Fix** | Utiliser `saturating_mul()` au lieu de `*` pour éviter le wraparound silencieux en release. |

### P-6: Aucune borne supérieure sur les champs numériques Config
| | |
|---|---|
| **Sources** | 🕵️ Edge Case Hunter |
| **Location** | `config.rs:validate()` |
| **Fix** | Ajouter `max` validation : `retry_attempts ≤ 10`, `http_timeout_secs ≤ 300`, `payload_limit_bytes ≤ 10MB`, etc. |

### P-7: parse_env_number ignore silencieusement les valeurs invalides
| | |
|---|---|
| **Sources** | 🔎 Blind Hunter + 🕵️ Edge Case Hunter |
| **Location** | `config.rs:187-195` |
| **Fix** | Retourner une `Result` au lieu de `Option` pour propager l'erreur de parsing sans la perdre. Un `tracing::warn!` seul est invisible sans subscriber tracing configuré. |

### P-8: Incohérence trimming transport CLI vs TOML/env
| | |
|---|---|
| **Sources** | 🕵️ Edge Case Hunter |
| **Location** | `main.rs:16-22` vs `config.rs:316` |
| **Fix** | Uniformiser : soit trimmer dans `parse_transport()` également, soit ne pas trimmer dans `validate()`. Décision : trimmer dans les deux (`parse_transport` doit accepter `" stdio "` comme valide). |

### P-9: Password fuit via `#[derive(Serialize)]` — seule `main.rs` protège
| | |
|---|---|
| **Sources** | 🕵️ Edge Case Hunter |
| **Location** | `config.rs` — derive Serialize + `skip_serializing_if = "Option::is_none"` |
| **Fix** | Ajouter `#[serde(skip_serializing_if = "Option::is_none")]` ne suffit pas quand `password = Some(...)`. Solution : implémentation manuelle de `Serialize` qui skip toujours le password, ou utiliser `#[serde(skip)]`. |

### P-10: parse_body sans limite mémoire (ignore `payload_limit_bytes`)
| | |
|---|---|
| **Sources** | 🕵️ Edge Case Hunter |
| **Location** | `backend.rs:249-257` — `response.bytes().await` |
| **Fix** | Appliquer `payload_limit_bytes` pour limiter la lecture du body. Alternativement : utiliser `response.chunk()` avec accumulateur borné. |

### P-11: Corps de réponse sensible leaké dans message d'erreur parse_body
| | |
|---|---|
| **Sources** | 🔎 Blind Hunter |
| **Location** | `backend.rs:259-266` — 200 caractères du body inclus dans l'erreur |
| **Fix** | Remplacer le body brut par un message générique (`"response body is not valid JSON"`) sans inclure le contenu. 200 chars suffisent à exfiltrer tokens/PII. |

### P-12: Erreur réseau perdue dans string (type effacé)
| | |
|---|---|
| **Sources** | 🕵️ Edge Case Hunter |
| **Location** | `backend.rs:202-204` — `BackendError::Network(format!("...{e}"))` |
| **Fix** | Garder le `reqwest::Error` original dans un champ dédié de `BackendError` pour permettre au code aval de distinguer timeout vs DNS vs connection refused. |

### P-13: `Some("")` comme token → envoie `Authorization: Bearer ` vide
| | |
|---|---|
| **Sources** | 🕵️ Edge Case Hunter |
| **Location** | `backend.rs:163-165` |
| **Fix** | Normaliser : `token.filter(|t| !t.is_empty())` avant de construire le header. |

### P-14: parse_mode ne délègue pas à `AccessMode::from_str`
| | |
|---|---|
| **Sources** | 🔎 Blind Hunter + 🕵️ Edge Case Hunter |
| **Location** | `main.rs:5-11` |
| **Fix** | Remplacer les 3 strings hardcodées par un appel à `AccessMode::from_str(s).map(|_| s.to_string())` pour les alias courts ("ro", "b", "a") et la validation centralisée. |

### P-15: test_timeout — commentaire "50ms" mais valeur = 1 seconde
| | |
|---|---|
| **Sources** | 🔎 Blind Hunter |
| **Location** | `backend.rs:797-801` |
| **Fix** | Mettre à jour le commentaire pour refléter 1s, ou réduire la valeur du test à 50ms. |

---

## 🟡 defer (3)

### D-1: Duplication validation URL entre config.rs et backend.rs
| | |
|---|---|
| **Sources** | 🔎 Blind Hunter |
| **Location** | `config.rs:301-312` vs `backend.rs:88-98` |
| **Raison** | Les deux endroits ont la même logique de loopback detection. Refactor à envisager après stabilisation, pas dans cette PR. |

### D-2: `host == "::1"` redondant avec `ip.is_loopback()`
| | |
|---|---|
| **Sources** | 🔎 Blind Hunter |
| **Location** | `backend.rs:92-93`, `config.rs:305` |
| **Raison** | Code mort inoffensif. Nettoyage cosmétique, pas bloquant. |

### D-3: Tests with_env_vars peuvent s'entre-contaminer (parallélisme)
| | |
|---|---|
| **Sources** | 🕵️ Edge Case Hunter |
| **Location** | `config.rs` — tests `test_from_env_*` |
| **Raison** | Problème existant, pas introduit par cette story spécifiquement. À adresser dans une PR dédiée avec `#[serial_test::serial]`. |

---

**Récapitulatif :**
- 28 findings bruts (10 Blind + 14 Edge + 4 Auditor)
- 7 doublons fusionnés → 21 uniques
- Après triage : **3 decision_needed** + **15 patch** + **3 defer** + **0 dismiss**
