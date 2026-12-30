import { expect, test } from "vitest";
import { type Place, gaps } from "../exam/core";

// A legislature's home page names no opposition leader. This library's list does.
test("an opposition leader is looked up on a page that names them", () => {
  const without: Place[] = ["british-columbia", "manitoba", "new-brunswick", "prince-edward-island"];
  for (const place of without) {
    const gap = gaps(place).find((g) => g.office === "opposition");
    expect(gap?.href, place).toBe(
      "https://www.legassembly.sk.ca/library/research-help/premiers-of-canada-and-leaders-of-opposition/",
    );
    expect(gap?.label, place).toBe("Saskatchewan Legislative Library’s list");
  }
});
