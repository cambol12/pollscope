# PollScope

A zero-dependency web tool that measures your mouse's real polling rate and
jitter — median/mean Hz, jitter σ, p95 interval, a live interval chart, and
CSV export for deeper analysis.

**Try it:** open `index.html` in any modern browser, or enable GitHub Pages
on this repo (Settings → Pages → deploy from `main`, root) and use the
published URL. No build step, no tracking, everything runs locally.

## Why

Mouse spec sheets say 1000 Hz / 4000 Hz / 8000 Hz, but what you actually get
depends on the MCU, firmware debounce, USB scheduling, and wireless link
quality. PollScope gives peripheral reviewers, esports players, and hardware
PMs a quick sanity check without installing vendor software:

- **Detected tier** — snaps the median rate to the nearest standard tier
  (125–8000 Hz) when within 12%.
- **Jitter σ and p95 interval** — a mouse can average 1000 Hz and still feel
  uneven; these two numbers show it.
- **CSV export** — raw per-event intervals for plotting or comparing mice.

## How it works

The pad listens to `pointermove` and expands coalesced events via
`getCoalescedEvents()`, so each USB report the browser received becomes one
timestamp. Statistics live in [`stats.js`](stats.js) as pure functions and
are covered by tests in [`test/`](test/).

```sh
node test/stats.test.mjs   # run the test suite, no dependencies
```

## Desktop (Rust + GPUI)

A native desktop version lives in [`desktop/`](desktop/), built with Rust
and [GPUI Kit](https://gpui-kit.com). Same metrics, same CSV export, no
browser involved.

```sh
cd desktop
cargo run            # build and launch
cargo test           # statistics core tests
```

Requires Rust 1.100+. On Linux you also need the usual GPUI system
libraries (fontconfig, Wayland/X11, xkbcommon, Vulkan, ALSA — see the
GPUI Kit installation docs for your distro's package names).

Note: the OS/window system may coalesce or throttle mouse-move events
before they reach the app, so desktop readings are a lower-bound estimate
of the true polling rate, same as the web version.

## Limitations

- Browsers coalesce and throttle pointer events; results are a lower bound,
  most accurate on high-refresh displays with wired mice.
- Wireless mice in power-saving states may report at reduced rates until
  they wake up — move fast for a few seconds before reading numbers.

## Roadmap

- [ ] Click latency / double-click (debounce) checker
- [ ] Side-by-side comparison of two CSV captures
- [ ] Keyboard scan-rate mode for rapid-trigger boards

Issues and PRs welcome — especially captures from mice that read far from
their advertised tier.

## License

MIT
