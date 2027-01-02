# Weather V1 — Code architecture

[← Specification](SPEC.md)

## Audit / target files

Current local PixelPerch-based planning checkout:

| File | Existing role → change |
|---|---|
| `src/widgets/panel.rs` | WidgetsPanel owns Weather, Drives, Timer, search, cache, popups, hits, one-second visible tick → extract Weather owner, retain timer and drives behavior. |
| `src/widgets/weather.rs` | Existing Open-Meteo geocoding and forecast, Report/DayAhead, temperature conversion, async `find` and `fetch` → reuse and harden parsing/correlation. |
| `src/widgets/sky.rs` | Native vector sky symbols → reuse, including day/night. |
| `src/widgets/weather_panel.rs` | Proposed new WeatherPanel: native Panel trait, state machine, rendering, actions/field. Optional pure layout/math helpers. |
| `src/widgets/mod.rs` | Register new module. |
| `src/panels/mod.rs`, `src/app.rs` | PanelId registry, factory, lifecycle, event dispatch → Weather variant/name/title/glyph and owner. |
| `src/ui/hit.rs`, `src/events.rs` | Weather-specific actions, typing focus, request correlation/outcomes. Ensure correct owner routing. |
| `src/config/mod.rs`, `src/settings/model.rs` | Register/migrate tab; preserve existing place/units config and settings. |
| `src/ui/painter.rs`, `src/ui/blends.rs`, `src/ui/tabs.rs` | Reuse drawing, shared accents, native navigation; avoid changing global renderer unless indispensable. |
| `src/i18n/` | All localized new strings and key manifest. |

Read `AGENTS.md`, `CLAUDE.md` and `docs/footprint.md` before changing source. Actual branch versions may differ: local planning copy includes pending Worship changes. Resolve baseline and avoid overwriting or including unrelated changes.

## Control flow

```mermaid
flowchart TD
    A[Weather enabled and visible] --> B{City selected?}
    B -->|No| C[Edit search field]
    C --> D[Enter / Search]
    D --> E[Async geocoding]
    E --> F[Choose city, persist]
    B -->|Yes| G{Same-city cache fresh?}
    F --> G
    G -->|Yes| H[Render ready]
    G -->|No| I{No request in flight and allowed?}
    I -->|Yes| J[Async forecast via existing net::spawn]
    I -->|No| K[Cached values or loading]
    J --> L{Response matches owner and request?}
    L -->|No| M[Discard stale]
    L -->|Yes| N{Valid report?}
    N -->|Yes| O[Store one report and redraw]
    N -->|No| P[Same-city stale data or error / retry]
    O --> H
```

## Provider and data integrity

Reuse current provider endpoint (already requests `current=temperature_2m,apparent_temperature,weather_code,is_day`, `daily=weather_code,temperature_2m_max,temperature_2m_min`, `timezone=auto`, `forecast_days=4`). No second API. Read existing response `current.time` for city-local current date, using project calendar helpers and full ISO date validation. Forecast slots are today + three dates, not first four arbitrary rows. Dedupe/sort, cap at four slots, keep missing/invalid rows as placeholders. Handle date rollover/leap days and PC vs city's time zone. Reject invalid mandatory/nonfinite current values; invalid range (including low > high) becomes unavailable. Store in Celsius, convert only labels with existing helpers.

Reuse native Field and geocoding candidate list; submit explicitly, distinguish network failure from no match, select disambiguated city/region/country. Keep valid selected identity/coordinates in bounded RAM where useful; when qualified persisted name cannot resolve, surface failure, not another city's forecast. No inferred location or GPS; only user-supplied selection.

Maintain one last successful same-city Report (at most four days), bounded candidates (existing 20 maximum), separate monotonic success and attempt timestamps. Freshness 30 min, retry/manual refresh interval at least 20 sec for same city. First open or new confirmed city can fetch; fresh reopen reuses cache; unit change never fetches; stale on reopen or explicit refresh. No perpetual refresh; continuously open Weather can be refreshed manually. Clear previous city's Report immediately on confirmed location change. Same-city failed refresh retains stale report and last update indication.

Use unique owner and monotonically correlated request IDs (or equivalent) for Weather and Places; match owner, request and current identity, not string alone (A→B→A), including disable/re-enable. At most one forecast and one geocoding worker in flight, coalesce only latest pending intent, dispatch after previous completion only if relevant and visible; coordinate across recreated owners if necessary. No request in draw, on every keystroke or while inactive/closed/disabled. Already-started worker may finish; ignore removed/stale owner, never launch queued work while hidden. Network work on `net::spawn`, event answers via normal UI-thread event routing, no blocking UI.

## Config / integration

- Add `PanelId::Weather` with config name `weather`; default adjacent to `widgets`. Keep existing Widgets ID for remaining Drives/Timer, no persisted ID rename. Keep `[widgets] place`/`units` and current settings write mechanism. Temperature setting remains reachable. Native registry/settings enable Weather independently.
- One-time migration for older panel lists: if Widgets enabled and Weather absent, insert Weather adjacent to Widgets; if Widgets intentionally omitted, do not spontaneously enable Weather. Never duplicate existing Weather, preserve order and explicit latest-version opt-out. Bump actual panel config version once and reconcile Worship migration (planning copy version 3, remote foundation was version 2 when audited); avoid hardcoded version assumptions. Test custom lists and new defaults.
- Preserve Timer completion/reminder/collapsed activity even when visiting Weather, closing the island or disabling Weather. Preserve existing activity priority, dock, music, Worship if present. No unrelated source/config rewrite.
- Update native keyboard/typing hit dispatch and field ownership; close/edit cancellation releases keyboard. Reuse theme, locale and RTL conventions. Read documented i18n key regeneration commands.

## Native performance

- No added runtime dependencies. Only one retained Report, no database or on-disk weather cache; reuse native sky icons. Drawing uses existing Painter/DirectWrite. Mockup belongs in docs, not executable.
- No recurring Weather `tick_ms`; optional finite reveal is acceptable only during visible animation with scheduler demonstrably stopping/re-evaluating; otherwise static render. Existing native compositor transitions suffice.
- Share palette/brush resources or use ~12–24 bounded arc segments. Avoid native Direct2D gradients (upstream notes 256 KiB each), PushLayer, new texture allocation per frame, perpetual spinner or particle simulation. Retain existing memory rest lifecycle.

## Implementation phases

1. Confirm checkout/base and pending work; extract Weather owner and tab while preserving Widgets/Timer/config.
2. Harden provider parsing, city selection, request coordination, cache and state tests.
3. Render native gauge and shared-domain rows, actions, empty/error states, layout/theme/i18n; optional bounded reveal.
4. Add picture/fixture/migration/regression tests; update docs and key manifest; hand working diff and honest report to Codex. Do not commit, push, publish or install.
