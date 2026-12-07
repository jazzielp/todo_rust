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

## Releasing

Windows installers (`.msi` and NSIS `.exe`) are built by GitHub Actions on a Windows runner
(`.github/workflows/release-windows.yml`), since WSL/Linux can only produce Linux bundles.

1. Bump the version in `src-tauri/tauri.conf.json`. Keep `package.json` and `src-tauri/Cargo.toml`
   on the same version. The workflow fails if the pushed tag is not `v<version>`.
2. Commit, then tag and push the tag:

   ```sh
   git tag v0.2.0
   git push origin v0.2.0
   ```

3. When the workflow finishes, open the repository's **Releases** page: a draft release
   `Todo Rust v0.2.0` holds the installers. Review it and publish it.

Every run also attaches the installers to the run as the `todo-rust-windows-installers` artifact.
The workflow can be started by hand (**Actions → Release (Windows) → Run workflow**); manual runs
only build and upload that artifact, they never create or modify a release.

Installers are not code-signed, so Windows SmartScreen will warn on first run
("More info → Run anyway").
