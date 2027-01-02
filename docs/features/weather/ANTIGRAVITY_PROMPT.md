# Antigravity handoff — DAREVA Weather V1

Copy this prompt and provide the entire `docs/features/weather/` folder, including `assets/weather-dashboard.png`.

---

You are the implementation agent for DAREVA, a native Windows notch based on PixelPerch (Rust). Implement Weather Dashboard V1 using the attached project-local specification and original visual mockup.

Read the project's AGENTS.md and CLAUDE.md first. Inspect actual repo root, branch, base commit, working tree, and existing changes; expected integration branch DEVELOPMENT. Do not reset, destructively switch, overwrite pending work (including Worship), or stage/commit/push. If competing changes are ambiguous, report before modifying.

Read SPEC.md, DESIGN.md, ARCHITECTURE.md, TEST_PLAN.md and assets/weather-dashboard.png in this folder. Use these as the implementation and acceptance criteria. Keep the original Dareva visual identity instead of reproducing the closed-source reference.

Implementation order:
1. Extract the existing Weather owner out of Widgets into a dedicated native Weather tab; native registry/settings, layout and conditional config migration. Keep Drives and Timer fully functioning, preserve persisted settings and unrelated work. Check actual panel schema version and coordinate Worship if present.
2. Reuse existing Open-Meteo provider, native city picker and native sky icons. Add robust city selection, cache/retry, request-generation safety, bounded concurrency, local-date forecast parsing, partial/offline/stale states and existing unit preferences.
3. Implement the distinct two-card UI: current temperature gauge, feels-like, daily range and four forecast rows with shared normalized temperature scale. Header location, refresh and units controls; native theme, responsive geometry, i18n/RTL. Existing native island motion, optional finite reveal only if it demonstrably stops; otherwise static weather values.
4. Add deterministic math/provider/state/migration tests and native picture tests. Update localization keys and relevant docs. Preserve existing Timer, Drives, dock, music and Worship behavior. Do not rewrite global UI or unrelated files.
5. Return a concise implementation report: changed files, decisions/deviations, actual checks run, known issues, how to exercise Weather and any screenshots available. Do not claim unrun tests or measurements.

Strict constraints: zero new runtime crates, WebView, copied proprietary UI assets, weather database, GPS, extra weather provider, always-on polling or looping GPU effects. No network in draw or per keystroke. Async worker/event lifecycle must prevent stale A→B→A and disable/re-enable responses; no new work when hidden/inactive/disabled. Reuse native config dimensions and existing renderer. Keep mockups in docs only. Optimize against the incremental budgets in TEST_PLAN.md; report measured results only when actually measured.

Local fast checks during implementation are allowed. Codex owns final code review, full tests, release build/performance comparison, commit and push to DEVELOPMENT. Do not merge main, install, release, publish or push. Stop when the working diff is ready for Codex.

---
