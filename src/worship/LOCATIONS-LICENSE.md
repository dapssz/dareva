# Worship location data

Source: https://github.com/emsifa/api-wilayah-indonesia/tree/584a422bcebbf5d1e07768a43e23722094587220/v2 (compiled administrative points; 38 province lists, 514 kabupaten/kota). The generator documents cahyadsn/wilayah as the source of coordinates, administrative names and timezone for these records: https://github.com/cahyadsn/wilayah (MIT). The original dataset describes administrative geography, not verified mosque schedules. Modified: kept name, capital, province, latitude, longitude, timezone and identifier; rounded coordinates to six decimals; added a Jakarta compatibility entry and retained previous city keys. No network requests are needed at runtime.

## Upstream license

MIT License

Copyright (c) 2017-2025 Cahya DSN

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
