# Weather V1 — Visual specification

[← Specification](SPEC.md)

![Original Dareva weather concept](assets/weather-dashboard.png)

The left card emphasizes the current reading; the right card compares the next four days. Native tabs, paired cards, a partially filled jade-to-gold gauge and quiet neutrals establish Dareva's own visual identity. No reference logo, carousel arrows, dot strip or screenshot assets.

## Layout in DIPs

Use the existing island compositor and body rectangle, not a fixed-size new window. Reference mockup: expanded 560 × 260 DIPs, native tab strip around y=0–40, approximate body x=16, y=46, w=528, h=198. Hanging shoulders may reduce width further.

- Header ~24 DIP: Weather heading, explicit refresh, editable city/location chip and units control. Keep native hit regions; ellipsize long location strings.
- Body: two cards separated by 8 DIP, approximately 40% / 60%; corner radius 12 DIP, 10–12 DIP padding, subtle theme-derived backgrounds. Use available height, not fixed pixels.
- Current card: ~120–136 DIP diameter gauge, 270-degree arc with bottom gap, 6–7 DIP stroke, muted track and colored fill to current position. Weather icon, large temperature (34–38 DIP), condition (12–13 DIP), endpoint labels, feels-like. Unit visible in header.
- Forecast card: four evenly spaced rows, ~36–38 DIP each. Day, vector icon, low label, shared-scale bar, right-aligned high label. Today has subtle jade accent. Preserve sufficient space for negatives and Fahrenheit.
- Compact width: trim unnecessary padding and scale gauge, label widths and row spacing first. Validate actual minimum island width (520 DIP nominal, less inside hanging shoulders), minimum configured height, 560 and wide states. No global geometry changes or clipping.
- Color proposal: jade `#70D8B4` and muted warm gold `#E4C36A`; actual theme should ensure contrast in both light and dark mode. Use current renderer fonts and icons. Color is never the sole carrier of data.

## Temperature visualization

For valid today's range (in unrounded Celsius), `p = clamp((now - low) / (high - low), 0, 1)`. Draw the arc up to p and muted rest, with a knob. Always show actual now value; outside-range readings clamp the position only, not the value. Equal endpoints: neutral gauge, read equal labels; missing today's range: do not draw fabricated ends.

Forecast domain is the minimum low to maximum high across all valid days. Normalize each row's low/high to the same track; show values as labels. Flat domain: point marker without division. Missing/invalid day: explicit unavailable placeholder; never mislabel another day. Optional Today marker only when current temperature is within today's range. Use a small bounded segment count and reused brushes, not native gradients per row/arc.

Mockup example only: Bandung, ID; 26°C, feels 28°C, Clear. Today 19–29, Tomorrow 20–27, Mon 18–28, Tue 20–30. Do not bake fixture into runtime.

## States / interaction

| State | Experience |
|---|---|
| First open | Ask to select city; no fake temperatures. |
| Edit city | Native Field, Enter submits, Escape cancels; preserve existing selection. |
| Searching | Static loading status; no repeated lookup on each keystroke. |
| Results | Bounded result list, city/region/country, select with mouse/keyboard; scroll if needed. |
| No match / error | Separate clear messages; previous location stays until selection. |
| Loading | Static placeholders if no report; same-city cached report marked Updating if available. |
| Ready | Gauge and four rows; location, units and refresh available. |
| Stale/offline | Same-city prior data only, last-update/stale indication and Retry. No cached report: error and Retry. |
| Partial | Valid current and days retained; unavailable rows labeled. |

## Motion and accessibility

Retain native Windows Composition expansion/collapse and tab transitions. Optional 220–280 ms one-shot arc/row reveal on genuinely new accepted report only while visible, using existing bounded mechanisms if the scheduler can stop. Respect reduced motion, cancel when hidden, no repeated reveals on normal repaint or unit changes. If stopping the animation is not reliably possible, render final state immediately and preserve native transitions. Avoid perpetual spinners, glows, particles, duplicate layers and GPU textures.

All new controls use existing native focus/keyboard/hit conventions and RTL mirroring. Translate labels, use localized day labels, support DPI/text scaling and long city names; preserve visible actual degree labels and condition text.
