// What a person needs to see why a browser check failed (issues #37, #39, #45): a picture, the
// address, the last page and console messages, each Back and Forward press, and what stood in the
// way of a click. It writes to dist/record/. CI uploads that folder only when a job fails.
// It only looks. It never throws: the first failure stays the failure.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const DIR = path.join(path.dirname(fileURLToPath(import.meta.url)), "../dist/record");
/** A broken page fails many checks: the first records are enough. */
const MOST = 8;
const KEEP = 80;

/** A part of the record that hangs or breaks says so and leaves the rest. */
async function tried(f, ms = 5000) {
  let timer;
  try {
    const late = new Promise((_, no) => {
      timer = setTimeout(() => no(new Error(`no answer in ${ms} ms`)), ms);
    });
    return await Promise.race([f(), late]);
  } catch (e) {
    return `not recorded: ${String(e?.message ?? e).split("\n")[0]}`;
  } finally {
    clearTimeout(timer);
  }
}

/** Runs in the page: tells the console when the page itself sees a move, with the page's clock. */
function tellMoves() {
  for (const type of ["popstate", "hashchange", "pagehide", "pageshow"])
    addEventListener(type, () => console.debug(`e2e-saw ${type} ${Date.now()} ${location.hash}`));
}

/** Keeps the locator on the error of a failed click, so the record can look at its target. */
function keepTarget(locator) {
  const proto = Object.getPrototypeOf(locator);
  if (proto.keepsTarget) return;
  proto.keepsTarget = true;
  for (const name of ["click", "dblclick", "scrollIntoViewIfNeeded"]) {
    const real = proto[name];
    proto[name] = async function (...args) {
      try {
        return await real.apply(this, args);
      } catch (e) {
        e.target = this;
        throw e;
      }
    };
  }
}

/** Is the target there, visible, enabled, still moving, or under something else? */
async function look(target) {
  const count = await tried(() => target.count());
  if (count !== 1) return { target: String(target), count };
  const box = () => tried(() => target.boundingBox({ timeout: 1000 }), 2000);
  const first = await box();
  await new Promise((r) => setTimeout(r, 250));
  const second = await box();
  return {
    target: String(target),
    count,
    visible: await tried(() => target.isVisible()),
    enabled: await tried(() => target.isEnabled({ timeout: 1000 }), 2000),
    box: second,
    moving: JSON.stringify(first) !== JSON.stringify(second),
    ...(await tried(
      () =>
        target.evaluate(
          (e) => {
            const r = e.getBoundingClientRect();
            const top = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2);
            return {
              onScreen: top !== null,
              coveredBy: top && top !== e && !e.contains(top) ? top.outerHTML.slice(0, 200) : null,
            };
          },
          undefined,
          { timeout: 1000 },
        ),
      2000,
    )),
  };
}

/**
 * `label` names the files. `shot` returns a picture of a whole phone; without it the page is
 * photographed. Call `watch` for each page, `press` for each Back or Forward, `save` on a failure.
 */
export function recorder(ctx, { label, shot, dir = DIR }) {
  let messages = [];
  let presses = [];
  let saved = 0;
  const note = (type, text) => {
    messages.push({ at: Date.now(), type, text: String(text).slice(0, 300) });
    messages = messages.slice(-KEEP);
  };
  const watch = (p) => {
    try {
      keepTarget(p.locator("html"));
      p.on("console", (m) => note(`console ${m.type()}`, m.text()));
      p.on("pageerror", (e) => note("page error", e.message));
      p.on("crash", () => note("page", "crashed"));
      p.on("framenavigated", (f) => f === p.mainFrame() && note("address", f.url()));
    } catch (e) {
      console.log(`record: cannot watch a page: ${e.message}`);
    }
  };
  ctx.on("page", watch);

  return {
    ready: () => ctx.addInitScript(tellMoves).catch((e) => console.log(`record: ${e.message}`)),
    step: () => {
      presses = [];
    },
    /** `at` is this machine's clock; the page's own messages carry the page's clock too. */
    press: (kind, from) => {
      const entry = { kind, from, sentAt: Date.now() };
      presses.push(entry);
      return entry;
    },
    save: async (p, { step, problem, error }) => {
      if (saved >= MOST) return;
      try {
        const page = error?.target?.page() ?? p;
        const file = path.join(dir, `${label}-${++saved}`);
        fs.mkdirSync(dir, { recursive: true });
        // The picture first: it must show the moment of the failure.
        const png = await tried(() => (shot ? shot() : page.screenshot({ timeout: 4000 })));
        if (typeof png !== "string") fs.writeFileSync(`${file}.png`, png);
        const record = {
          step,
          problem,
          error: error?.message,
          address: await tried(() => page.url()),
          picture: typeof png === "string" ? png : `${path.basename(file)}.png`,
          target: error?.target ? await look(error.target) : undefined,
          clock: {
            here: Date.now(),
            page: await tried(() => page.evaluate(() => Date.now())),
          },
          presses,
          messages,
        };
        // A press that moved nothing: wait and look again. A slow page moves late, a lost press never.
        const last = presses.at(-1);
        if (last && !last.movedAt && !last.looked) {
          last.looked = true;
          const before = record.address;
          await new Promise((r) => setTimeout(r, 5000));
          const address = await tried(() => page.url());
          record.later = { after: 5000, address, movedLate: address !== before, messages: messages.slice(-10) };
        }
        fs.writeFileSync(`${file}.json`, JSON.stringify(record, null, 2));
        console.log(`record: ${file}.json`);
      } catch (e) {
        console.log(`record: not saved: ${e.message}`);
      }
    },
  };
}
