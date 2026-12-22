// C05 Models: the shared Models page, on this application's one operation for it.
import { useEffect, useRef, useState } from "react";
import { ModelsPage } from "../agent-kit/models";
import { isOpError, op } from "../core/api";
import "./config.css";

function call(cmd: string, args: object) {
  return op("models.ui", { cmd, args }).catch((e: unknown) => {
    // The page reads errors as { kind, message }.
    throw isOpError(e) ? { kind: e.code, message: e.message } : e;
  });
}

export function Models() {
  const root = useRef<HTMLDivElement>(null);
  // The page asks each provider whether it is there, so it waits until it is looked at.
  const [seen, setSeen] = useState(false);
  useEffect(() => {
    const watch = new IntersectionObserver((entries) => {
      if (entries.some((e) => e.isIntersecting)) setSeen(true);
    });
    watch.observe(root.current!);
    return () => watch.disconnect();
  }, []);

  return (
    <div ref={root} className="models-section">
      <div className="page-head">
        <div>
          <h1>Models</h1>
          <p>
            Which model each of her tasks runs on. Presets are shared with your other applications, and
            nothing is chosen until you choose it.
          </p>
        </div>
      </div>
      {seen && <ModelsPage call={call} app="franziska" />}
    </div>
  );
}
