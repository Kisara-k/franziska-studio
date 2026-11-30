// The primary window: a status bar that belongs to the window and, below it, one of two
// workspaces. Both stay mounted so that switching is a view change and nothing is lost.
import { ArchiveRestore, MessageCircle } from "lucide-react";
import { useEffect } from "react";
import { useEvent, useQuery } from "../core/api";
import { useActiveTurns } from "../core/state";
import { ConfigWorkspace, sectionLabel } from "../config/ConfigWorkspace";
import { MainWorkspace, destinationLabel } from "../main/MainWorkspace";
import { nav, useNav } from "./nav";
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
  const restore = useQuery<{ review_pending: boolean }>("settings.get", { key: "restore" }, [
    "settings.changed",
  ]).data;
  return (
    <div className="activity" aria-label="Running activity">
      {restore?.review_pending && (
        <button className="activity-item attention" onClick={() => nav.openConfig("C11", "restore-review")}>
          <ArchiveRestore aria-hidden />
          Restore needs review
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
    </div>
  );
}
