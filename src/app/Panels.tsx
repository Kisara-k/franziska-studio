// Shared panels of the primary window. They belong to the window, not to a workspace, and
// are reachable from both.
import { Activity, CheckCircle2, CircleAlert, CircleSlash, Loader } from "lucide-react";
import { type ReactNode, useEffect, useRef } from "react";
import { op } from "../core/api";
import { type Job, useJobs } from "../core/state";
import { formatTime } from "../design/ui";
import { nav } from "./nav";

/** A panel that drops from the status bar. Escape or a click outside closes it. */
export function Panel(props: {
  title: string;
  onClose: () => void;
  children: ReactNode;
  actions?: ReactNode;
}) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const opener = document.activeElement as HTMLElement | null;
    ref.current?.focus();
    const onDown = (e: MouseEvent) => {
      if (ref.current && !ref.current.contains(e.target as Node) && !opener?.contains(e.target as Node)) {
        props.onClose();
      }
    };
    document.addEventListener("mousedown", onDown);
    return () => {
      document.removeEventListener("mousedown", onDown);
      opener?.focus();
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  return (
    <div
      className="panel"
      role="dialog"
      aria-label={props.title}
      tabIndex={-1}
      ref={ref}
      onKeyDown={(e) => e.key === "Escape" && props.onClose()}
    >
      <div className="panel-head">
        <h2>{props.title}</h2>
        <div className="row">{props.actions}</div>
      </div>
      <div className="panel-body">{props.children}</div>
    </div>
  );
}

const statusIcon = {
  pending: Loader,
  running: Loader,
  completed: CheckCircle2,
  failed: CircleAlert,
  partial: CircleAlert,
  cancelled: CircleSlash,
};
const statusLabel = {
  pending: "Waiting",
  running: "Running",
  completed: "Completed",
  failed: "Failed",
  partial: "Partly done",
  cancelled: "Cancelled",
};

function JobRow({ job, onNavigate }: { job: Job; onNavigate: () => void }) {
  const Icon = statusIcon[job.status];
  const running = !job.finished_at;
  return (
    <div className={`panel-row status-${job.status}`}>
      <Icon aria-hidden />
      <div className="grow">
        <div className="title">{job.title}</div>
        <div className="hint">
          {statusLabel[job.status]}
          {running && job.progress != null ? `, ${Math.round(job.progress * 100)}%` : ""}
          {job.finished_at ? `, ${formatTime(job.finished_at)}` : ""}
        </div>
        {job.detail && <div className="detail selectable">{job.detail}</div>}
        {running && job.progress != null && (
          <div
            className="progress"
            role="progressbar"
            aria-valuenow={Math.round(job.progress * 100)}
            aria-valuemin={0}
            aria-valuemax={100}
          >
            <div style={{ width: `${job.progress * 100}%` }} />
          </div>
        )}
        <div className="row" style={{ marginTop: 6 }}>
          {running && (
            <button className="btn small" onClick={() => op("job.cancel", { id: job.id }).catch(() => {})}>
              Cancel
            </button>
          )}
          {job.origin && (
            <button
              className="btn small quiet"
              onClick={() => {
                nav.handleOpen({ target: job.origin });
                onNavigate();
              }}
            >
              Open where it started
            </button>
          )}
          {job.status === "failed" && (
            <button
              className="btn small quiet"
              onClick={() => {
                nav.openConfig("C12");
                onNavigate();
              }}
            >
              Diagnostics
            </button>
          )}
        </div>
      </div>
    </div>
  );
}

/** U7 Background operations: actual status of each job with its own cancel action. */
export function OperationsPanel({ onClose }: { onClose: () => void }) {
  const jobs = useJobs().data ?? [];
  return (
    <Panel
      title="Background operations"
      onClose={onClose}
      actions={
        jobs.some((j) => j.finished_at) && (
          <button className="btn small quiet" onClick={() => op("job.clear_finished")}>
            Clear finished
          </button>
        )
      }
    >
      {jobs.length === 0 ? (
        <div className="empty">
          <Activity aria-hidden />
          <div className="title">Nothing running</div>
          <div>Longer work, such as downloads and backups, shows here with its real status.</div>
        </div>
      ) : (
        jobs.map((job) => <JobRow key={job.id} job={job} onNavigate={onClose} />)
      )}
    </Panel>
  );
}
