import adapter from "@sveltejs/adapter-cloudflare";
import { sveltekit } from "@sveltejs/kit/vite";
import { defineConfig } from "vite-plus";

export default defineConfig({
  plugins: [
    sveltekit({
      compilerOptions: { runes: true },
      appDir: "app",
      // Every page is prerendered, so there is no server code to deploy.
      adapter: adapter({ worker: false }),
    }),
  ],
});
