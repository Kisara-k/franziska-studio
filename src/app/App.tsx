// The primary window: a status bar that belongs to the window and, below it, one of two
// workspaces. Both stay mounted so that switching is a view change and nothing is lost.
import { Activity, ArchiveRestore, MessageCircle, Mic, Volume2 } from "lucide-react";
import { useEffect, useState } from "react";
import { useEvent, useQuery } from "../core/api";
import { op } from "../core/api";
import { useActiveTurns, useJobs, useVoiceStatus } from "../core/state";
import { ConfigWorkspace, sectionLabel } from "../config/ConfigWorkspace";
import { MainWorkspace, destinationLabel } from "../main/MainWorkspace";
import { nav, useNav } from "./nav";
import { OperationsPanel } from "./Panels";
import { WindowActivityExtras } from "./WindowActivityExtras";
import "./app.css";

export function App() {
  const state = useNav();
  useEvent("shell.open", (payload) => nav.handleOpen(payload ?? {}));

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.ctrlKey && e.key === ",") {
        e.preventDefault();
        if (nav.get().workspace === "config") nav.returnToMain();
        else nav.openConfig();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  const inConfig = state.workspace === "config";
  return (
    <div className="window">
      <header className="statusbar">
        <div className="where">
          <span className={`workspace-name ${inConfig ? "config" : ""}`}>
            {inConfig ? "Configuration" : "Franziska Studio"}
          </span>
          <span className="place">
            {inConfig ? sectionLabel(state.section) : destinationLabel(state.destination)}
          </span>
        </div>
        <WindowActivity />
      </header>
      <MainWorkspace hidden={inConfig} destination={state.destination} />
      <ConfigWorkspace
        hidden={!inConfig}
        section={state.section}
        anchor={state.anchor}
        onSection={(s) => nav.openConfig(s)}
        onReturn={() => nav.returnToMain()}
        onOpenMain={(destination, item) => nav.openMain(destination, item)}
      />
    </div>
  );
}

/** Running activity and things needing attention; reachable from both workspaces. */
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
          title="Speaking. Click to stop the speech only."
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
