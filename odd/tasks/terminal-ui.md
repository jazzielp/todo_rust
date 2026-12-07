# Feature: terminal-ui

## Objective
Replace the generic look (system font, GitHub-like grays, white card on gray) with a terminal / technical
visual identity.

## Problem / Why
The current UI reads as a default tutorial todo list. The user wants a character that fits a developer tool
used beside the editor and terminal (see `PRODUCT.md`).

## Scope
- Redesign the visual world: palette, typography, layout, states, focus, motion.
- Write `DESIGN.md` documenting the new system.
- Bundle the chosen font locally (no CDN).
- Keep behavior, copy meaning, components' responsibilities and accessibility.
- Out of scope: new features, backend changes.

## Constraints
- Container-presentational split stays (`TodoContainer` + presentational components).
- Artifacts in English; Conventional Commits, no AI attribution.
- Impeccable skill flow: craft floor applies; verify by looking at the rendered result.

## Tasks
- [x] T0 — PRODUCT.md captured (user answers: terminal/technical; solo dev while programming)
- [x] T1 — New visual world in `src/App.css` (+ minimal markup tweaks, local font) (route: delegated writer; trigger: 2+ non-trivial files and broad skill reading) — commit `0a5ffb8`
- [x] T2 — `DESIGN.md` from the shipped result (route: same writer; documenter subagent) — commit `a876272`
- [x] T3 — Theme switcher: system / dark / light, persisted in localStorage, applied before React loads
  (route: delegated writer; trigger: 2+ non-trivial files). Reason: under WSLg the webview reports light
  even when Windows is dark (confirmed: `GTK_THEME=Adwaita:dark` renders dark), so the user wants a manual choice.

## Acceptance criteria
- Dark-first terminal identity with a deliberate monospace typeface bundled locally.
- All states (loading, empty, error, editing, completed, filters) styled and readable (WCAG AA contrast).
- Visible keyboard focus; reduced-motion respected.
- `pnpm build` passes; screenshots of the rendered UI reviewed.

## Checks
- `pnpm build`
- Rendered screenshot review (impeccable shot or equivalent)

## Delivery
Strategy: ask-on-risk; single PR.

## Progress / Evidence
- Branch `feat/terminal-ui` created from `main` (`f4b9e3e`).

- Direction: "green-bar listing" (line-printer program listing, rendered dark). Martian Mono Variable
  (`@fontsource-variable/martian-mono`, wdth axis; work text condenses to wdth 75 when docked < 35rem),
  green-tinted near-black ground `oklch(0.17 0.012 160)`, alternate-row band, CSS-counter line-number
  gutter (hidden from AT), oxide `oklch(0.71 0.15 45)` reserved for Add/focus/caret/active filter/checked.
  Light theme via `prefers-color-scheme: light` (pale paper + green bands). Markup unchanged; only
  `main.tsx` font import and `index.html` color-scheme meta. Direction contract in
  `.impeccable/surfaces/src-features-todos-todocontainer-tsx.md`.
- `pnpm build`: passed (after T1 and fixes).
- `impeccable detect --json src/App.css src/features/todos`: `[]`.
- Screenshots (mocked `invoke`, throwaway, not committed) at 420px and 900px: populated, completed,
  editing, empty, loading, load error, action error, dark and light; plus the real unmocked app
  (load-error state, since Tauri `invoke` is unavailable in a browser).
- Contrast (computed): ink/ground 15.5:1, muted/band 7.8:1, gutter/band 5.4:1, oxide/ground 7.0:1,
  light oxide/ground 5.25:1, input edge ≥3:1.
- Finish review: one fix round (Delete muted at rest; count at right margin; light docked recapture),
  verdict `ship` on the scored fixes.
- Not checked in a real Tauri window (WebKitGTK); hover/focus-visible states verified from CSS only.

- RDD: assess medium, `slice_budget_reached` (1799 lines incl. lockfile); consent granted by user; one-lens
  review (reliability) approved and acknowledged (lineage `review-b163451406b888c9`, authority burned).
  Informational follow-ups (non-blocking):
  - R3-001 (warning): no automated frontend test for the load state machine (no frontend test runner yet).
  - R3-002: a failed retry leaves keyboard focus on the document body instead of the new Retry button.
  - R3-003: on fine pointers, hovering the pressed filter replaces its oxide wash with the neutral hover.

- T3 (theme switcher, route: delegated writer): `useTheme` hook + presentational `ThemeSwitcher` (aria-pressed
  segments, `role="group"` "Theme") passed into `TodoContainer` via a `headerAction` slot from `App`. System = no
  `data-theme`; Dark/Light set `:root[data-theme]`. Tokens rewritten once as `light-dark()` pairs driven by
  `color-scheme` (WebKitGTK 2.52 here supports it; Vite's lightningcss lowers it in the build with correct
  precedence). Persisted in `localStorage` `todo-rust:theme` (try/catch); inline `<head>` script applies it before
  paint. Tauri CSP is `null`, so the inline script is allowed.
  - Commit `00dd34e`. `pnpm build`: passed. `impeccable detect`: only the two pre-existing advisory type-ramp notes.
  - Screenshots (throwaway mocked build, not committed) at 420px and 900px: explicit dark (OS light), explicit
    light (OS dark), system with OS light, system with OS dark; plus the real dev server (load-error state).
    Switcher fits the docked header without overflow.

## Next step
Run the app in Tauri (`pnpm tauri dev`) for a visual check; then decide on PR and follow-ups R3-002/R3-003.
