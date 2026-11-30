import { getCurrentWindow } from "@tauri-apps/api/window";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App, ConfigApp } from "./app/App";
import { CharacterWindow } from "./character/CharacterWindow";
import { NextWidget, QuickSurface, TimerWidget, WheelSurface } from "./surfaces/Surfaces";
import { ExtraSurfaces } from "./surfaces/ExtraSurfaces";
import "./design/base.css";

// One frontend serves every window; the window's label selects the surface.
const label = getCurrentWindow().label;
const surfaces: Record<string, () => React.ReactNode> = {
  main: () => <App />,
  config: () => <ConfigApp />,
  character: () => <CharacterWindow />,
  quick: () => <QuickSurface />,
  wheel: () => <WheelSurface />,
  "widget-timer": () => <TimerWidget />,
  "widget-next": () => <NextWidget />,
  ...ExtraSurfaces,
};

createRoot(document.getElementById("root")!).render(
  <StrictMode>{(surfaces[label] ?? surfaces.main)()}</StrictMode>,
);
