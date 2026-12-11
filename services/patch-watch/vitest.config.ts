import { cloudflareTest } from "@cloudflare/vitest-plugin";
import { defineConfig } from "vitest/config";

/**
 * Tests run inside the Workers runtime with the real Durable Object (SQLite) from
 * `wrangler.jsonc`. No test reaches the network: the watcher takes its fetch function as a
 * parameter and the tests pass a fake one. No secrets are bound; tests that need one pass it to
 * the watcher directly.
 */
export default defineConfig({
  plugins: [
    cloudflareTest({
      wrangler: { configPath: "./wrangler.jsonc" },
      remoteBindings: false,
    }),
  ],
});
