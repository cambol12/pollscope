// PollScope statistics core — shared by the web UI and the test suite.
// Pure functions, no DOM access, so it can run in Node for tests.

export function percentile(sorted, p) {
  if (!sorted.length) return 0;
  const idx = Math.min(sorted.length - 1, Math.max(0, Math.floor(p * sorted.length)));
  return sorted[idx];
}

export function summarize(intervalsMs) {
  const xs = intervalsMs.filter((x) => Number.isFinite(x) && x > 0);
  if (!xs.length) {
    return { count: 0, meanHz: 0, medianHz: 0, p95IntervalMs: 0, jitterMs: 0, maxIntervalMs: 0 };
  }
  const sorted = [...xs].sort((a, b) => a - b);
  const mean = xs.reduce((a, b) => a + b, 0) / xs.length;
  const median = percentile(sorted, 0.5);
  const variance = xs.reduce((a, b) => a + (b - mean) ** 2, 0) / xs.length;
  return {
    count: xs.length,
    meanHz: 1000 / mean,
    medianHz: 1000 / median,
    p95IntervalMs: percentile(sorted, 0.95),
    jitterMs: Math.sqrt(variance),
    maxIntervalMs: sorted[sorted.length - 1],
  };
}

// Snap a measured rate to the nearest standard polling tier when it is
// within 12% of it, so users see "1000 Hz" instead of "987 Hz".
export const TIERS = [125, 250, 500, 1000, 2000, 4000, 8000];
export function nearestTier(hz) {
  let best = null;
  for (const t of TIERS) {
    if (Math.abs(hz - t) / t <= 0.12 && (best === null || Math.abs(hz - t) < Math.abs(hz - best))) {
      best = t;
    }
  }
  return best;
}
