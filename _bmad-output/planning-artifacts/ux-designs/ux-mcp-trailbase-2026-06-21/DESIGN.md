---
title: "mcp-trailbase Design Tokens"
status: final
created: 2026-06-21
updated: 2026-06-21
product: mcp-trailbase
tokens:
  colors:
    error: { light: "#dc2626", dark: "#fca5a5", contrast_ratio: "4.5:1" }
    success: { light: "#16a34a", dark: "#86efac", contrast_ratio: "4.5:1" }
    warning: { light: "#d97706", dark: "#fde68a", contrast_ratio: "4.5:1" }
    info: { light: "#0891b2", dark: "#67e8f9", contrast_ratio: "4.5:1" }
    muted: { light: "#78716c", dark: "#a8a29e", contrast_ratio: "3:1" }
    confirmPrompt: { light: "#7c3aed", dark: "#c4b5fd", contrast_ratio: "4.5:1" }
  typography:
    mono: { font: "ui-monospace, SF Mono, Menlo, monospace", size: "13px", line_height: 1.5 }
    body: { font: "-apple-system, BlinkMacSystemFont, Segoe UI, Inter, system-ui, sans-serif", size: "15px", line_height: 1.6 }
  rounded: {}
  spacing:
    logIndent: { value: "2ch", usage: "Nested diff/log indentation" }
    sectionGap: { value: "1 blank line", usage: "Separation between distinct output sections" }
  components:
    errorBlock: { format: "text", layout: "flat structured text (no box-drawing)", fields: ["type", "message", "suggestion"] }
    confirmationBanner: { format: "text", layout: "[id] description [timeout_seconds]", fields: ["id", "description", "timeout_seconds", "risk_label"] }
    resourceCard: { format: "text", layout: "URI header + flat key/value body + mode footer", fields: ["uri", "data", "_mode"] }
    toolResult: { format: "text", layout: "tool name prefix + result body", fields: ["tool", "result", "_mode"] }
---

# DESIGN.md — mcp-trailbase

> Produit headless (serveur MCP Rust). Pas d'interface graphique utilisateur.
> Le design visuel se limite aux messages MCP que le client (Claude Code, Opencode, Codex)
> rend dans le terminal. Tous les tokens `{design.*}` sont destinés au rendu **côté client MCP**
> — le serveur émet du JSON/text brut, sans codes ANSI.
>
> Les tokens ci-dessous sont des recommandations pour l'affichage dans le terminal.
> → Spine wins on conflict.

## Brand & Style

mcp-trailbase est un outil CLI headless. Pas de logo, pas de marque visuelle.
La « marque » est la fiabilité et la clarté des messages MCP : chaque réponse est
structurée, prévisible, et utile à la fois pour l'agent et pour l'humain.

**Tone visuel :** fonctionnel, minimal, machine-first. Aucune décoration inutile.

## Colors

Le serveur émet du texte brut. Les couleurs sont appliquées par le client MCP.
Toutes les couleurs ci-dessous ont des paires light/dark avec un ratio de contraste ≥ 4.5:1
(sauf `muted` qui tolère 3:1).

| Token | Light | Dark | Usage |
|-------|-------|------|-------|
| `{design.colors.error}` | `#dc2626` | `#fca5a5` | Messages d'erreur (type + message) |
| `{design.colors.success}` | `#16a34a` | `#86efac` | Confirmations réussies |
| `{design.colors.warning}` | `#d97706` | `#fde68a` | Avertissements, risque migration |
| `{design.colors.info}` | `#0891b2` | `#67e8f9` | Informations, métadonnées |
| `{design.colors.muted}` | `#78716c` | `#a8a29e` | Timestamps, IDs, offsets |
| `{design.colors.confirmPrompt}` | `#7c3aed` | `#c4b5fd` | Texte de demande de confirmation |

**Règle :** La couleur n'est jamais le seul indicateur. Tout message utilisant une couleur
contient aussi un préfixe textuel qui en indique le sens (ex: `RISK: CRITICAL — ...`,
`ERROR: Network — ...`).

## Typography

| Token | Font | Size | Line height |
|-------|------|------|-------------|
| `{design.typography.mono}` | `ui-monospace, SF Mono, Menlo, monospace` | 13px | 1.5 |
| `{design.typography.body}` | `-apple-system, BlinkMacSystemFont, Segoe UI, Inter, sans-serif` | 15px | 1.6 |

## Layout & Spacing

| Token | Value | Usage |
|-------|-------|-------|
| `{design.spacing.logIndent}` | 2ch | Indentation for nested diff/log display |
| `{design.spacing.sectionGap}` | 1 blank line | Separation between distinct output sections |

## Elevation & Depth

Sans objet — produit headless sans interface graphique.

## Shapes

Sans objet — produit headless sans interface graphique.

## Components

Tous les composants sont des **formats de texte structuré**, pas des éléments visuels.
Le client MCP décide comment les rendre (couleur, gras, etc.).

| Token | Format | Fields |
|-------|--------|--------|
| `{design.components.errorBlock}` | Texte structuré plat | `type`, `message`, `suggestion` |
| `{design.components.confirmationBanner}` | `[id] description [timeout_secs]` | `id`, `description`, `timeout_seconds`, `risk_label` |
| `{design.components.resourceCard}` | URI header + key/value body | `uri`, `data`, `_mode` |
| `{design.components.toolResult}` | Nom tool + body | `tool`, `result`, `_mode` |

## Do's and Don'ts

- **Do** : Messages structurés, prévisibles avec des types d'erreur explicites.
- **Do** : Inclure `_mode` dans chaque réponse pour que le statut d'accès soit toujours visible.
- **Don't** : Codes ANSI dans les réponses du serveur — le client MCP colore.
- **Don't** : Emojis, art ASCII, ou formatage markdown dans les messages MCP.
- **Don't** : Messages vagues — toujours inclure l'opération, la raison et une suggestion.
- **Do** : Les messages de risque critique doivent commencer par `RISK: CRITICAL —` en texte clair.
