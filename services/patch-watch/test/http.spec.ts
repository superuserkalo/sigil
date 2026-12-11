import { env } from "cloudflare:workers";
import { createScheduledController, runInDurableObject } from "cloudflare:test";
import { afterEach, describe, expect, it, vi } from "vitest";
import worker from "../src/index";

describe("HTTP surface", () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("GET / and GET /status return the JSON status with no secrets", async () => {
    for (const path of ["/", "/status"]) {
      const response = await worker.fetch(new Request(`https://watch.test${path}`), env);
      expect(response.status).toBe(200);
      expect(response.headers.get("content-type")).toContain("application/json");
      expect(response.headers.get("access-control-allow-origin")).toBeNull();
      expect(response.headers.get("cache-control")).toBe("no-store");
      const body = (await response.json()) as Record<string, unknown>;
      expect(body.service).toBe("sigil-patch-watch");
      expect(body.features).toEqual({ dispatch: false, discord: false, discord_patches: false });
    }
  });

  it("has no other route and no write method", async () => {
    const notFound = await worker.fetch(new Request("https://watch.test/admin"), env);
    expect(notFound.status).toBe(404);
    for (const method of ["POST", "PUT", "DELETE", "OPTIONS"]) {
      const response = await worker.fetch(new Request("https://watch.test/status", { method }), env);
      expect(response.status).toBe(405);
    }
  });

  it("the cron starts the alarm chain once", async () => {
    // Nothing in this test may reach the network.
    vi.spyOn(globalThis, "fetch").mockImplementation(async () => new Response("offline", { status: 503 }));
    const stub = env.WATCHER.get(env.WATCHER.idFromName("main"));
    await runInDurableObject(stub, async (_instance, state) => {
      await state.storage.deleteAlarm();
    });
    await worker.scheduled(createScheduledController(), env);
    const first = await runInDurableObject(stub, async (_instance, state) => state.storage.getAlarm());
    expect(first).not.toBeNull();
    await worker.scheduled(createScheduledController(), env);
    const second = await runInDurableObject(stub, async (_instance, state) => state.storage.getAlarm());
    expect(second).toBe(first);
    await runInDurableObject(stub, async (_instance, state) => {
      await state.storage.deleteAlarm();
    });
  });
});
