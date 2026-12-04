# Todo Rust

Desktop todo-list app built with [Tauri v2](https://tauri.app/) (Rust) and React + TypeScript (Vite).

## Architecture

All business rules live in Rust; React only renders state and invokes commands.

- `crates/todo-core`: pure Rust library with a hexagonal layout
  - `domain`: `Task` entity and `TaskTitle` value object (trimmed, non-empty, max 200 chars)
  - `ports`: `TaskRepository` trait
  - `application`: `TodoService` use cases (list, add, toggle, rename, delete, clear completed)
  - `infrastructure`: `JsonFileRepository` and `InMemoryRepository` adapters
- `src-tauri`: Tauri shell exposing the use cases as commands; tasks are stored in
  `<app data dir>/tasks.json`
- `src`: React UI (`api/` typed `invoke` wrappers, `features/todos/` container and presentational components)

## Prerequisites

- Rust (stable), Node.js and pnpm
- Linux system dependencies:

  ```sh
  sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev pkg-config
  ```

  For other platforms see <https://tauri.app/start/prerequisites/>.

## Run

```sh
pnpm install
pnpm tauri dev
```

## Test and build

```sh
cargo test -p todo-core   # domain, service and repository tests
pnpm build                # type-check and bundle the frontend
pnpm tauri build          # desktop bundle
```
