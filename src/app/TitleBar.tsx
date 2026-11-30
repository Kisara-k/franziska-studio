// The window's own title bar, drawn in the application theme in place of the system one.
// Empty parts of the bar move the window (a double click maximizes); the buttons on the right
// minimize, maximize or restore, and close it. Closing follows the window's own close rules.
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Copy, Minus, Square, X } from "lucide-react";
import { type ReactNode, useEffect, useMemo, useState } from "react";

export function TitleBar(props: { name: string; place: string; accent?: boolean; children?: ReactNode }) {
  const win = useMemo(() => getCurrentWindow(), []);
  const [maximized, setMaximized] = useState(false);
  // The core names a development or test profile in the window title; the bar shows it too.
  const [profile, setProfile] = useState<string | null>(null);
  useEffect(() => {
    void win.title().then((t) => setProfile(/\[(\w+) profile\]/.exec(t)?.[1] ?? null));
  }, [win]);

  useEffect(() => {
    let stop: (() => void) | undefined;
    let live = true;
    const sync = () => win.isMaximized().then((m) => live && setMaximized(m));
    void sync();
    void win.onResized(sync).then((unlisten) => {
      if (live) stop = unlisten;
      else unlisten();
    });
    return () => {
      live = false;
      stop?.();
    };
  }, [win]);

  return (
    <header className="statusbar titlebar" data-tauri-drag-region>
      <div className="where" data-tauri-drag-region>
        <span className={`workspace-name ${props.accent ? "config" : ""}`} data-tauri-drag-region>
          {props.name}
        </span>
        <span className="place" data-tauri-drag-region>
          {props.place}
        </span>
        {profile && <span className="chip warning">{profile} profile</span>}
      </div>
      {props.children}
      <div className="window-controls">
        <button type="button" aria-label="Minimize" title="Minimize" onClick={() => win.minimize()}>
          <Minus aria-hidden />
        </button>
        <button
          type="button"
          aria-label={maximized ? "Restore" : "Maximize"}
          title={maximized ? "Restore" : "Maximize"}
          onClick={() => win.toggleMaximize()}
        >
          {maximized ? <Copy aria-hidden className="restore" /> : <Square aria-hidden />}
        </button>
        <button type="button" className="close" aria-label="Close" title="Close" onClick={() => win.close()}>
          <X aria-hidden />
        </button>
      </div>
    </header>
  );
}
