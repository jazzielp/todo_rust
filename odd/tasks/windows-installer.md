# Feature: windows-installer

## Objective
Ship a Windows installer for Todo Rust, built by GitHub Actions, with a custom app icon.

## Problem / Why
Development happens in WSL2, which can only produce Linux bundles. The user runs Windows, so the
installer must be built on a Windows runner. The bundled icons are still the Tauri template defaults.

## Scope
- Custom icon that matches the terminal visual world (`DESIGN.md`), generated for every size with `pnpm tauri icon`.
- GitHub Actions workflow on `windows-latest` producing `.msi` and NSIS `.exe` installers and attaching
  them to a draft GitHub Release.
- Out of scope: code signing, auto-updater, macOS/Linux bundles.

## Constraints
- Icon source kept in the repo (SVG) so it can be regenerated.
- Workflow actions use major-version tags (`dtolnay/rust-toolchain@stable` follows the stable channel); SHA pinning is a deferred hardening suggestion.
- Pushing, tagging and running the workflow remain the user's decisions.
- Artifacts in English; Conventional Commits, no AI attribution.

## Tasks
- [x] T1 — Custom icon: SVG source + generated `src-tauri/icons/*` (route: delegated writer; trigger: design + generated asset set)
- [x] T2 — `.github/workflows/release-windows.yml` (route: same writer)
- [x] T3 — Fix review warnings + set identifier `dev.jazzielp.todorust` (route: inline; one mechanical workflow edit + one-line config, already understood)

## Acceptance criteria
- Icon reads clearly at 16–32px and at large sizes; fits the terminal identity.
- `pnpm tauri icon` output replaces the template icons; `pnpm build` and `cargo check` still pass.
- Workflow triggers on `v*` tags and manual dispatch; builds on Windows; uploads installers to a draft release.

## Checks
- `pnpm build`; `cargo check -p todo-rust` (src-tauri)
- Rendered review of the icon at small and large sizes
- Workflow YAML validated (actionlint if available, otherwise structural review)

## Delivery
Strategy: ask-on-risk; single PR / fast-forward to main on user request.

## Progress / Evidence
- Branch `feat/windows-installer` created from `main` (`8b1baa1`).

- T1 done in `c9c3a89` (`feat(tauri): add custom app icon`). Source `src-tauri/icons/icon.svg`: green-black
  ground tile, one green-bar band, hairline frame, ink prompt caret `>` and oxide check. Generated with
  `pnpm tauri icon src-tauri/icons/icon.svg` (SVG accepted, no PNG intermediate); android/ios outputs removed;
  `bundle.icon` unchanged (all listed files exist). Rendered review at 16/24/32/48/128/512 on dark and light
  backgrounds: caret and check stay separate and legible at 16px.
- T2 done in `621c7c7` (`ci: build windows installer with github actions`): `release-windows.yml` (tags `v*` +
  `workflow_dispatch`, `windows-latest`, pnpm 12, Node LTS, Rust stable, rust-cache on root workspace,
  `tauri-action@v0` draft release `v__VERSION__`, upload-artifact fallback from `target/release/bundle`),
  README "Releasing" section.
- Checks: `pnpm build` passed; `cargo check -p todo-rust` passed; `actionlint` clean.
- Not run: the workflow itself (push/tag are user decisions).

- RDD: assess high (`high_risk`, shell in workflow); consent granted; four-lens review approved and
  acknowledged (lineage `review-b57771ced0027634`, authority burned). Non-blocking findings:
  - Warning (resilience + reliability): no check that the pushed `v*` tag matches the app version; a tag
    without a version bump publishes to the old version's release.
  - Warning (reliability): manual dispatch from any branch reuses the existing version release and can replace its installers.
  - Warning (reliability): the artifact upload "fallback" has no `if: always()`, so it is skipped when publishing fails.
  - Suggestion (risk): pin actions to commit SHAs or split build from a minimal-permission publish job.
  - Suggestions (readability): README wording on artifacts for manual runs; constraint text vs `rust-toolchain@stable`.

- T3: tag push now verified against `tauri.conf.json` version; manual dispatch is build-only (empty
  `tagName`/`releaseName`, confirmed in tauri-action docs: omitting them makes the action build-only);
  artifact upload runs with `if: !cancelled()`; README wording fixed. Identifier changed to
  `dev.jazzielp.todorust`; local WSL `tasks.db` copied from the old data dir (old copy kept).
  Checks: `actionlint` clean; `cargo check -p todo-rust` passed.
- Deferred: pin actions to SHAs / split publish job (risk suggestion).
- RDD on T3 (`48959d4`): high risk; consent granted; four-lens review approved and acknowledged, authority burned.
  Only suggestions: the identifier change has no in-app data migration (accepted: single dev machine,
  data copied by hand; Windows has no prior install).

## Next step
User: push and run the workflow (manual dispatch to test, then tag `v0.1.0`); test the installer on Windows.
