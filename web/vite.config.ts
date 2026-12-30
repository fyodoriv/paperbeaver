/// <reference types="vitest" />
import react from "@vitejs/plugin-react";
import { createHash } from "node:crypto";
import { type Plugin, defineConfig } from "vite";
import { viteSingleFile } from "vite-plugin-singlefile";

/**
 * The privacy promise, enforced by the browser: the page runs only its own script and may
 * contact one other address, the anonymous counter (src/count.ts). Only its icons and manifest load, from the same folder (limits: docs/privacy.md).
 */
const sealed = (): Plugin => ({
  name: "sealed-page",
  enforce: "post",
  // viteSingleFile inlines in an "order: post" hook. Seal in one too: it is listed later, so it runs later.
  generateBundle: {
    order: "post",
    handler(_, bundle) {
      const page = bundle["index.html"];
      if (page?.type !== "asset") throw new Error("sealed-page: no index.html to protect");
      const html = String(page.source);
      const hashes = (tag: string) => {
        const found = [...html.matchAll(new RegExp(`<${tag}[^>]*>([\\s\\S]*?)</${tag}>`, "g"))];
        if (found.length !== 1) throw new Error(`sealed-page: expected one <${tag}>, found ${found.length}`);
        return `'sha256-${createHash("sha256").update(found[0][1]).digest("base64")}'`;
      };
      const policy = [
        "default-src 'none'",
        `script-src ${hashes("script")}`,
        `style-src ${hashes("style")}`,
        "img-src 'self'",
        "manifest-src 'self'",
        "connect-src https://eu.i.posthog.com/i/v0/e/",
        "form-action 'none'",
        "base-uri 'none'",
      ].join("; ");
      const at = '<meta charset="utf-8" />';
      if (!html.includes(at)) throw new Error("sealed-page: no charset line to add the policy after");
      page.source = html.replace(at, `${at}\n    <meta http-equiv="Content-Security-Policy" content="${policy}" />`);
    },
  },
});

// One self-contained file: it opens with no server, and the same file is the website.
export default defineConfig({
  plugins: [react(), viteSingleFile(), sealed()],
  // Vite 6's browser list, kept: newer defaults would drop older phones.
  build: {
    target: ["es2020", "edge88", "firefox78", "chrome87", "safari14"],
    cssTarget: ["chrome123", "edge123", "firefox120", "safari17.5"], // keeps light-dark() as written
    // Keep the licence notices of React and the others: the page is the published copy.
    rolldownOptions: { output: { comments: { legal: true } } },
  },
  // cssTarget alone writes "width>=720px", which older browsers skip. 128 is Features.MediaRangeSyntax.
  css: { lightningcss: { include: 128 } },
  test: { environment: "jsdom", globals: true },
});
