# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users
A single developer (the author) who keeps the app open beside the editor and terminal while programming.
They jot down work-day tasks quickly and check them off without leaving the coding flow.

## Product Purpose
Todo Rust is a personal desktop task list (Tauri v2 + React, Rust core) for capturing and closing the small
tasks that come up while coding. Success means adding, completing and clearing a task takes seconds and
feels at home next to developer tools.

## Operating Context
- Runs as a desktop window, usually small and docked next to an editor or terminal.
- Used many times a day in short bursts; keyboard-first input matters.
- Data is stored locally in SQLite (`tasks.db` in the app data directory); no accounts, no sync.

## Capabilities and Constraints
- Add, rename, toggle, delete tasks; filter all / active / completed; clear completed.
- Loading, empty and error states exist and must be preserved.
- Frontend: React + TypeScript + Vite; plain CSS in `src/App.css`. Assets must be bundled locally
  (desktop app, may run offline), so no runtime font CDNs.
- UI copy is in English.

## Brand Commitments
- Name: "Todo Rust".
- Character chosen by the user: terminal / technical — a tool for developers, at home beside a terminal.

## Evidence on Hand
No logo, screenshots, testimonials or other brand assets exist. Do not fabricate any.

## Product Principles
1. Speed over ceremony: capturing a task must never interrupt the coding flow.
2. Keyboard first, mouse welcome.
3. Quiet when idle: the list should not compete with the editor for attention.
4. Honest state: loading, empty and error states are always explicit.
