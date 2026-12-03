// Run: node stats.test.mjs   (no dependencies; exits non-zero on a failure)
import assert from "node:assert/strict";
import { percentile, summarize, steady, minuteOf } from "./stats.js";

// Nearest rank: the ceil(n*p)-th smallest, the definition of common::percentile
// in crates/motoreel/benches/common/mod.rs.
const hundred = Float64Array.from({ length: 100 }, (_, i) => i + 1);
assert.equal(percentile(hundred, 0.5), 50);
assert.equal(percentile(hundred, 0.95), 95);
assert.equal(percentile(hundred, 0.99), 99);
assert.equal(percentile([7], 0.99), 7);
assert.equal(percentile([1, 2, 3], 0.01), 1); // clamped to the first
assert.equal(percentile([1, 2, 3], 1), 3);

const s = summarize([5, 1, 4, 2, 3]); // unsorted input, any array-like
assert.deepEqual(s, { n: 5, p50: 3, p95: 5, p99: 5, min: 1, max: 5 });
assert.equal(summarize([]), null); // no samples: no statistics, not NaN

// Input is not mutated (callers keep their sample order).
const raw = [3, 1, 2];
summarize(raw);
assert.deepEqual(raw, [3, 1, 2]);

assert.equal(steady(10, 10.4, 0.05), true);
assert.equal(steady(10, 11, 0.05), false);
assert.equal(steady(0, 0, 0.05), true);
assert.equal(steady(NaN, 1, 0.05), false); // no previous pass yet

assert.equal(minuteOf(0), 0);
assert.equal(minuteOf(59_999), 0);
assert.equal(minuteOf(60_000), 1);
assert.equal(minuteOf(-5), 0);

console.log("stats.test.mjs: ok");
