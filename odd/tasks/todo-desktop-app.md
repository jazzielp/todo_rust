# Feature: todo-desktop-app

## Objective
Desktop todo-list application built with Tauri v2 (Rust backend) and React + TypeScript (UI).

## Problem / Why
The user wants to practice Rust by building a desktop app, reusing their React experience for the UI.

## Scope
- Cargo workspace with a pure domain crate (`crates/todo-core`) and the Tauri app (`src-tauri`).
- Hexagonal layout: domain (`Task`, `TodoList`), application service, `TaskRepository` port, JSON file adapter.
- Tauri commands as inbound adapters: list, add, toggle, rename, delete, clear completed.
- React UI (container/presentational): input, list, item, filter (all/active/completed).

## Constraints
- Business rules live in Rust only; React renders state and dispatches commands.
- Artifacts in English. Package manager: pnpm.
- Linux system deps for Tauri (webkit2gtk-4.1, pkg-config, ...) are NOT installed and need sudo:
  `src-tauri` cannot be compiled in this environment until the user installs them.

## Tasks
- [x] T1 Scaffold Tauri v2 + React TS project and Cargo workspace — route: delegated (writer trigger: 2+ non-trivial files)
- [x] T2 `todo-core` domain + service + port + JSON repository with tests (TDD) — route: delegated
- [x] T3 Tauri commands wiring `todo-core` with app-data JSON storage — route: delegated
- [x] T4 React UI (container/presentational) using typed `invoke` API — route: delegated

## Acceptance criteria
- `cargo test -p todo-core` passes.
- `pnpm build` (tsc + vite) passes.
- `cargo check` on `src-tauri` passes once system deps are installed (known environmental failure until then).

## Checks
- `cargo test -p todo-core`
- `pnpm build`
- `cargo check --manifest-path src-tauri/Cargo.toml` (expected to fail: missing webkit2gtk system deps)

## Delivery
- Strategy: ask-on-risk. Forecast ~600 authored lines (scaffold excluded); chain strategy to be asked before any PR.
- Branch: `feat/todo-desktop-app`.

## Progress / Evidence
- T1 `8ef6830` chore: scaffold tauri v2 app with react and typescript. `create-tauri-app` 4.7.5 (react-ts, pnpm), root Cargo workspace (`src-tauri`, `crates/todo-core`), product name "Todo Rust". `pnpm install` ok; `pnpm build`: built ok. `.vscode/` from the template dropped (outside authorized surfaces).
- T2 `e8cb5fa` feat(core): add todo domain, service and json repository. RED: `cargo test -p todo-core` -> 22 failed, 1 passed (`todo!()` stubs). GREEN: 23 passed, 0 failed. `cargo clippy -p todo-core --all-targets`: no warnings.
- T3 `5b95c89` feat(tauri): expose todo commands to the frontend. `Mutex<TodoService<JsonFileRepository>>` managed in `.setup`, storage `app_data_dir()/tasks.json`; `greet` removed. `cargo check -p todo-rust` -> known environmental failure: `failed to run custom build command for libdbus-sys v0.2.7` (pkg-config / system libs missing). Tauri APIs checked against v2 docs (state management, `Manager::path`).
- T4 `c695f04` feat(ui): add todo list interface. Typed `src/api/tasks.ts`, `TodoContainer` + presentational `TaskInput`, `TaskList`, `TaskItem`, `TaskFilter`; template assets removed; README with run instructions. `pnpm build`: built ok.
- Authored lines (lockfiles excluded, scaffold included): ~1040 added / 144 deleted across T1-T4.

## Next step
Install Linux system deps (see README), then run `cargo check -p todo-rust` and `pnpm tauri dev` to validate the desktop shell end to end. Delivery strategy (chain vs single PR) still to be decided before any PR.
