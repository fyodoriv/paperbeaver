import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import { question } from "../exam/core";
import { Why } from "../exam/Session";

afterEach(cleanup);
const warns = (id: string) => {
  cleanup();
  const q = question(id);
  if (!q) throw new Error(`no question ${id}`);
  render(<Why q={q} />);
  return screen.queryByText(/can be months late\. Check it on the province’s or territory’s own website/) !== null;
};

test("an answer that rests on one late list says so", () => {
  for (const place of ["quebec", "prince-edward-island"])
    expect(warns(`lieutenant-governor-${place}`), place).toBe(true);
  for (const place of ["nova-scotia", "yukon"]) expect(warns(`leader-opposition-${place}`), place).toBe(true);
  // A second page, or another source: no warning.
  expect(warns("lieutenant-governor-alberta")).toBe(false);
  expect(warns("lieutenant-governor-newfoundland-and-labrador")).toBe(false);
  expect(warns("premier-northwest-territories")).toBe(false);
  expect(warns("premier-alberta")).toBe(false);
});
