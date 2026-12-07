# Task list usability
Objective: Make filtering predictable and distinguish initial loading, failure, and empty views without changing task storage.
- [x] UX1 — Keep filters stationary above results; make empty and loading states meaningful and accessible. Preserve existing actions, theme, and API.
Route: delegated; changes span list composition, presentation, and styling. Scope: existing todo list components and App.css. Forecast: 150 authored lines; delivery: ask-on-risk; base: 4d87800.
Checks: verify distinct rendered states, selected filter semantics, keyboard access and responsive layout; pnpm build and git diff --check. No frontend test runner configured.
Evidence: 7014e2a (384 authored lines). Build and diff check passed; mocked IPC in WebKitGTK at 320, 390, 575 and 1440 px verified focus, retry, empty states, wrapping and stable filters. Native storage not exercised.
Next: native committed-slice assessment; no remote delivery.
