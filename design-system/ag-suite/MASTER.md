# ag-suite Design System (UI/UX Pro Max)

Generated via `.agents/skills/ui-ux-pro-max/scripts/search.py` (`--density 8 --motion 3`).

## Visual Direction
- **Scope:** Shared across **Prompt Engineer (`PromptForge`)** and **Skills & Plugins Explorer (`SkillsExplorer`)** across all surfaces (`apps/desktop` Tauri v2, `apps/mcp-ui` `ui://` MCP Apps, and `apps/vscode-ext` WebView).
- **Style:** Dark Mode (OLED) — *Code dark + run green* (default dark, with accessible Light theme toggle)
- **Density:** 8/10 (Dense / Developer Dashboard)
- **Motion:** 5/10 (Purposeful GPU-composited micro-interactions + staggered reveals, respecting `prefers-reduced-motion: reduce`)

## Motion Tokens (Applied to Both Prompt Engineer & Skills Explorer)
- `--motion-fast`: `120ms cubic-bezier(0.2, 0.8, 0.2, 1)` (hover/press, badge pulse, toggle states)
- `--motion-base`: `220ms cubic-bezier(0.22, 1, 0.36, 1)` (tab/panel reveal, budget gauge bar fill, BYOK drawer)
- `--motion-stagger-step`: `35ms` (staggered skill-card and prompt-section entrance, capped at 210ms)
- Keyframes: `ag-fade-up` (`opacity: 0; translateY(8px)` -> `opacity: 1; translateY(0)`), `ag-pulse-ring` (eviction-risk & eager SQLite sync feedback), `ag-shimmer` (subtle sheen on active cache-valid / budget progress bar).
- Accessibility: All animations collapse to instant state under `@media (prefers-reduced-motion: reduce)`.

## Color Tokens
| Role | Dark Hex | Light Hex | CSS Variable |
|---|---|---|---|
| Background | `#0F172A` | `#F8FAFC` | `--color-background` |
| Surface / Card | `#1B2336` | `#FFFFFF` | `--color-card` |
| Primary / Elevated | `#1E293B` | `#F1F5F9` | `--color-primary` |
| Muted | `#272F42` | `#E2E8F0` | `--color-muted` |
| Border | `#475569` | `#CBD5E1` | `--color-border` |
| Foreground | `#F8FAFC` | `#0F172A` | `--color-foreground` |
| Muted Foreground | `#94A3B8` | `#475569` | `--color-muted-foreground` |
| Accent / CTA | `#22C55E` | `#15803D` | `--color-accent` |
| On Accent | `#0F172A` | `#FFFFFF` | `--color-on-accent` |
| Destructive | `#EF4444` | `#B91C1C` | `--color-destructive` |
| Focus Ring | `#FFFFFF` | `#0F172A` | `--color-ring` |

## Typography
- **Heading:** `JetBrains Mono`
- **Body:** `IBM Plex Sans`

## React 19 & Accessibility Guardrails
- No emojis as structural icons (SVG / Phosphor / Lucide icons only, `aria-hidden="true"` when decorative).
- Visible keyboard focus rings (`:focus-visible` with `--color-ring`), `cursor: pointer` on all interactive controls, `>= 4.5:1` text contrast in both Dark and Light themes.
- Respect `prefers-reduced-motion: reduce`.
- Use stable unique IDs for list keys (`key={item.id}`), generic TypeScript list props, and measured `React.memo` only where render cost justifies it.
