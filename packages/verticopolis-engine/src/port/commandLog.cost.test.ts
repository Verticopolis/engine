import { describe, expect, it } from "vitest";
import { parseCommandLog } from "./commandLog.ts";

/** A long recorded game as a frontend writes one: mostly frame advances with
 *  fractional times, some repeated ticks and a few commands (#188). */
function longLogText(entries: number): string {
  let state = 1;
  const next = (): number => (state = (state * 1103515245 + 12345) % 2147483648) / 2147483648;
  const list: unknown[] = [];
  for (let i = 0; i < entries; i++) {
    const pick = next();
    if (pick < 0.8) list.push(["advance", [next() * 3, 16.6 + next(), 6.8, true, true]]);
    else if (pick < 0.9) list.push(["tick", [1], 3]);
    else if (pick < 0.97) list.push(["buildAt", [Math.floor(next() * 40), Math.floor(next() * 100), "office", null]]);
    else list.push(["setRent", [Math.floor(next() * 500), 2]]);
  }
  return JSON.stringify({
    format: 1,
    engine: "engine-a",
    start: { newGame: { seed: 7, mode: "modern" } },
    entries: list,
  });
}

/** The median time of `runs` calls of `work`, after two to warm it up. */
function medianMs(work: () => unknown, runs = 7): number {
  work();
  work();
  const times: number[] = [];
  for (let i = 0; i < runs; i++) {
    const start = performance.now();
    work();
    times.push(performance.now() - start);
  }
  times.sort((a, b) => a - b);
  return times[Math.floor(runs / 2)]!;
}

describe("parseCommandLog's cost (#188)", () => {
  it("checks a 30,000-entry log in about the time JSON.parse reads it", () => {
    const text = longLogText(30_000);
    const limits = { maxCalls: 1_000_000, maxMinutes: 10_000_000 };
    const value = JSON.parse(text) as unknown;
    expect(parseCommandLog(value, limits).entries).toHaveLength(30_000);
    const reading = medianMs(() => JSON.parse(text));
    const checking = medianMs(() => parseCommandLog(value, limits));
    // 1.70.0 took about six times as long as JSON.parse here; the one-pass
    // reader takes about as long. Three times leaves room for a noisy runner.
    expect(checking).toBeLessThan(reading * 3);
  });
});
