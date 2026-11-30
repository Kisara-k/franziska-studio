// Continuity on the Character destination: the ongoing topics the character is following.
import { Check, X } from "lucide-react";
import { nav } from "../app/nav";
import { op, useQuery } from "../core/api";
import { useModule } from "../core/modules";
import { formatTime } from "../design/ui";

interface Topic {
  id: string;
  title: string;
  summary: string;
  thread_id: string | null;
  updated_at: string;
}

export function HomeExtras() {
  const topics = useQuery<Topic[]>("topic.list", null, ["topic.changed", "conversation.changed"]).data ?? [];
  // Ongoing topics are part of memory and leave with it.
  if (!useModule("memory")) return null;
  return (
    <section className="section">
      <div className="row" style={{ justifyContent: "space-between" }}>
        <h2>Ongoing topics</h2>
        <button className="btn quiet small" onClick={() => nav.openMain("P11")}>
          Memory
        </button>
      </div>
      {topics.length === 0 ? (
        <p className="hint">
          When something comes up that you keep returning to, the character keeps track of it here.
        </p>
      ) : (
        <div className="records">
          {topics.map((t) => (
            <div className="record" key={t.id}>
              <div className="grow">
                <div className="record-title">{t.title}</div>
                {t.summary && <div className="muted selectable">{t.summary}</div>}
                <div className="record-meta">
                  <span>Last touched {formatTime(t.updated_at)}</span>
                  {t.thread_id && (
                    <button className="linkbtn" onClick={() => nav.openMain("P03", t.thread_id)}>
                      Continue
                    </button>
                  )}
                </div>
              </div>
              <div className="record-actions">
                <button
                  className="btn quiet small icon"
                  aria-label={`Close the topic ${t.title}`}
                  title="Close: it is no longer followed"
                  onClick={() => op("topic.close", { id: t.id })}
                >
                  <Check aria-hidden />
                </button>
                <button
                  className="btn quiet small icon"
                  aria-label={`Delete the topic ${t.title}`}
                  title="Delete"
                  onClick={() => op("topic.delete", { id: t.id })}
                >
                  <X aria-hidden />
                </button>
              </div>
            </div>
          ))}
        </div>
      )}
    </section>
  );
}
