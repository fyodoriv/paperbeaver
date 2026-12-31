import { expect, test } from "vitest";
import { gaps, type Place } from "../exam/core";

// A legislature's home page names no opposition leader. This library's list does.
test("an opposition leader is looked up on a page that names them", () => {
  const without: Place[] = ["british-columbia", "new-brunswick", "prince-edward-island"];
  for (const place of without) {
    const gap = gaps(place).find((g) => g.office === "opposition");
    expect(gap?.href, place).toBe(
      "https://www.legassembly.sk.ca/library/research-help/premiers-of-canada-and-leaders-of-opposition/",
    );
    expect(gap?.label, place).toBe("Saskatchewan Legislative Library’s list");
  }
});

// The library's list can show a former leader in Manitoba. The Assembly's own list of members does not.
test("the Manitoba opposition leader is looked up on the Assembly's own page", () => {
  const gap = gaps("manitoba").find((g) => g.office === "opposition");
  expect(gap?.label).toBe("Legislative Assembly of Manitoba, members");
  expect(gap?.href).toBe("https://www.gov.mb.ca/legislature/members/mla_bio_living.html");
});

// The only page that named these two as Premier refuses the hosted check, so no question asks.
test("Prince Edward Island and Yukon say the Premier is not covered, with a page that names them", () => {
  for (const place of ["prince-edward-island", "yukon"] as Place[])
    expect(
      gaps(place).find((g) => g.office === "premier"),
      place,
    ).toEqual({
      office: "premier",
      name: "Premier",
      why: "Our check could not read an official page that names them as Premier.",
      label: "Saskatchewan Legislative Library’s list",
      href: "https://www.legassembly.sk.ca/library/research-help/premiers-of-canada-and-leaders-of-opposition/",
    });
});
