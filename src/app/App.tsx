// The two application windows. Franziska (label `main`) holds the main workspace, Franziska
// Studio (label `config`) the configuration workspace; each has its own title bar in the
// application theme and each can be started and closed without the other.
// A link to the other workspace goes through the core, which brings that window forward.
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Activity, ArchiveRestore, MessageCircle, Mic, Volume2 } from "lucide-react";
import { useEffect, useState } from "react";
import { useEvent, useQuery } from "../core/api";
import { op } from "../core/api";
import { useActiveTurns, useJobs, useVoiceStatus } from "../core/state";
import { ConfigWorkspace, sectionLabel } from "../config/ConfigWorkspace";
import { MainWorkspace, destinationLabel } from "../main/MainWorkspace";
import { type OpenRequest, type WindowRole, bindWindow, nav, useNav } from "./nav";
import { OperationsPanel } from "./Panels";
import { TitleBar } from "./TitleBar";
import { WindowActivityExtras } from "./WindowActivityExtras";
import "./app.css";

declare global {
  interface Window {
    /** Where the configuration window was asked to open, set by the core when it creates it. */
    __FRANZISKA_OPEN__?: OpenRequest;
  }
}

function useWindowRole(role: WindowRole) {
  // Bound during render so that the first links already know where they lead.
  bindWindow(role, (request) => void op("shell.open", request).catch(() => {}));
  useEvent("shell.open", (payload) => nav.handleOpen(payload ?? {}));
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.ctrlKey && e.key === ",") {
        e.preventDefault();
        if (role === "main") nav.openConfig();
        else void getCurrentWindow().close();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [role]);
}

/** Franziska, the agent window: the main workspace. */
export function App() {
  useWindowRole("main");
  const state = useNav();
  return (
    <div className="window">
      <TitleBar name="Franziska" place={destinationLabel(state.destination)}>
        <WindowActivity />
      </TitleBar>
      <MainWorkspace hidden={false} destination={state.destination} />
    </div>
  );
}

const initialRequest = window.__FRANZISKA_OPEN__;

/** Franziska Studio: the configuration workspace, in a window of its own. */
export function ConfigApp() {
  useWindowRole("config");
  useEffect(() => {
    if (initialRequest) nav.handleOpen(initialRequest);
  }, []);
  const state = useNav();
  return (
    <div className="window">
      <TitleBar name="Franziska Studio" place={sectionLabel(state.section)} accent>
        <WindowActivity />
      </TitleBar>
      <ConfigWorkspace
        section={state.section}
        anchor={state.anchor}
        onSection={(s) => nav.openConfig(s)}
        onOpenMain={(destination, item) => nav.openMain(destination, item)}
      />
    </div>
  );
}

/** Running activity and things needing attention; shown in both windows. */
function WindowActivity() {
  const turns = useActiveTurns().data ?? [];
  const jobs = useJobs().data ?? [];
  const voice = useVoiceStatus().data;
  const [panel, setPanel] = useState<"operations" | null>(null);
  const restore = useQuery<{ review_pending: boolean }>("settings.get", { key: "restore" }, [
    "settings.changed",
  ]).data;
  const running = jobs.filter((j) => !j.finished_at).length;
  const failed = jobs.some((j) => j.status === "failed" || j.status === "partial");
  return (
    <div className="activity" aria-label="Running activity">
      {restore?.review_pending && (
        <button className="activity-item attention" onClick={() => nav.openConfig("C11", "restore-review")}>
          <ArchiveRestore aria-hidden />
          Restore needs review
        </button>
      )}
      {voice?.listening && (
        <button
          className="activity-item live"
          onClick={() => op("voice.listen_stop", {})}
          title="Listening. Click to send what was said."
        >
          <span className="pulse" aria-hidden />
          <Mic aria-hidden />
          Listening
        </button>
      )}
      {voice?.speaking && (
        <button
          className="activity-item live"
          onClick={() => op("voice.stop_speaking")}
          title="Speaking. Click to stop."
        >
          <Volume2 aria-hidden />
          Speaking
        </button>
      )}
      {turns.map((turn) => (
        <button
          key={turn.thread_id}
          className="activity-item live"
          onClick={() => nav.openMain("P03", turn.thread_id)}
          title="A reply is in progress. Open the conversation."
        >
          <span className="pulse" aria-hidden />
          <MessageCircle aria-hidden />
          Replying
        </button>
      ))}
      <WindowActivityExtras />
      <button
        className={`activity-item ${failed ? "attention" : ""}`}
        aria-label={`Background operations, ${running} running`}
        aria-expanded={panel === "operations"}
        title="Background operations"
        onClick={() => setPanel(panel === "operations" ? null : "operations")}
      >
        <Activity aria-hidden />
        {running > 0 && <span className="count">{running}</span>}
      </button>
      {panel === "operations" && <OperationsPanel onClose={() => setPanel(null)} />}
    </div>
  );
}
