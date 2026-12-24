// The look of every window (theme-kit), over the one operation bridge: the settings live in the
// core, and each window follows a change wherever it was made.
import { createAppearance, tauriBackend } from "../theme-kit/appearance";
import { errorText, onEvent, op } from "./api";

export const appearance = createAppearance(
  tauriBackend(
    (_, input) =>
      op("theme.ui", input).catch((e) => {
        throw new Error(errorText(e));
      }),
    async (_, handler) => onEvent("theme.changed", (payload) => handler({ payload: payload.version })),
  ),
);

const system = window.matchMedia("(prefers-reduced-motion: reduce)");

/** Whether animations are off: by the Animations setting, or by Windows when it follows the system. */
export function animationsOff(): boolean {
  const setting = appearance.snapshot().state?.settings.animations ?? "system";
  return setting === "system" ? system.matches : setting === "off";
}
