# Changelog

## v0.2.0 — 2026-12-31

- Desktop version in `desktop/`: Rust + GPUI + GPUI Kit native app
- Same metrics as the web version (tier, median/mean Hz, jitter σ, p95,
  samples) with Reset and CSV export
- Statistics core ported from `stats.js` to Rust with matching unit tests

## v0.1.0 — 2026-12-31

- Initial release: polling-rate measurement pad with coalesced-event support
- Median/mean Hz, jitter σ, p95 interval, detected standard tier (125–8000 Hz)
- Live interval chart and CSV export of raw per-event intervals
- Zero dependencies; statistics core covered by Node tests
