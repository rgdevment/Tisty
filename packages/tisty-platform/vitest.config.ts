import { defineConfig } from "vitest/config";

// The package's own run, for Stryker: the app runs the same tests with its own.
export default defineConfig({
  test: {
    environment: "jsdom",
    include: ["tests/**/*.test.ts"],
  },
});
