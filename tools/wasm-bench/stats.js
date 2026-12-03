// Pure statistics for the page: no DOM, no clock, so Node can test it
// (stats.test.mjs). Percentiles are nearest rank, the definition of
// `common::percentile` in crates/motoreel/benches/common/mod.rs, so a figure
// here and a figure from the native bench mean the same thing.

/** The ceil(n*p)-th smallest of an ascending array-like (p in (0, 1]). */
export function percentile(sorted, p) {
  return sorted[Math.min(sorted.length, Math.max(1, Math.ceil(sorted.length * p))) - 1];
}

/**
 * n, p50, p95, p99, min and max of any array-like of numbers, or null when
 * there are none. Does not modify its input.
 */
export function summarize(values) {
  if (values.length === 0) return null;
  const sorted = Float64Array.from(values).sort();
  return {
    n: sorted.length,
    p50: percentile(sorted, 0.5),
    p95: percentile(sorted, 0.95),
    p99: percentile(sorted, 0.99),
    min: sorted[0],
    max: sorted[sorted.length - 1],
  };
}

/** Whether `current` is within `tolerance` (a fraction) of `previous`. */
export function steady(previous, current, tolerance) {
  if (!Number.isFinite(previous) || !Number.isFinite(current)) return false;
  if (previous === 0) return current === 0;
  return Math.abs(current - previous) / previous <= tolerance;
}

/** The minute (0-based) that `elapsedMs` falls in. */
export function minuteOf(elapsedMs) {
  return Math.max(0, Math.floor(elapsedMs / 60_000));
}
