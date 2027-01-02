# Weather V1 — Codex testing and benchmark gate

[← Specification](SPEC.md)

**Status:** plan, no execution or measured results yet.

## Acceptance criteria

| Test | Expected |
|---|---|
| First open without city | Setup/search, no made-up weather. |
| City selection | Disambiguated matches, Enter/Escape, persists selected city. No-match vs offline distinguishable. |
| Fast A→B→A or disable/re-enable | Old responses ignored; no unbounded workers. |
| Fresh reopen | One initial forecast chain, reuse cache <30 min; no duplicate after rapid open/close. |
| Manual refresh/stale reopen | Same location throttle ≥20s and no duplicate in-flight. |
| Offline after successful report | Mark stale and show retry; no other city old values. |
| Date/locality | Today based on provider city date, correct when PC differs; leap/month/year rollover. |
| Invalid/partial provider data | No panics, placeholders for missing forecast slots, no false Today. |
| Gauge and bars | Clamping, negative temps, flat range, outside bounds, common domain, missing and malformed data. |
| Units | Auto/°C/°F accurate and persisted, no request; same geometry. |
| Config migration | Old Widgets enabled → add Weather once, disabled Widgets → preserve opt-out; current-version opt-out and Worship preferences/order unchanged. |
| Drives and Timer | Original display and timer completion/notification/collapsed priority while visiting Weather, closing or disabling Weather. |
| Visuals | Native captures at widths 520/560/800, minimum allowed height, hanging/normal notch, themes, 100/150/200% DPI, long names, RTL. Check text/controls fit. |
| Motion | Existing transitions smooth, optional reveal ends; reduced motion final state. |
| Inactive/disabled | No new Weather requests or repeating ticks, no new persistent disk data. Previously started network calls may complete safely. |
| Locales | All new keys and translations pass existing key validation. |

## Automated and manual tests

- Pure fixture tests: math, JSON arrays with missing/invalid/duplicated/unordered dates, unit conversion, edge values, parsing and date selection; no real network in unit tests.
- Request/controller tests: concurrency, throttle, first request/new city, stale correlation IDs, cancellation, disable/recreate. Config migration tests against actual branch version.
- Native picture tests following project screenshot helpers (`shot::tab`, `NP_WIDTH` if supported by checkout). Inspect visuals. Read ignored tests before running; some may touch real PC. Actual live request test only if environment/provider permits; report limitations.
- Read `AGENTS.md`/`CLAUDE.md`. Use configured Rust/MSVC environment and writable build target. Do not assume owner's paths work in runner or install into user's existing app.

```powershell
cargo fmt --check
cargo check --locked
cargo test --locked --quiet
cargo build --release --locked
```

Use documented locale regeneration (`NP_WRITE_KEYS=1 cargo test keys_txt`) if needed. Separate pre-existing fmt/test failures from regression; do not format unrelated files. Match baseline/candidate release flags and packaging path. Never compare release vs debug.

## Proposed incremental budgets (not measured)

| Metric | Target |
|---|---|
| Runtime crates added | 0 |
| Release executable | ≤ +150 KiB |
| Collapsed resting private bytes | ≤ +2 MiB average |
| Stable visible private bytes | ≤ +5 MiB average; record peak |
| Collapsed normalized CPU | ≤ +0.10 percentage points average |
| Stable visible normalized CPU | ≤ +0.20 pp average; target total ≤0.5% if baseline permits |
| Idle Weather ticks/fetches | 0 repeating ticks, 0 new fetches while inactive/disabled |
| Storage / network | No disk weather database, no fetch on redraw or keypress, ≤1 in-flight per request type |

These are proposed targets relative to an identical baseline, not total-RAM guarantees. Measure executable bytes, private bytes and private working set where possible; CPU normalized across logical processors. Record OS, hardware, toolchain, flags, mode/feature toggles and baseline/candidate workload. Compare existing Widgets forecast to candidate Weather ready using same city; note change in displayed content. Measure 15s rest after collapse, then 60s samples ×3; collapsed idle, expanded ready, inactive, disabled, city refresh and timer active. Record mean and peak, network/tick counts, actual screenshots and input responsiveness. Avoid differing background workloads; do not embed docs PNG into executable.

## Review / push

Codex confirms branch/base and actual diff, reviews tests/coverage, records commands/output, screenshots, measured baseline/candidate deltas and risks. If tools are blocked or budget fails, report and resolve or request an explicit exception; do not present a planned test as passing. Only after gate passes or accepted exception, commit appropriate changes and push DEVELOPMENT. Never merge main or release automatically. Do not change installed user data without approval.
