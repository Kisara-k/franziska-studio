import { describe, expect, it } from "vitest";
import { initialState, openConfig, openMain, patchView, returnToMain } from "./nav";

describe("navigation between the workspaces", () => {
  it("opens on the Character destination and General", () => {
    const s = initialState();
    expect(s.workspace).toBe("main");
    expect(s.destination).toBe("P02");
    expect(s.section).toBe("C01");
  });

  it("returning from configuration restores the destination, open item and unsent input", () => {
    let s = openMain(initialState(), "P03", "thread-1");
    s = patchView(s, "P03", { draft: "half a sentence", scroll: 420 });
    s = openConfig(s, "C05");
    s = openConfig(s, "C03");
    s = returnToMain(s);
    expect(s.workspace).toBe("main");
    expect(s.destination).toBe("P03");
    expect(s.views.P03).toEqual({ item: "thread-1", draft: "half a sentence", scroll: 420 });
  });

  it("entering configuration without a target opens the section last used", () => {
    let s = openConfig(initialState(), "C11");
    s = returnToMain(s);
    s = openConfig(s);
    expect(s.section).toBe("C11");
  });

  it("a link to a section opens it directly at the named setting", () => {
    const s = openConfig(initialState(), "C05", "api-key");
    expect(s.section).toBe("C05");
    expect(s.anchor).toBe("api-key");
    expect(openConfig(s, "C05").anchor).toBeNull();
  });

  it("a link from configuration to a main destination opens that destination", () => {
    let s = openMain(initialState(), "P03", "thread-1");
    s = openConfig(s, "C07");
    s = openMain(s, "P12", "rule-9");
    expect(s.workspace).toBe("main");
    expect(s.destination).toBe("P12");
    expect(s.views.P03.item).toBe("thread-1");
  });

  it("switching destinations keeps each destination's own view state", () => {
    let s = patchView(initialState(), "P03", { draft: "x" });
    s = openMain(s, "P02");
    s = openMain(s, "P03");
    expect(s.views.P03.draft).toBe("x");
  });
});
