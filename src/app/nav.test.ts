import { describe, expect, it } from "vitest";
import { applyRequest, initialState, openConfig, openMain, patchView, requestRole } from "./nav";

describe("navigation in each window", () => {
  it("opens on Today and General", () => {
    const s = initialState();
    expect(s.destination).toBe("P01");
    expect(s.section).toBe("C01");
  });

  it("a configuration request leaves the main workspace exactly as it was", () => {
    let s = openMain(initialState(), "P03", "thread-1");
    s = patchView(s, "P03", { draft: "half a sentence", scroll: 420 });
    const after = applyRequest(s, "main", { workspace: "config", target: "C05" });
    expect(after).toBe(s);
    expect(after.views.P03).toEqual({ item: "thread-1", draft: "half a sentence", scroll: 420 });
  });

  it("opening configuration without a target stays on the section last used", () => {
    let s = openConfig(initialState(), "C11");
    s = applyRequest(s, "config", { workspace: "config" });
    expect(s.section).toBe("C11");
  });

  it("a link to a section opens it directly at the named setting", () => {
    const s = openConfig(initialState(), "C05", "api-key");
    expect(s.section).toBe("C05");
    expect(s.anchor).toBe("api-key");
    expect(openConfig(s, "C05").anchor).toBeNull();
  });

  it("a request is for configuration when it says so or names a section", () => {
    expect(requestRole({ workspace: "config" })).toBe("config");
    expect(requestRole({ target: "C12" })).toBe("config");
    expect(requestRole({ workspace: "main", target: "P03" })).toBe("main");
    expect(requestRole({})).toBe("main");
  });

  it("the main window opens a destination and item from a request", () => {
    const s = applyRequest(initialState(), "main", { workspace: "main", target: "P12", item: "rule-9" });
    expect(s.destination).toBe("P12");
    expect(s.views.P12.item).toBe("rule-9");
    expect(applyRequest(s, "config", { workspace: "main", target: "P03" })).toBe(s);
  });

  it("switching destinations keeps each destination's own view state", () => {
    let s = patchView(initialState(), "P03", { draft: "x" });
    s = openMain(s, "P02");
    s = openMain(s, "P03");
    expect(s.views.P03.draft).toBe("x");
  });
});
