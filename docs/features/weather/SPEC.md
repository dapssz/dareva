# DAREVA — Weather Dashboard V1

**Status:** planning / proposed design; not implemented or tested.

**Workflow:** Codex plans → Antigravity implements → Codex reviews, tests, benchmarks and pushes to `DEVELOPMENT` only.

## Goal

Promote the existing small Weather widget into a dedicated native island tab. The provided reference communicates the desired information hierarchy: current temperature, condition, range and four days of forecast. Dareva uses its own palette, card structure, gauge style and native tab navigation, rather than replicating the closed-source interface.

![Original Weather Dashboard mockup; sample data](assets/weather-dashboard.png)

All screenshot temperatures and locations are illustrative, not live forecasts.

## Deliverables

- [DESIGN.md](DESIGN.md) — layouts, states, interaction, motion.
- [ARCHITECTURE.md](ARCHITECTURE.md) — implementation order, data and code flow, migrations.
- [TEST_PLAN.md](TEST_PLAN.md) — checks, resource budgets and review gate.
- [ANTIGRAVITY_PROMPT.md](ANTIGRAVITY_PROMPT.md) — coding handoff.

## Scope

| Feature | Requirement |
|---|---|
| Dedicated tab | Weather standalone; Widgets retains Drives and Timer. No duplicated weather state. |
| Current conditions | Location, current temperature, condition, feels-like, today's low/high and current position in range. |
| Four-day forecast | Today, Tomorrow, next two days; low/high, condition icon, comparable range bars; labels use location-local dates. |
| Search city | Existing native text field and Open-Meteo geocoding, disambiguated results and persisted selection; no GPS, no every-keystroke requests. |
| Units | Existing Auto / °C / °F preferences; switching does not fetch. |
| Refresh | Initial visible open, stale-cache reopen, explicit refresh; no always-on Weather polling. |
| States | Setup, searching, selecting, loading, ready, stale, offline, no results, partial data. |
| Animation | Existing compositor transitions; optional finite gauge/bar reveal if scheduler stops correctly. |
| Integration | Preserve existing island dimensions, dock, timer, drives, media, Worship (if present), native config, themes, locale and DPI. |

## Constraints

- Native Rust, existing Direct2D/DirectWrite/Windows Composition. No new runtime crates, API provider, WebView, bitmap icon packs, GPS, weather database, separate process or global island-size increase.
- Only one Report and bounded candidate list; no embedded mockup in executable. Network data only when opened/explicitly requested; archived same-city report may be stale when offline.
- No hourly forecast, radar, particles, repeating weather animation, or new collapsed weather status in V1.
- Keep `widgets.place` and `widgets.units` compatibility; a standalone tab is a proposed design decision, not an implementation already approved.
- Local planning copy has pending Worship changes and may differ from remote `DEVELOPMENT`. Antigravity must inspect actual checkout, never discard those changes or bundle unrelated modifications. Codex owns final validation and push.

Release gate: tests, native screenshot review, diff review, measured baseline-vs-candidate resource usage and explicit report of any blockers.
