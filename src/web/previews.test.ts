import { describe, expect, it, vi } from "vitest";
import { recentValues, workQueue } from "./previews";

describe("preview scheduling", () => {
  it("drops a superseded request before it reaches the engine", async () => {
    const schedule = workQueue(1);
    let finishFirst!: (value: string) => void;
    const first = schedule(() => new Promise<string>((resolve) => { finishFirst = resolve; }), new AbortController().signal);
    const superseded = new AbortController();
    const render = vi.fn().mockResolvedValue("latest");
    const discarded = schedule(render, superseded.signal);
    const rejection = expect(discarded).rejects.toMatchObject({ name: "AbortError" });
    const latest = schedule(render, new AbortController().signal);
    superseded.abort();
    await rejection;
    expect(render).not.toHaveBeenCalled();
    finishFirst("first");
    await expect(first).resolves.toBe("first");
    await expect(latest).resolves.toBe("latest");
    expect(render).toHaveBeenCalledTimes(1);
  });

  it("releases the slot on error and serves the next preview", async () => {
    const schedule = workQueue(1);
    const bad = schedule(() => Promise.reject(new Error("engine")), new AbortController().signal);
    const good = schedule(() => Promise.resolve("SVG"), new AbortController().signal);
    await expect(bad).rejects.toThrow("engine");
    await expect(good).resolves.toBe("SVG");
  });

  it("keeps recently used thumbnails and evicts the oldest slot", () => {
    const cache = recentValues<string>(2);
    cache.put("light", "first");
    cache.put("dark", "second");
    expect(cache.get("light")).toBe("first");
    cache.put("deneb", "third");
    expect(cache.get("dark")).toBeUndefined();
    expect(cache.get("light")).toBe("first");
    expect(cache.get("deneb")).toBe("third");
  });
});
