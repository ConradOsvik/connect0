import { defineConfig } from "cf/config";

// Static files only, so there is no entrypoint
export default defineConfig({
  worker: {
    name: "connect0",
    domains: ["connect0.osvik.dev"],
    compatibilityDate: "2026-12-01",
  },
});
