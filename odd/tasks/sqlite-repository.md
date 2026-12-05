# Feature: sqlite-repository

## Objective
Persist tasks in a local SQLite database instead of a JSON file.

## Problem / Why
The JSON file adapter rewrites a whole file per change. A SQLite database is the next learning step, and the
hexagonal `TaskRepository` port lets us swap storage without touching the domain, service or UI.

## Scope
- New `SqliteRepository` adapter in `crates/todo-core` (rusqlite, bundled SQLite).
- Keep the current snapshot port (`load` / `save`); `save` replaces all rows inside one transaction.
- Wire the Tauri app to `tasks.db` in the app data directory.
- Out of scope: migrating existing `tasks.json` data, granular port operations.

## Constraints
- Parameterized queries only (`?N` + `params!`); never build SQL with `format!`.
- Domain and service stay unchanged.
- Artifacts in English; Conventional Commits, no AI attribution.

## Tasks
- [x] T1 — `SqliteRepository` adapter + `RepoError::Database` + tests (route: delegated writer; trigger: 2+ non-trivial files)
- [x] T2 — Wire `src-tauri` to `SqliteRepository` (route: delegated writer, same worker)

## Acceptance criteria
- Save then load roundtrips tasks (id, title, completed, order preserved).
- Saving replaces previous rows (deleted tasks disappear).
- A title containing SQL (`x'); DROP TABLE tasks; --`) is stored verbatim and the table survives.
- Parent directories are created when missing.
- Tauri app builds against the new adapter.

## Checks
- `cargo test -p todo-core`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo check -p` (src-tauri package)

## Delivery
Strategy: ask-on-risk. Forecast ~200 authored lines, single PR.

## Progress / Evidence
- Branch `feat/sqlite-repository` created from `feat/todo-desktop-app`.
- T1 `7b2dbaa` feat(core): add sqlite task repository — RED observed on `todo!()` stubs, then GREEN.
  Load rebuilds tasks through `pub(crate) Task::restore`. Schema: position, id (PK), title, completed.
- T2 `88520f3` feat(tauri): persist tasks in sqlite — storage file `tasks.db`, no JSON migration.
- Checks: `cargo test -p todo-core` 29 passed (parent re-ran it); `cargo clippy --workspace --all-targets -D warnings` clean;
  `cargo check` (src-tauri) ok.
- Review assess (base `48b67a9`, committed-only, untracked `.atl/` excluded): risk medium, 300 changed lines,
  `review_due: false` (`under_budget`). The slice is still pending review.

## Next step
Run the Tauri app manually to confirm persistence, then open a PR (user decision). The `main` branch does not exist yet.
