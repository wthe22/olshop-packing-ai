import { defineConfig } from "vitest/config";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { svelteTesting } from "@testing-library/svelte/vite";

// Its own config, apart from vite.config.js: the tests need the Svelte compiler and its client build,
// not SvelteKit's routing. A module's test runs in Node; a screen's test asks for jsdom in its first
// line (`// @vitest-environment jsdom`), so the many module tests do not pay for a page each.
export default defineConfig({
  plugins: [svelte(), svelteTesting()],
  test: {
    environment: "node",
    include: ["tests/**/*.test.mjs"],
    coverage: {
      provider: "v8",
      reporter: ["json-summary"],
      reportsDirectory: "./coverage",
      include: ["src/**/*.ts", "src/**/*.svelte"],
      exclude: ["**/*.d.ts"],
    },
  },
});
