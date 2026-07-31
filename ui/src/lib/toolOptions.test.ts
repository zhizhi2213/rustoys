import { describe, expect, it } from "vitest";
import { TOOL_OPTIONS, defaultOptions } from "./toolOptions";

describe("defaultOptions", () => {
  it("returns mixed-type defaults for uuid", () => {
    expect(defaultOptions("uuid")).toEqual({
      version: "v4",
      count: 5,
      uppercase: false,
      noHyphens: false,
    });
  });
  it("returns empty object for tools without options", () => {
    expect(defaultOptions("jwt-decode")).toEqual({});
  });
  it("declares generator entries", () => {
    for (const id of ["hash", "uuid", "lorem", "password", "qrcode"]) {
      expect(TOOL_OPTIONS[id]?.length, id).toBeGreaterThan(0);
    }
  });
});
