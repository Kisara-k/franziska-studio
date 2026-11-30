import { getCurrentWindow } from "@tauri-apps/api/window";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./app/App";
import { CharacterWindow } from "./character/CharacterWindow";
import "./design/base.css";

// One frontend serves every window; the window's label selects the surface.
const label = getCurrentWindow().label;
const surfaces: Record<string, () => React.ReactNode> = {
  main: () => <App />,
  character: () => <CharacterWindow />,
};

createRoot(document.getElementById("root")!).render(
  <StrictMode>{(surfaces[label] ?? surfaces.main)()}</StrictMode>,
);
