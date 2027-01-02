// The steps of navigation.mjs, for any browser context (also a real Android phone: android.mjs).
import { recorder } from "./record.mjs";

const VIEWS = {
  Today: ["today", /test|day|dates/i],
  Practice: ["practice", /Practice a topic/],
  "Test day": ["test-day", /Test day/],
  Paperwork: ["paperwork", /Paperwork, step by step/],
};
const PASSPORT = "paperwork/ca-passport-adult";

export async function checkNavigation(ctx, url, { desktop, pressBack, say, label = "page", shot }) {
  const problems = [];
  let checks = 0;
  let part = "";
  let p;
  const record = recorder(ctx, { label, shot });
  await record.ready();
  const check = async (ok, text) => {
    checks++;
    if (ok) return;
    problems.push(`${part}: ${text}`);
    await record.save(p, { step: part, problem: text });
  };
  const fresh = async (hash = "") => {
    await p?.close();
    p = await ctx.newPage();
    p.setDefaultTimeout(6000);
    p.on("pageerror", (e) => problems.push(`${part}: page error: ${e.message}`));
    await p.goto(url);
    await p.evaluate(() => localStorage.clear());
    // A blank page between: a new hash alone would not load the page again.
    await p.goto("about:blank");
    await p.goto(url + (hash && `#${hash}`));
    await settle();
  };
  const control = (name) => p.locator("a, button").filter({ hasText: name }).first();
  const tap = (name) => control(name).click();
  const view = (name) => p.getByLabel("Views").getByText(name, { exact: true });
  const hash = () => new URL(p.url()).hash.slice(1);
  const h1 = () => p.locator("h1").first().innerText();
  const settle = () => p.waitForTimeout(200);
  /** A slow phone handles Back after the press returns: gives the address up to 3 seconds to change. */
  const moved = async (press, kind) => {
    const from = hash();
    const sent = record.press(kind, `#${from}`);
    await press();
    sent.returnedAt = Date.now();
    const start = Date.now();
    for (let i = 0; i < 30 && hash() === from; i++) await p.waitForTimeout(100);
    const waited = Date.now() - start;
    if (waited > 1000) console.log(`${part}: the address took ${waited} ms to change from #${from}`);
    if (hash() !== from) sent.movedAt = Date.now();
    await settle();
    return hash() !== from;
  };
  /** Longer than a double tap. */
  const beat = () => p.waitForTimeout(600);
  const back = async () => {
    const from = hash();
    await check(
      await moved(pressBack ?? (() => p.evaluate(() => history.back())), "Back"),
      `Back: the address stayed #${from}`,
    );
  };
  const forward = () => moved(() => p.evaluate(() => history.forward()), "Forward");
  /** An emulator is slow: gives the address up to 3 seconds to become the right one. */
  const reached = async (want) => {
    for (let i = 0; i < 30 && hash() !== want; i++) await p.waitForTimeout(100);
    await settle();
    return hash() === want;
  };
  const at = async (want, heading, how) => {
    await reached(want);
    await check(hash() === want, `${how}: the address is #${hash()}, not #${want}`);
    const text = p.url().startsWith(url) ? await h1() : "(left the site)";
    await check(heading.test(text), `${how}: the page shows "${text}"`);
  };
  const question = () =>
    p
      .locator(".question")
      .innerText({ timeout: 1500 })
      .catch(() => null);
  /** Two taps on one spot, 130 ms apart: the page can change between them. */
  const tapTwice = async (target) => {
    await target.scrollIntoViewIfNeeded();
    // Playwright counts a button under the menu bar as in view. A person scrolls it out from under first.
    const middle = async () => {
      const box = await target.boundingBox();
      return [box.x + box.width / 2, box.y + box.height / 2];
    };
    const hits = (spot) => target.evaluate((e, [x, y]) => e.contains(document.elementFromPoint(x, y)), spot);
    let spot = await middle();
    if (!(await hits(spot))) {
      await target.evaluate((e) => e.scrollIntoView({ block: "center" }));
      spot = await middle();
      await check(await hits(spot), "the button for a double tap is covered");
    }
    await p.mouse.click(...spot);
    await p.waitForTimeout(130);
    await p.mouse.click(...spot);
    await settle();
  };
  /**
   * A real tap on each of two buttons, about 130 ms apart. The page reads the gap from the taps themselves:
   * over 500 ms is not a double tap, so that try proves nothing and is repeated, 5 tries at most.
   * One valid try is enough: a missing guard lets the second tap act every time, and more tries
   * made the Windows job too slow.
   */
  const doubleTap = async (what, height, ready, first, second, held) => {
    const gaps = [];
    let valid = false;
    let acted = false;
    for (let i = 0; i < 5 && !valid; i++) {
      await ready();
      await p.setViewportSize({ width: 320, height });
      await p.evaluate(() => {
        window.taps = [];
        addEventListener("click", (e) => window.taps.push(e.timeStamp), true);
      });
      await first().click();
      await p.waitForTimeout(130);
      await second().click();
      await settle();
      const [a, b] = await p.evaluate(() => window.taps);
      gaps.push(Math.round(b - a));
      if (!(b - a <= 500)) continue;
      valid = true;
      acted = !(await held());
    }
    console.log(`${label} ${what}: taps ${gaps.join(", ")} ms apart`);
    await check(valid, `${what}: no valid try, the taps were ${gaps.join(", ")} ms apart`);
    await check(!acted, `${what}: the second tap of a double tap acted`);
  };
  const finishTest = async () => {
    while (await p.getByRole("button", { name: /^(Skip|Next)$/ }).count())
      await p.getByRole("button", { name: /^(Skip|Next)$/ }).click();
    await tap("Finish");
    await beat();
    await tap("Finish and see the score");
    await settle();
  };
  const steps = {
    "each view": async () => {
      await fresh();
      const titles = new Set();
      for (const [name, [id, heading]] of Object.entries(VIEWS).slice(1).concat(Object.entries(VIEWS).slice(0, 1))) {
        await view(name).click();
        await settle();
        await at(id, heading, `tap ${name}`);
        titles.add(await p.title());
        await check((await p.locator("nav [aria-current=page]").innerText()) === name, `${name} is not marked as open`);
        await check(
          await p.evaluate(() => document.querySelector("main").contains(document.activeElement)),
          `${name}: the keyboard focus did not move to the new page`,
        );
      }
      await check(titles.size === 4, `the 4 views share a title: ${[...titles].join(" | ")}`);
      await back();
      await at("paperwork", VIEWS.Paperwork[1], "Back");
      await back();
      await at("test-day", VIEWS["Test day"][1], "Back twice");
      await forward();
      await at("paperwork", VIEWS.Paperwork[1], "Forward");
    },
    "one checklist": async () => {
      await fresh();
      await view("Paperwork").click();
      await tap("First Canadian passport");
      await settle();
      await at(PASSPORT, /passport/i, "open");
      await p.reload();
      await at(PASSPORT, /passport/i, "reload");
      await back();
      await at("paperwork", VIEWS.Paperwork[1], "Back");
      await forward();
      await at(PASSPORT, /passport/i, "Forward");
      await tap("All paperwork");
      await settle();
      await at("paperwork", VIEWS.Paperwork[1], "All paperwork");
      await back();
      await check(!hash().startsWith("paperwork"), `Back after "All paperwork" opens #${hash()} again`);
    },
    "direct links": async () => {
      for (const [id, heading] of Object.values(VIEWS).concat([[PASSPORT, /passport/i]])) {
        await fresh(id);
        await at(id, heading, `#${id}`);
      }
      for (const [bad, good] of [
        ["nope", "today"],
        ["paperwork/nope", "paperwork"],
        ["%E0%A4%A", "today"],
        ["test", "today"],
        ["result", "today"],
      ]) {
        await fresh(bad);
        await check(await reached(good), `#${bad} stays #${hash()}, not #${good}`);
        await check((await p.locator("nav [aria-current=page]").count()) === 1, `#${bad}: no view is marked as open`);
      }
    },
    "a practice round": async () => {
      await fresh();
      await view("Practice").click();
      await p.evaluate(() => window.scrollTo(0, document.body.scrollHeight));
      const y = await p.evaluate(() => scrollY);
      await check(desktop || y > 0, "the list does not scroll, so the place on the page is not tested");
      await tap("Who holds office now");
      await settle();
      const q = await question();
      await check(Boolean(q) && hash() === "test", `the round is at #${hash()}`);
      await back();
      await at("practice", VIEWS.Practice[1], "Back");
      await check(Math.abs((await p.evaluate(() => scrollY)) - y) < 90, "Back loses the place on the page");
      await check((await control("Continue").count()) === 1, "Back: no way to continue the round");
      await forward();
      await check((await question()) === q, "Forward does not return to the question");
      await p.reload();
      await check((await question()) === q, "reload loses the question");
      await tap("Stop here");
      await settle();
      await at("practice", VIEWS.Practice[1], "Stop here");
      await check((await control("Continue").count()) === 0, "a stopped round is still offered");
      await forward();
      await check((await p.locator("nav").count()) === 1 && !(await question()), "Forward after stop: no usable page");
    },
    "the top of a question after a long explanation": async () => {
      if (pressBack) return; // The Android emulator has a fixed size.
      await fresh();
      // Opening a fragment from the address bar can change WebKit's scroll restoration mode.
      await p.goto(`${url}#practice`);
      await settle();
      await p.setViewportSize(desktop ? { width: 1163, height: 632 } : { width: 320, height: 568 });
      await tap("Regions and provinces");
      await p.locator(".options button").first().click();
      await p.locator(".why").waitFor();
      await p.getByText("Sync devices", { exact: true }).click();
      await p.evaluate(() => scrollTo(0, document.body.scrollHeight));
      await check((await p.evaluate(() => scrollY)) > 0, "the explanation did not scroll");
      await back();
      await forward();
      const visible = async (when) => {
        const box = await p.locator(".session h1").boundingBox();
        await check(box && box.y >= 0 && box.y + box.height <= 120, `${when}: title starts at ${box?.y}px`);
        const top = await p.locator(".question").evaluate((e) => {
          const rect = e.getBoundingClientRect();
          return scrollY === 0 && e.contains(document.elementFromPoint(rect.left + 4, rect.top + 4));
        });
        await check(top, `${when}: the question is off screen or covered`);
      };
      await visible("return");
      await tap("Next");
      await settle();
      await visible("next question");
      await p.reload();
      await visible("reload");
    },
    "review a flagged mock answer": async () => {
      await fresh();
      await tap("Take a mock test");
      const radios = p.getByRole("radio");
      const first = await question();
      if (desktop) {
        const current = p.locator(".numbers [aria-current]");
        const outline = () => current.evaluate((el) => getComputedStyle(el).outline);
        const resting = await outline();
        await p.keyboard.press("Tab");
        await current.focus();
        await check((await outline()) !== resting, "keyboard focus is hidden on the current question");
        const stop = control("Stop the test");
        const box = await stop.boundingBox();
        // A button that lifts on hover can lose the pointer and jump back every frame.
        await p.mouse.move(box.x + 12, Math.ceil(box.y + box.height) - 1);
        const stable = await stop.evaluate(async (button, y) => {
          for (let i = 0; i < 10; i++) {
            await new Promise(requestAnimationFrame);
            if (Math.abs(button.getBoundingClientRect().y - y) > 0.1) return false;
          }
          return true;
        }, box.y);
        await check(stable, "the stop button moved away from the pointer at its bottom edge");
      }
      await tap("Flag for review");
      await tap("Skip");
      await p.getByRole("button", { name: "Question 1, unanswered, flagged" }).click();
      await check((await question()) === first, "jumping to a flagged question lost it");
      await radios.first().click();
      if (desktop) {
        await p.keyboard.press("ArrowDown");
        await check(await radios.nth(1).isChecked(), "arrow key did not change the mock answer");
        await p.keyboard.press("1");
        await check(await radios.first().isChecked(), "number key did not change the mock answer");
        await p.keyboard.press("ArrowDown");
        await check(await radios.nth(1).isChecked(), "arrow key started from the old answer after a number key");
        await p.keyboard.press("1");
      }
      await tap("Next");
      await p.getByRole("button", { name: "Question 1, answered, flagged" }).click();
      await check(await radios.first().isChecked(), "revisiting a flag lost the selection");
      await check((await p.locator(".mark, .why").count()) === 0, "review gave a hint");
    },
    "a mock test": async () => {
      await fresh();
      await tap("Take a mock test");
      await p.locator(".option").first().click();
      const q = await question();
      await back();
      await check(p.url().startsWith(url) && !(await question()), "Back does not leave the test");
      if (await question()) return;
      await view("Practice").click();
      await tap("Canada’s history");
      await settle();
      await check(!(await question()), "another round replaced the open test");
      await tap("Continue");
      await check((await question()) === q, "Continue opens another question");
      await check((await p.getByRole("radio", { checked: true }).count()) === 1, "Back lost the answer");
      await finishTest();
      await at("result", /^Not a pass yet$/, "finish");
      await back();
      await check((await p.locator("nav [aria-current=page]").count()) === 1, "Back from the score: no view is open");
      await check(!(await question()), "Back from the score opens the finished test");
      await forward();
      await at("result", /^Not a pass yet$/, "Forward to the score");
      await tap("Back to today");
      await settle();
      await at("today", VIEWS.Today[1], "Back to today");
      await fresh("practice");
      await view("Today").click();
      await tap("Take a mock test");
      await finishTest();
      await tap("Take another mock test");
      await tap("Stop the test");
      await beat();
      await tap("Stop without a score");
      await settle();
      await at("today", VIEWS.Today[1], "stop the second test");
      await back();
      await at("practice", VIEWS.Practice[1], "Back after the second test");
    },
    "a reload on the score page": async () => {
      await fresh("today");
      await tap("Take a mock test");
      await p.locator(".option").first().click();
      await finishTest();
      await at("result", /^Not a pass yet$/, "finish");
      const review = () => p.locator(".review").allInnerTexts();
      const before = await review();
      await check(before.length > 0, "the score page has no review list, so nothing is tested");
      await p.reload();
      await at("result", /^Not a pass yet$/, "reload");
      await check((await review()).join() === before.join(), "reload loses the review list");
      await check((await control("Continue").count()) === 0, "a finished test is offered as open");
      await back();
      await at("today", VIEWS.Today[1], "Back after a reload");
      await p.reload();
      await check((await p.getByText(/^\d+ of 20,/).count()) >= 1, "the score is gone");
      await forward();
      await at("result", /^Not a pass yet$/, "Forward after a reload");
      await check((await review()).join() === before.join(), "Forward after a reload loses the review list");
    },
    "stop from the finish question": async () => {
      await fresh("today");
      await tap("Take a mock test");
      await p.locator(".option").first().click();
      while (await p.getByRole("button", { name: /^(Skip|Next)$/ }).count())
        await p.getByRole("button", { name: /^(Skip|Next)$/ }).click();
      await tap("Finish");
      await beat();
      const stop = p.getByRole("button", { name: "Stop without a score" });
      await stop.scrollIntoViewIfNeeded();
      const box = await stop.boundingBox();
      const spot = [box.x + box.width / 2, box.y + box.height / 2];
      await p.mouse.click(...spot);
      await settle();
      await check(Boolean(await question()), "one tap in the Finish box drops the test");
      if (!(await question())) return;
      // A double tap: the second one lands on the same spot.
      await p.mouse.click(...spot);
      await settle();
      await check(Boolean(await question()), "a double tap in the Finish box drops the test");
      if (!(await question())) return;
      await check(
        (await p.getByText("Stop this test?").count()) === 1,
        "no second question before the test is dropped",
      );
      await beat();
      await tap("Keep going");
      await tap("Finish");
      await beat();
      await stop.click();
      await beat();
      await stop.click();
      await settle();
      await at("today", VIEWS.Today[1], "stop after the second question");
      await check((await control("Continue").count()) === 0, "a stopped test is still offered");
    },
    "another round while one is open": async () => {
      await fresh("practice");
      await tap("Who holds office now");
      await p.locator(".option").first().click();
      const q = await question();
      await back();
      const topic = () => p.locator("h1").first().innerText();
      const focused = () => p.evaluate(() => document.activeElement.textContent);
      const inView = () =>
        p.evaluate(() => {
          const r = document.activeElement.getBoundingClientRect();
          return r.top >= 0 && r.bottom <= innerHeight;
        });
      await tap("Canada’s history");
      await settle();
      await check(hash() === "practice", "another topic replaced the open round without asking");
      if (hash() !== "practice") return;
      await check(
        (await focused()) === "Keep it open",
        `the keyboard is on "${await focused()}", not on "Keep it open"`,
      );
      await check(await inView(), "the question about the open round is off the screen");
      await beat();
      await tap("Keep it open");
      await settle();
      await check((await control("Start the new round").count()) === 0, "the question stays after the answer");
      await check(/Canada’s history/.test(await focused()), "the keyboard does not return to the topic");
      await tap("Continue");
      await check((await question()) === q, "Keep it open loses the round");
      await back();
      // A double tap on a topic drops nothing.
      await control("Canada’s history").dblclick();
      await settle();
      await check(hash() === "practice", "a double tap replaced the open round");
      await view("Today").click();
      await tap("Take a mock test");
      await settle();
      await check(hash() === "today", "a mock test replaced the open round without asking");
      // Leaving the page drops the question, not the round.
      await view("Practice").click();
      await settle();
      await check((await control("Start the new round").count()) === 0, "the question follows to another view");
      await tap("Canada’s history");
      await beat();
      await tap("Start the new round");
      await settle();
      await at("test", /Canada’s history/, "Start the new round");
      await check(/Canada’s history/.test(await topic()), "the new round did not start");
    },
    "a double tap on a question's buttons, small phone": async () => {
      if (desktop || pressBack) return; // a real phone has one size
      const button = (name) => p.getByRole("button", { name, exact: typeof name === "string" });
      const asks = async () => (await p.getByRole("alertdialog").count()) === 1;
      const mock = async () => {
        await fresh("today");
        await tap("Take a mock test");
        await p.locator(".question").waitFor();
      };
      const cases = [
        ["Stop without a score", mock, () => button("Stop the test"), async () => !!(await question())],
        [
          "Finish and see the score",
          async () => {
            await mock();
            while (await button(/^Skip$/).count()) await button("Skip").click();
          },
          () => button("Finish"),
          asks,
        ],
        [
          "Keep it open",
          async () => {
            await fresh("practice");
            await tap("Canada’s history");
            await p.locator(".options button").first().click();
            // No menu during a round: Back leads to the topics.
            await back();
          },
          () => control("Who holds office now"),
          asks,
        ],
      ];
      for (const height of [568, 454]) {
        for (const [second, ready, first, held] of cases) {
          await doubleTap(`320x${height} ${second}`, height, ready, first, () => button(second), held);
        }
      }
    },
    "a double tap asks about the first round tapped": async () => {
      if (desktop || pressBack) return;
      for (const [id, button, title, height] of [
        ["practice", "Canada’s history", "Canada’s history", 664],
        ["today", "Take a mock test", "Mock test", 844],
      ]) {
        await fresh("practice");
        await p.setViewportSize({ width: 390, height });
        await tap("Who holds office now");
        await p.locator(".option").first().click();
        await back();
        if (id === "today") await view("Today").click();
        await settle();
        await tapTwice(control(button));
        const text = await p.locator("#swap-title").innerText({ timeout: 1500 });
        await check(text.includes(`start ${title}?`), `double tap on "${button}": the page asks "${text}"`);
      }
    },
    "another round with no answer, or the same one": async () => {
      await fresh("practice");
      await tap("Who holds office now");
      await back();
      await tap("Canada’s history");
      await settle();
      await check(hash() === "test", "a round with no answer: the page asks before it starts another");
      if (hash() !== "test") await fresh("practice");
      if (!(await question())) await tap("Canada’s history");
      await check((await h1()) === "Canada’s history", `the new round is "${await h1()}"`);
      await p.locator(".option").first().click();
      const q = await question();
      await back();
      await tap("Canada’s history");
      await settle();
      await check(hash() === "test" && (await question()) === q, "the same topic does not continue the open round");
    },
    "cards and the finish box on a small phone": async () => {
      if (desktop || pressBack) return; // a real phone has one size
      await fresh("practice");
      await tap("Canada’s history");
      await p.locator(".option").first().click();
      await back();
      // One missed question, and a topic name longer than any of ours.
      await p.evaluate(() => {
        const run = JSON.parse(localStorage.getItem("paperbeaver-run"));
        run.title = "Rights and responsibilities of citizens, territories and municipalities";
        localStorage.setItem("paperbeaver-run", JSON.stringify(run));
        const card = { box: 0, due: "2000-01-01", right: 0, wrong: 1, last: false, first: "2000-01-01", t: 1 };
        localStorage.setItem("paperbeaver-progress", JSON.stringify({ v: 1, cards: { [run.items[0].id]: card } }));
      });
      await p.reload();
      for (const width of [320, 360, 390]) {
        await p.setViewportSize({ width, height: 740 });
        await settle();
        const cards = await p.evaluate(() =>
          [...document.querySelectorAll(".card.row")].map((card) => {
            const text = card.querySelector("p");
            return {
              name: text.textContent.slice(0, 24),
              share: text.getBoundingClientRect().width / card.getBoundingClientRect().width,
              side:
                document.documentElement.scrollWidth > innerWidth ||
                [...card.querySelectorAll("*")].some((e) => e.getBoundingClientRect().right > innerWidth + 1),
            };
          }),
        );
        await check(cards.length === 2, `${width} px: ${cards.length} cards, not 2`);
        for (const c of cards) {
          await check(c.share >= 0.6, `${width} px: "${c.name}" uses ${Math.round(c.share * 100)} % of its card`);
          await check(!c.side, `${width} px: "${c.name}" runs off the side`);
        }
      }
      await fresh("today");
      await p.setViewportSize({ width: 360, height: 640 });
      await tap("Take a mock test");
      while (await p.getByRole("button", { name: /^(Skip|Next)$/ }).count())
        await p.getByRole("button", { name: /^(Skip|Next)$/ }).click();
      // A double tap on "Finish" must only ask.
      await tapTwice(control("Finish"));
      await check(
        (await p.getByText(/no answer\. A blank answer/).count()) === 1,
        "a double tap on Finish does more than ask",
      );
      for (const name of ["Keep going", "Finish and see the score", "Stop without a score"]) {
        const box = await p.getByRole("button", { name }).boundingBox();
        const end = Math.round(box.y + box.height);
        await check(box.y >= 0 && end <= 640, `360x640: "${name}" ends at ${end} px, below the screen`);
      }
    },
    "two tabs": async () => {
      await fresh();
      await tap("Take a mock test");
      const two = await ctx.newPage();
      await two.goto(`${url}#paperwork`);
      await check(/Paperwork/.test(await two.locator("h1").innerText()), "a test in one tab hides the page in another");
      const go = two.getByRole("button", { name: "Continue" });
      await check((await go.count()) === 1, "the second tab does not offer the open test");
      await tap("Stop the test");
      await beat();
      await tap("Stop without a score");
      await settle();
      await check((await go.count()) === 0, "a test stopped in one tab is still open in the other");
      await two.close();
    },
    links: async () => {
      for (const id of ["today", "practice", "test-day", "paperwork", PASSPORT]) {
        await fresh(id);
        const bad = await p.evaluate(() =>
          [...document.querySelectorAll("a")]
            .filter((a) =>
              a.getAttribute("href")?.startsWith("#")
                ? false
                : a.target !== "_blank" || !a.rel.includes("noopener") || a.protocol !== "https:",
            )
            .map((a) => a.outerHTML.slice(0, 80)),
        );
        await check(bad.length === 0, `#${id}: a link would close the app: ${bad.join(", ")}`);
      }
      if (!desktop) return;
      await fresh();
      const [tab] = await Promise.all([
        ctx.waitForEvent("page", { timeout: 4000 }).catch(() => null),
        view("Paperwork").click({ modifiers: ["ControlOrMeta"] }),
      ]);
      await check(tab !== null, "Ctrl or Command and a click does not open a view in a new tab");
      if (tab) {
        await tab.waitForLoadState();
        await check(tab.url().endsWith("#paperwork"), `the new tab shows ${tab.url()}`);
        await tab.close();
      }
      await check(hash() !== "paperwork", "the first tab moved too");
      await view("Test day").focus();
      await p.keyboard.press("Enter");
      await settle();
      await at("test-day", VIEWS["Test day"][1], "Enter key");
    },
  };
  for (const [name, run] of Object.entries(steps)) {
    part = name;
    record.step();
    say?.(name);
    try {
      await run();
    } catch (e) {
      problems.push(`${name}: stopped: ${e.message.split("\n")[0]}`);
      await record.save(p, { step: name, problem: "stopped", error: e });
    }
  }
  await p?.close();
  return { problems, checks };
}
