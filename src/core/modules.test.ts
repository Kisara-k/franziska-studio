import { describe, expect, it } from "vitest";
import { destinationVisible, landingDestination, moduleFor } from "./modules";

describe("modules", () => {
  it("hides only the destinations of a module that is off", () => {
    expect(destinationVisible("P07", {})).toBe(true);
    expect(destinationVisible("P07", { personal: false })).toBe(false);
    expect(destinationVisible("P10", { activity: false })).toBe(false);
    // Tasks, Planner, Memory and Automations have no switch.
    for (const id of ["P01", "P04", "P05", "P11", "P12"]) {
      expect(destinationVisible(id, { personal: false, activity: false })).toBe(true);
    }
  });

  it("leaves a hidden destination for the character and names the module to turn on", () => {
    expect(landingDestination("P06", { personal: false })).toBe("P02");
    expect(landingDestination("P06", {})).toBe("P06");
    expect(moduleFor("P10")).toBe("activity");
    expect(moduleFor("P05")).toBeUndefined();
  });
});
