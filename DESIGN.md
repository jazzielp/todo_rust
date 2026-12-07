---
name: Todo Rust
description: A personal task list rendered as a dark green-bar program listing, docked beside the editor.
colors:
  ground: "oklch(0.17 0.012 160)"
  band: "oklch(0.215 0.016 160)"
  raised: "oklch(0.25 0.018 160)"
  rule: "oklch(0.34 0.02 160)"
  edge: "oklch(0.52 0.03 155)"
  ink: "oklch(0.93 0.014 100)"
  muted: "oklch(0.74 0.02 150)"
  gutter: "oklch(0.64 0.05 155)"
  oxide: "oklch(0.71 0.15 45)"
  oxide-strong: "oklch(0.77 0.14 48)"
  oxide-wash: "oklch(0.71 0.15 45 / 0.14)"
  on-oxide: "oklch(0.17 0.012 160)"
  danger: "oklch(0.72 0.16 22)"
  danger-wash: "oklch(0.235 0.045 25)"
  danger-edge: "oklch(0.5 0.12 25)"
  ground-light: "oklch(0.975 0.008 120)"
  band-light: "oklch(0.94 0.03 150)"
  raised-light: "oklch(0.92 0.03 150)"
  rule-light: "oklch(0.8 0.03 155)"
  edge-light: "oklch(0.6 0.03 155)"
  ink-light: "oklch(0.22 0.015 160)"
  muted-light: "oklch(0.45 0.02 155)"
  gutter-light: "oklch(0.48 0.06 155)"
  oxide-light: "oklch(0.53 0.15 42)"
  oxide-strong-light: "oklch(0.47 0.14 40)"
  oxide-wash-light: "oklch(0.53 0.15 42 / 0.1)"
  on-oxide-light: "oklch(0.975 0.008 120)"
  danger-light: "oklch(0.5 0.18 25)"
  danger-wash-light: "oklch(0.95 0.03 25)"
  danger-edge-light: "oklch(0.75 0.09 25)"
typography:
  headline:
    fontFamily: "Martian Mono Variable, ui-monospace, SFMono-Regular, Menlo, Consolas, monospace"
    fontSize: "1.375rem"
    fontWeight: 760
    lineHeight: 1.2
    letterSpacing: "-0.01em"
    fontVariation: "\"wdth\" 112.5"
  title:
    fontFamily: "Martian Mono Variable, ui-monospace, SFMono-Regular, Menlo, Consolas, monospace"
    fontSize: "0.9375rem"
    fontWeight: 700
    lineHeight: 1.55
    fontVariation: "\"wdth\" 100"
  body:
    fontFamily: "Martian Mono Variable, ui-monospace, SFMono-Regular, Menlo, Consolas, monospace"
    fontSize: "0.875rem"
    fontWeight: 400
    lineHeight: 1.55
    fontFeature: "\"tnum\""
    fontVariation: "\"wdth\" 100"
  label:
    fontFamily: "Martian Mono Variable, ui-monospace, SFMono-Regular, Menlo, Consolas, monospace"
    fontSize: "0.8125rem"
    fontWeight: 400
    lineHeight: 1.2
    fontVariation: "\"wdth\" 100"
  gutter:
    fontFamily: "Martian Mono Variable, ui-monospace, SFMono-Regular, Menlo, Consolas, monospace"
    fontSize: "0.75rem"
    fontWeight: 400
    fontFeature: "\"tnum\""
rounded:
  sheet: "2px"
spacing:
  xs: "0.25rem"
  sm: "0.5rem"
  md: "0.75rem"
  lg: "1.25rem"
  xl: "1.75rem"
  gutter: "3.25ch"
components:
  button:
    backgroundColor: "transparent"
    textColor: "{colors.ink}"
    typography: "{typography.label}"
    rounded: "{rounded.sheet}"
    padding: "0.375rem 0.75rem"
    height: "2.25rem"
  button-hover:
    backgroundColor: "{colors.raised}"
    textColor: "{colors.ink}"
  button-primary:
    backgroundColor: "{colors.oxide}"
    textColor: "{colors.on-oxide}"
    typography: "{typography.label}"
    rounded: "{rounded.sheet}"
    padding: "0.375rem 0.75rem"
    height: "2.75rem"
  button-primary-hover:
    backgroundColor: "{colors.oxide-strong}"
    textColor: "{colors.on-oxide}"
  button-row:
    backgroundColor: "transparent"
    textColor: "{colors.muted}"
    typography: "{typography.label}"
    padding: "0.25rem 0.5rem"
    height: "2rem"
  button-row-danger-hover:
    backgroundColor: "{colors.danger-wash}"
    textColor: "{colors.danger}"
  filter-segment:
    backgroundColor: "transparent"
    textColor: "{colors.muted}"
    typography: "{typography.label}"
    rounded: "0"
    height: "2.25rem"
  filter-segment-active:
    backgroundColor: "{colors.oxide-wash}"
    textColor: "{colors.oxide}"
  theme-switcher:
    backgroundColor: "transparent"
    textColor: "{colors.muted}"
    rounded: "0"
    padding: "0.25rem 0.5rem"
    height: "1.875rem"
  theme-switcher-active:
    backgroundColor: "{colors.raised}"
    textColor: "{colors.ink}"
  input:
    backgroundColor: "{colors.band}"
    textColor: "{colors.ink}"
    typography: "{typography.body}"
    rounded: "{rounded.sheet}"
    padding: "0.5rem 0.75rem"
    height: "2.75rem"
  listing-row:
    backgroundColor: "{colors.ground}"
    textColor: "{colors.ink}"
    typography: "{typography.body}"
    padding: "0.5rem 0.5rem 0.5rem 0"
  listing-row-even:
    backgroundColor: "{colors.band}"
  listing-row-hover:
    backgroundColor: "{colors.raised}"
  checkbox-checked:
    backgroundColor: "{colors.oxide}"
    rounded: "{rounded.sheet}"
    size: "1.125rem"
---

# Design System: Todo Rust

## Overview

**Creative North Star: "The Green-Bar Listing"**

The task list is a printed program listing on continuous-feed green-bar paper, rendered dark. Every task is a numbered line, alternate lines carry a faint green band, and the window itself is the sheet: no card, no floating container, no backdrop behind the content. The listing sits in a single centered column capped at 46rem and runs edge to edge of that column, framed by one hairline.

One face does all the work. Martian Mono Variable, bundled locally, sets the title wide, the work at normal width, and, when the window is docked narrow, the work condensed so titles keep their line. Color is almost entirely green-tinted neutrals; a single warm oxide is held back for the one live thing on screen. Depth comes from tonal steps and hairlines, never from shadow.

Dark is the primary theme. A light theme maps to the literal paper: pale ground, pale green bands, dark ink, a deeper oxide. It is the same system with re-pointed tokens, not a separate design. The theme is chosen in the header (System, Dark, Light); System follows `prefers-color-scheme`.

**Key Characteristics:**
- Numbered lines in a left gutter, alternate rows banded.
- One monospace family, three widths (112.5 title, 100 work, 75 docked work).
- Oxide reserved for primary action, focus, caret, active filter and checked state.
- Square 2px corners, hairline rules, no shadows, no cards.
- Quiet at rest: row actions read muted until pointed at or focused.

## Colors

Green-tinted near-black neutrals with one warm rust accent and a separate danger red that only appears on intent.

### Primary
- **Oxide** (`oxide`): the one live thing. Fills the Add button and the checked checkbox, draws the 2px focus outline, colors the text caret and the selection background, and tints the active filter segment (text, wash and a 2px inset underline). Hover on the Add button steps to **Oxide Strong** (`oxide-strong`). **Oxide Wash** (`oxide-wash`) is the active-filter fill only. **On Oxide** (`on-oxide`) is the text and checkmark color on oxide fills.

### Tertiary
- **Signal Red** (`danger`): destructive intent and failure. Error text, the Delete action on hover or keyboard focus, the load-error title. Paired with **Danger Wash** (`danger-wash`) for error panels and Delete hover, and **Danger Edge** (`danger-edge`) for their hairline.

### Neutral
- **Listing Ground** (`ground`): page and sheet background; odd rows; checkbox interior.
- **Green Band** (`band`): even rows, input fields, skeleton bars. The green-bar stripe.
- **Raised Band** (`raised`): row and button hover; skeleton pulse target.
- **Dim Rule** (`rule`): hairlines: header rule, listing frame, gutter divider, filter segment dividers, disabled borders, scrollbar thumb.
- **Control Edge** (`edge`): borders of interactive controls (inputs, buttons, filter group, checkbox).
- **Warm Ink** (`ink`): primary text and title.
- **Muted Ink** (`muted`): placeholder, counts, idle row actions, inactive filter labels, completed task text, state details.
- **Gutter Green** (`gutter`): line numbers and the strike-through color on completed tasks.

Each neutral and accent has a `-light` twin. Tokens are written once as `light-dark(<light>, <dark>)` pairs on `:root`, so the active `color-scheme` picks the side:

- **System** (default): no `data-theme` on `<html>`; `color-scheme: dark light` follows `prefers-color-scheme`.
- **Dark / Light:** `:root[data-theme="dark"|"light"]` pins `color-scheme`, which also themes native controls and scrollbars.
- The check-mark image cannot use `light-dark()`, so `--check` swaps to `--check-light` under `[data-theme="light"]` and, for System, under `prefers-color-scheme: light`.
- The choice persists in `localStorage` (`todo-rust:theme`, absent for System). An inline script in `index.html` applies it before first paint, so there is no flash; storage failures fall back to System.

### Named Rules
**The One Live Thing Rule.** Oxide appears only on the primary action, focus, caret, selection, the active filter and checked boxes. It never decorates, never labels a heading, never fills a background panel.

**The Danger On Intent Rule.** Red is never a resting color for an action. Delete sits muted like Edit and turns red only on hover or `:focus-visible`; red at rest is reserved for actual errors.

## Typography

**Display Font:** Martian Mono Variable (with ui-monospace, SFMono-Regular, Menlo, Consolas, monospace)
**Body Font:** Martian Mono Variable, same stack
**Label/Mono Font:** Martian Mono Variable, same stack

**Character:** One technical mono in three widths. The width axis does the hierarchy work a second family would normally do: wide and heavy for the title, normal for reading, condensed when the window is docked.

### Hierarchy
- **Headline** (760, 1.375rem, 1.2, wdth 112.5, -0.01em): the window title only, with a hairline rule beneath. Drops to 1.1875rem when docked but stays wide.
- **Title** (700, 0.9375rem): state headings inside the listing frame (loading, empty, load error).
- **Body** (400, 0.875rem, 1.55, tabular numerals): task titles, input text, counts, state details.
- **Label** (400, 0.8125rem, 1.2): buttons and filter segments; the primary button and the active filter step to 700. Row buttons drop to 0.75rem when docked.
- **Gutter** (400, 0.75rem, tabular, leading-zero): line numbers.

### Named Rules
**The Width Axis Rule.** Hierarchy comes from Martian Mono's `wdth` axis and weight, not from a second family. Under 35rem the work switches to `wdth` 75; the title stays at 112.5.

**The Tabular Rule.** Numerals are tabular everywhere (`font-variant-numeric: tabular-nums` on the root) so counts and line numbers hold their column.

## Layout

A single column, `max-inline-size: 46rem`, centered, padded 1.75rem / 1.5rem / 3rem (top, sides, bottom). Order is fixed: header (title left, theme switcher right, one hairline rule under both; wraps if it must), composer (input plus Add), toolbar, listing frame. Rhythm uses 0.5rem, 0.625rem, 0.75rem and 1.25rem steps; sections separate by 1.25rem.

The toolbar is one grid line: the segmented filter left, a flexible spacer, Clear completed, then the count tight against the right margin. The count is right-aligned tabular text, outboard of its action.

Each listing row is a five-column grid: a 3.25ch gutter holding the line number (right-aligned, divided from content by a hairline that runs the full row height), the checkbox, the title (wraps with `overflow-wrap: anywhere`), Edit, Delete. Rows pad 0.5rem vertically. Loading, empty and error states render inside the same frame, keeping the gutter hairline at 3.25ch so the sheet never changes shape.

**Docked (max-width 35rem):** padding tightens to 1.25rem / 0.875rem / 2rem; work text condenses to `wdth` 75; the filter takes its own full-width line in three equal segments with Clear completed and the count on the line below; row button padding and gaps tighten.

**Coarse pointer:** filter segments, theme segments and row buttons grow to a 2.75rem minimum target.

## Elevation & Depth

Flat. There are no shadows anywhere in the system. Depth is tonal: ground, band, raised step up in lightness within the same green hue, and hairlines (`rule` for structure, `edge` for controls) do the separating. The only `box-shadow` in the build is the active filter's 2px inset underline, which is a rule, not elevation.

### Named Rules
**The Sheet Not Card Rule.** Content sits on the page ground inside a single hairline frame. No floating cards, no lifted surfaces, no backdrop panels.

## Shapes

Square. One radius (2px) on every bordered control and the listing frame, just enough to soften pixel edges. Segments inside the filter group are 0 radius with hairline dividers. Borders are always 1px; the only heavier strokes are the 2px focus outline and the 2px active-filter underline. The checkmark is a square-capped SVG stroke.

## Components

### Buttons
Restrained, outlined, typed in mono.
- **Shape:** 2px corners, 1px `edge` border, transparent fill, 2.25rem minimum height, 0.375rem 0.75rem padding.
- **Primary (Add):** `oxide` fill and border, `on-oxide` text, weight 700, 2.75rem tall, at least 4.5rem wide. Disabled drops to a transparent fill with `rule` border and `muted` text.
- **Hover / Focus:** on fine pointers only, borders go to `ink` and fill to `raised`; primary steps to `oxide-strong`. Transitions are 120ms on background, border and color with `cubic-bezier(0.16, 1, 0.3, 1)`. Pressing nudges down 1px. Focus is a 2px `oxide` outline at 2px offset. Reduced motion removes the transition and the nudge.
- **Row actions (Edit, Delete):** borderless at rest, `muted` text, 2rem tall, compact 0.25rem 0.5rem padding. Delete turns `danger` on hover (with `danger-wash` fill and `danger` border) or keyboard focus.

### Chips (segmented filter)
- **Style:** one bordered group (1px `edge`, 2px radius) of three square segments divided by `rule` hairlines; labels `muted`.
- **State:** the pressed segment (`aria-pressed="true"`) takes `oxide-wash` fill, `oxide` text at 700 and a 2px inset `oxide` underline. Unpressed segments hover to `raised` with `ink` text.

### Theme switcher (header)
- **Style:** a compact segmented group (System, Dark, Light) beside the title: 1px `rule` border, 2px radius, `rule` dividers, 0.75rem labels in `muted`, 1.875rem tall, 0.25rem 0.5rem padding. Quieter than the filter: it is a setting, not the work.
- **State:** the pressed segment takes `raised` fill and `ink` text at 700, never `oxide` (The One Live Thing Rule). Unpressed segments hover to `band` with `ink` text.
- **Accessibility:** `role="group"` with `aria-label="Theme"`, `aria-pressed` buttons, the standard `oxide` focus outline.

### Inputs / Fields
- **Style:** `band` fill, 1px `edge` border, 2px radius, 0.5rem 0.75rem padding, `ink` text, `muted` placeholder at full opacity, `oxide` caret. Composer is 2.75rem tall; the inline rename field spans the title and Edit columns with tighter vertical padding.
- **Focus:** border turns `oxide` with a 1px `oxide` outline at 0 offset.
- **Disabled:** while the list is not ready the composer fieldset disables and the field border turns dashed.

### Checkbox
- **Style:** native checkbox with `appearance: none`, 1.125rem square, 1px `edge` border, `ground` fill.
- **Checked:** `oxide` fill and border with an `on-oxide` SVG checkmark that scales in (180ms background-size). Hover on an unchecked box shows an `oxide` border.

### Listing (signature component)
The green-bar sheet. A 1px `rule` frame, 2px radius, CSS-counter line numbers (`decimal-leading-zero`) in `gutter` color, hidden from assistive tech via the `content: counter(...) / ""` alt-text form. Even rows are `band`; any row hovers to `raised`. Completed rows set the title in `muted` with a 1px line-through in `gutter`.

### State panel
Loading, empty and error states replace the rows inside the same frame: minimum 8.5rem tall, left-aligned, keeping the gutter hairline. Loading shows two `band` skeleton bars pulsing to `raised` (1.4s, alternate; off under reduced motion). Error swaps to `danger-wash` ground, `danger-edge` frame and hairline, a `danger` title, and a plain Retry button. The inline action error above the composer uses the same danger trio.

## Do's and Don'ts

### Do:
- **Do** number every task line in the left gutter with a CSS counter and keep the numbers out of the accessibility tree.
- **Do** band alternate rows with `band` and keep the whole listing inside one 1px `rule` frame.
- **Do** keep Martian Mono for everything and use the `wdth` axis (112.5 title, 100 work, 75 docked) for hierarchy.
- **Do** reserve `oxide` for the primary action, focus, caret, selection, active filter and checked state.
- **Do** keep row actions muted at rest and reveal Delete's `danger` only on hover or focus.
- **Do** render loading, empty and error states inside the listing frame, gutter hairline intact.
- **Do** re-point the same tokens for the light theme rather than designing separate light components; theme selection only changes `color-scheme`.

### Don't:
- **Don't** put the list in a centered white or raised card with rounded rows; the window is the sheet.
- **Don't** add shadows or lifted surfaces; depth is tonal steps and hairlines.
- **Don't** introduce a second typeface or fall back to Inter or a system UI face.
- **Don't** use `oxide` decoratively, on headings, or as a panel fill.
- **Don't** show red on an action at rest.
- **Don't** round corners beyond 2px.
