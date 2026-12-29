/// <reference types="vitest" />
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";
import { viteSingleFile } from "vite-plugin-singlefile";

// One self-contained file: it opens with no server, and the same file is the phone page.
export default defineConfig({
  plugins: [react(), viteSingleFile()],
  test: { environment: "jsdom", globals: true },
});
