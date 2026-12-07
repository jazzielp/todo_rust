---
version: 1
slug: "src-features-todos-todocontainer-tsx"
primary_target: "src/features/todos/TodoContainer.tsx"
related_targets: ["src/App.css"]
---

# Surface: task list (main window)

Mode: Operate. One window, docked narrow (~400px) beside editor and terminal; also used ~900px wide.
Task: add, toggle, rename, delete, filter, clear completed in seconds, keyboard-first. States: loading, load error, action error, empty (per filter), editing, completed.
Constraints: container-presentational split, standard web controls, local font, WCAG AA, reduced motion.
Pinned by user: terminal / technical character, dark-first, monospace, high contrast. Old look (Inter, GitHub grays, white card on gray) is the anti-reference.

## Direction contract

THESIS: The task list is a printed program listing on continuous-feed green-bar paper, rendered dark: every task is a numbered line, alternate lines carry a band, and the page is the whole window. Refuses the centered white card with rounded rows.

OWN-WORLD: Green-tinted near-black ground (oklch 0.17 0.012 160), one-step lighter green band on alternate rows, warm off-white ink, hairline rules in dim green. Martian Mono variable (bundled) for everything: wide width for the title, normal width for work. Square corners (2px), no shadows, no cards. Oxide rust (oklch ~0.70 0.15 45) is reserved for the one live thing: primary Add, focus ring, caret, active filter, checked boxes.
Raise (orienteering map): the accent is reserved, never decorative, like the course purple.
Raise (cassette j-card): counts are right-aligned tabular numerals tight against the margin.
Raise (factory catalog sleeve): every entry carries its number in strict sequence (CSS counter gutter, hidden from assistive tech).

STORY: At a glance the developer sees how many tasks are left and which line is which; types a task, hits Enter, ticks lines off, and clears the done ones without reaching for the mouse.

FIRST VIEWPORT: Top-left title "Todo Rust" in wide mono with a hairline rule under the header; full-width composer input with an oxide Add button on its right; one toolbar line with the All/Active/Completed segmented filter, the right-aligned count and Clear completed; then the listing frame: left gutter of line numbers, checkbox, title, compact Edit/Delete; alternate rows banded. States render inside the same listing frame.

FORM: grounded candidate 6 of 7 (line-printer green-bar listing), seed:db18441a905b9c86. Light theme via prefers-color-scheme maps to the literal paper (pale ground, pale green bands, dark ink).

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
