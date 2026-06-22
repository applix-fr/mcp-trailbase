# Review adversarial : PRD mcp-trailbase

> **Reviewer** : Cynical Reviewer  
> **Date** : 2026-06-21  
> **Document** : `prd.md` (414 lignes) + `decisions.md` (47 lignes)

---

## Findings

### F-1 — Contradiction : « Pas de SQL brut » vs `propose_migration` accepte du SQL
| Champ | Valeur |
|-------|--------|
| **Severity** | **Critical** |
| **Location** | §9.2 (l.349) + §5.2 FR-7 (l.167) |
| **Explanation** | Le PRD affirme en §9.2 : « Pas de SQL brut : le serveur expose des tools typés, pas un terminal SQL. L'agent ne peut pas exécuter de requêtes arbitraires. » Pourtant, FR-7 définit `propose_migration(description, sql_or_ddl)` qui accepte littéralement du SQL/DDL arbitraire passé par l'agent. L'agent peut soumettre n'importe quel DROP, ALTER, DELETE via ce paramètre. La seule différence avec un terminal SQL est que l'exécution est décalée, mais le « pas de SQL brut » est un mensonge : le serveur reçoit, stocke et retourne du SQL brut. C'est une contradiction directe dans le document. |

---

### F-2 — OAuth : FR-4 en promet le support, Q-5 le remet en question
| Champ | Valeur |
|-------|--------|
| **Severity** | **Critical** |
| **Location** | §5.2 FR-4 (l.127) vs §11 Q-5 (l.403) |
| **Explanation** | Le tableau FR-4 indique que `login` supporte « email/password ou OAuth ». C'est une spécification, donc un engagement. Pourtant Q-5 demande : « Support OAuth en v1 ou email/password seulement ? » — c'est une question ouverte qui n'aurait pas lieu d'être si OAuth était effectivement prévu. Le PRD se contredit sur un point d'architecture auth fondamental. Soit OAuth est dans le scope v1 et la question n'a pas sa place, soit il ne l'est pas et le tableau FR-4 est erroné. |

---

### F-3 — Mode « admin » en v1 : un nom qui promet ce qu'il ne livre pas
| Champ | Valeur |
|-------|--------|
| **Severity** | **High** |
| **Location** | §9.3 (l.356-366) |
| **Explanation** | Le mode « admin » en v1 est défini comme un mode qui peut « tout voir » mais presque rien faire : pas d'`apply_migration`, pas de suppression, pas de modification de configuration, pas de gestion utilisateurs. Ses seuls avantages réels sur builder sont la lecture des logs/config et l'absence de limite de volume. Appeler ce mode « admin » crée une attente trompeuse chez l'utilisateur qui va configurer son instance en mode admin et découvrir qu'il ne peut toujours pas appliquer ses migrations, supprimer des données, ou gérer ses utilisateurs. Un nom plus honnête serait « auditor » ou « read-plus ». |

---

### F-4 — RLS TrailBase : ambiguïté sur l'identité du sujet
| Champ | Valeur |
|-------|--------|
| **Severity** | **High** |
| **Location** | §5.2 FR-5 (l.141), §7.1 (l.253) |
| **Explanation** | Le PRD affirme à deux reprises que « les RLS TrailBase sont toujours respectées ». Mais RLS (Row Level Security) s'applique à un *utilisateur* identifié. Le serveur MCP se connecte à TrailBase via son API REST avec un *seul* jeu de credentials. Si ces credentials sont ceux d'un service account, alors RLS est contourné — l'agent voit *tout* ce que le service account voit, pas ce que l'utilisateur humain devrait voir. Si le serveur doit agir au nom de l'utilisateur final, alors chaque appel MCP doit transporter un contexte d'utilisateur, ce que le protocole MCP ne gère pas nativement et que le PRD n'adresse pas. L'affirmation RLS est soit fausse (cas service account), soit non spécifiée et techniquement complexe (cas user impersonation). |

---

### F-5 — Budgets de volume contournables par redémarrage du processus
| Champ | Valeur |
|-------|--------|
| **Severity** | **High** |
| **Location** | §5.4 (l.208) |
| **Explanation** | Les guards de volume (100 create_record/session, 50 call_endpoint/session) sont réinitialisés « à la reconnexion ». Pour le transport stdio (transport principal en v1), la « session » est la durée de vie du processus. Un agent — ou un utilisateur mal intentionné — peut simplement faire planter/redémarrer le processus pour réinitialiser tous les budgets. Un agent IA déterminé pourrait le faire de manière autonome (envoyer une entrée invalide, saturer la mémoire, etc.). Ces guards sont cosmétiques sans persistance des compteurs ou rate-limiting côté serveur. |

---

### F-6 — Dépendance `rmcp` : risque non identifié
| Champ | Valeur |
|-------|--------|
| **Severity** | **High** |
| **Location** | §10.1 (l.384), Tableau dépendances |
| **Explanation** | Le PRD liste `rmcp` comme bibliothèque MCP unique. `rmcp` est un crate Rust maintenu par une communauté restreinte, pas la bibliothèque officielle du protocole MCP (le SDK officiel est `mcp-sdk-rust` de la spec MCP). Aucune analyse de maturité, maintenance, ou compatibilité avec les évolutions du protocole MCP n'est fournie. Si `rmcp` devient abandonné ou incompatible avec MCP 2025-LTS, c'est tout le projet qui doit migrer de bibliothèque. Un risque technique majeur passé sous silence. |

---

### F-7 — Aucune spécification sur le comportement hors-ligne / déconnexion
| Champ | Valeur |
|-------|--------|
| **Severity** | **Medium** |
| **Location** | §6 NFR-4 (l.229-230), aucune mention ailleurs |
| **Explanation** | Le NFR-4 mentionne « reconnexion transparente » mais nulle part le document ne spécifie ce qui arrive à l'agent MCP quand TrailBase est injoignable :
- Les tokens en mémoire (FR-4) sont-ils perdus ?
- Les budgets de volume sont-ils réinitialisés (cf. F-5) ?
- L'état des propositions de migration est-il perdu ?
- Y a-t-il un queueing des opérations ou un échec immédiat ?
Un agent IA qui reçoit une erreur réseau peut déduire un état incohérent ou répéter des opérations créant des doublons. |

---

### F-8 — `propose_migration` sans `apply_migration` : feature à moitié livrée
| Champ | Valeur |
|-------|--------|
| **Severity** | **Medium** |
| **Location** | §3 O-3 (l.38), §5.2 FR-7 (l.163-170) |
| **Explanation** | L'objectif O-3 dit « proposer des évolutions de schéma sans risque d'application non supervisée ». C'est louable, mais en v1 le tool `propose_migration` ne fait que générer un plan. Il n'y a aucun mécanisme en v1 pour exporter ce plan vers un humain, le soumettre à un processus CI/CD, ou l'appliquer manuellement via le même outil. L'utilisateur doit quitter le MCP, copier le plan SQL, l'ouvrir dans l'admin UI TrailBase, et l'exécuter. C'est exactement le « flux cassé » que le PRD dénonce en §1. La feature est techniquement livrée mais fonctionnellement inutile sans le chaînage vers l'application. |

---

### F-9 — L'heuristique de risque de migration est de la « security theater »
| Champ | Valeur |
|-------|--------|
| **Severity** | **Medium** |
| **Location** | §5.4 (l.212), §7.3 (l.272) |
| **Explanation** | L'heuristique proposée classe les migrations par mots-clés SQL : DROP/ALTER → critical, CREATE → safe. C'est trivialement contournable :
- Un `DROP TABLE` peut être déguisé en `-- DROP TABLE` dans un commentaire pour passer le filtre
- `TRUNCATE` n'est pas listé comme mot-clé détecté — c'est pourtant destructeur
- Une migration « CREATE » peut être un CREATE TRIGGER qui exécute du code destructeur
- Rien n'empêche l'agent de supprimer les mots-clés suspects de sa soumission
Cette heuristique donne une fausse sensation de sécurité sans réelle valeur défensive. |

---

### F-10 — Règle d'implémentation présentée comme exigence produit
| Champ | Valeur |
|-------|--------|
| **Severity** | **Medium** |
| **Location** | §7.2 (l.263) |
| **Explanation** | La phrase « Aucun `match` sur `AccessMode` en dehors du module `permissions/` » est une contrainte d'implémentation (lint rule, code review guideline), pas une exigence produit. Elle n'a pas sa place dans un PRD qui devrait décrire *quoi* et *pourquoi*, pas *comment*. Elle alourdit le document, crée de la confusion entre exigences et design, et pourrait être violée sans que les critères de succès du produit soient affectés. |

---

### F-11 — Time-to-first-query < 5 min vs réalité du setup
| Champ | Valeur |
|-------|--------|
| **Severity** | **Medium** |
| **Location** | §3 O-5 (l.40), §8 SM-1 (l.304) |
| **Explanation** | SM-1 promet « téléchargement → config → premier `list_records` en moins de 5 minutes ». Mais l'utilisateur doit :
1. Avoir une instance TrailBase fonctionnelle (pas inclus dans le binaire)
2. Avoir ou créer des credentials API (email/password ou OAuth — Q-5 non résolue)
3. Configurer le mode (read-only par défaut — ok, mais doit être compris)
4. Configurer optionnellement la rédaction de champs (A-2)
5. Lancer le serveur MCP avec les bons arguments
6. Configurer son client MCP (Claude Desktop, Cursor) pour pointer vers le serveur
Le délai de 5 minutes suppose que TrailBase est déjà opérationnel et que l'utilisateur connaît déjà les concepts MCP. C'est optimiste et non adossé à une mesure. |

---

### F-12 — Exfiltration de données en read-only : risque sous-évalué
| Champ | Valeur |
|-------|--------|
| **Severity** | **Medium** |
| **Location** | §7.1 (l.252-255), §9.4 R-3 (l.373) |
| **Explanation** | Le PRD autorise la lecture de données en mode read-only (CU-2, CU-5) avec « pagination obligatoire » comme seule limitation. Le risque R-3 est classé « Faible » avec pour mitigation « RLS respectées, rédaction configurable, pas d'export en masse ». Mais :
- Un agent IA peut itérer sur toutes les pages (pagination ne bloque pas l'export, elle le ralentit)
- La rédaction est *configurable*, pas activée par défaut — donc absente jusqu'à action explicite de l'admin
- RLS dépend de l'identité (F-4)
- Un agent peut exfiltrer via `call_endpoint` si un endpoint retourne des données
Pour une base contenant des données personnelles ou sensibles, l'absence de limite de volume en lecture (aucun budget défini pour `get_record`/`list_records`) est une omission. |

---

### F-13 — Pas de spécification de format pour le champ `data` des tools CRUD
| Champ | Valeur |
|-------|--------|
| **Severity** | **Medium** |
| **Location** | §5.2 FR-6 (l.155-156) |
| **Explanation** | Les tools `create_record(table, data)` et `update_record(table, id, data)` prennent un paramètre `data` non spécifié. Est-ce un JSON brut ? Un objet structuré avec validation de type ? L'agent peut-il passer des champs qui n'existent pas dans la table ? Des valeurs de types incorrects ? La conséquence « Les types de champs sont validés avant envoi à TrailBase » suggère une validation, mais sans spécification du schéma de validation, l'implémenteur et l'agent n'ont pas de contrat clair. |

---

### F-14 — Classification des endpoints : pas de mécanisme de configuration spécifié
| Champ | Valeur |
|-------|--------|
| **Severity** | **Low** |
| **Location** | §5.4 (l.211), §11 Q-2 (l.400) |
| **Explanation** | Le PRD mentionne que l'admin peut marquer les endpoints safe/risky/critical dans la config, mais Q-2 demande explicitement « comment l'admin marque-t-il un endpoint ? ». C'est une question ouverte non résolue. Le mécanisme impacte directement l'expérience du guard d'endpoint et la sécurité du serveur. Un point de conception ouvert n'est pas une spécification. |

---

### F-15 — Aucune mention de tests de sécurité ou de validation du modèle de permissions
| Champ | Valeur |
|-------|--------|
| **Severity** | **Low** |
| **Location** | §8 (l.301-331) |
| **Explanation** | Les critères de succès (SM-1 à SM-5) ne contiennent aucun critère de validation du modèle de sécurité : pas de test d'intrusion, pas de matrice de couverture des permissions, pas de scénario de contournement. SM-3 (« Zéro mutation destructive non confirmée ») est un vœu pieux sans méthode de vérification. Pour un produit dont la thèse centrale est la sécurité, l'absence de critère de vérification du modèle de permissions est une lacune. |

---

## Synthèse

| Métrique | Valeur |
|----------|--------|
| Total findings | 15 |
| Critical | 2 |
| High | 4 |
| Medium | 7 |
| Low | 2 |

Les deux critiques (F-1: contradiction SQL brut, F-2: ambiguïté OAuth) sont des incohérences internes qui doivent être résolues avant toute implémentation. Les findings High (F-3 à F-6) touchent la crédibilité du modèle de sécurité et des choix techniques. Les Medium (F-7 à F-13) sont des lacunes de spécification qui généreront des allers-retours implémenteur × produit.
