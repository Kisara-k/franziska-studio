// Puts any of the application's windows on the one page the demos record.
//
// Every window of the application is the same page, which picks what to show by the window's
// name. The demos keep only the character's real window and give its page the name of the window
// to show, or, for the desktop scenes, place several of them on a painted desktop. Nothing is
// imitated: each part is the real interface on the real core. It saves opening windows that
// would take the keyboard focus and appear on the first monitor.
// About the size the main window opens at (1180 x 780); a video has the shape its frame needs.
const PICTURE = { width: 1180, height: 780, deviceScaleFactor: 2 };
// A recording has as many pixels as the page would have on the real monitor, whatever factor is
// set here. It must keep one size from start to end, so the desktop is scaled up to it, and at
// the monitor's scale the size must be whole pixels: with 1200 x 750 at 125% no frame arrived.
const VIDEO = { width: 1216, height: 760, deviceScaleFactor: 2 };
// Small, so that her small windows are large in the frame.
const DESKTOP = { width: 960, height: 600, deviceScaleFactor: 2.5 };

/** Runs before the page's own scripts, in the page and in each part of the desktop. */
function takeName() {
  const inside = window !== window.top;
  const name = inside ? new URLSearchParams(location.search).get("as") : sessionStorage.demoAs;
  if (!name) return;
  const { currentWindow, currentWebview } = window.__TAURI_INTERNALS__.metadata;
  currentWindow.label = currentWebview.label = name;
  if (inside) {
    // Taking a picture changes this for a moment, and her figure then clears itself.
    Object.defineProperty(window, "devicePixelRatio", { value: 2.5 });
    // The core delivers its events to the top page only, so what listens here is known there too.
    const [mine, top] = [window, window.top].map((w) => w.__TAURI_INTERNALS__.callbacks);
    mine.set = (id, callback) => {
      top.set(id, callback);
      return Map.prototype.set.call(mine, id, callback);
    };
  }
  const seeThrough = !["franziska", "config", "desktop"].includes(name);
  const dress = () => {
    const root = document.documentElement;
    if (!root) return false;
    if (inside) {
      const look = window.parent.document.getElementById("theme-kit-css");
      if (look) root.prepend(look.cloneNode(true));
      // Her speech bubble is drawn behind her, which hides its words (a fault of the
      // application, seen 2026-12-25). Remove this once the application puts it in front.
      const front = document.createElement("style");
      front.textContent = ".bubble { z-index: 1; }";
      root.append(front);
      root.dataset.theme = window.parent.document.documentElement.dataset.theme;
    }
    if (seeThrough) root.dataset.seeThrough = "";
    else delete root.dataset.seeThrough;
    return true;
  };
  if (!dress()) new MutationObserver((_, seen) => dress() && seen.disconnect()).observe(document, { childList: true });
  document.addEventListener("DOMContentLoaded", dress);
  // Folders are shown with the Windows account in them: the pictures say "you" instead.
  new MutationObserver((changes) => {
    for (const { addedNodes } of changes)
      for (const added of addedNodes) {
        const texts = document.createTreeWalker(added, NodeFilter.SHOW_TEXT);
        for (let t = texts.currentNode; t; t = texts.nextNode())
          if (t.nodeType === 3 && /\\Users\\(?!you\\)/.test(t.data)) t.data = t.data.replace(/(\\Users\\)[^\\]+/g, "$1you");
      }
  }).observe(document, { childList: true, subtree: true });
}

/** The painted desktop: a wallpaper, a plain document someone is working on, and her windows. */
function paint(parts) {
  const place = ({ name, ...box }) => {
    const frame = document.createElement("iframe");
    frame.name = name;
    frame.src = `/?as=${name}`;
    for (const [side, value] of Object.entries(box)) frame.style[side] = `${value}px`;
    document.getElementById("desk").append(frame);
  };
  if (document.getElementById("desk")) return parts.forEach(place);
  const desk = document.createElement("div");
  desk.id = "desk";
  desk.innerHTML = `<style>
    #desk { position: fixed; left: 0; top: 0; width: 960px; height: 600px; transform-origin: 0 0; z-index: 2147483000; overflow: hidden;
      background: radial-gradient(900px 600px at 78% 12%, #f3b98a55, transparent), radial-gradient(1000px 700px at 10% 100%, #2f6f7a, transparent), linear-gradient(160deg, #35507a, #5b5a86 55%, #a9717f); }
    #desk iframe { position: absolute; border: 0; background: transparent; }
    #desk .doc { position: absolute; left: 70px; top: 60px; width: 640px; height: 600px; zoom: .75; border-radius: 10px; background: #f6f3ee; box-shadow: 0 20px 50px #0005; overflow: hidden; }
    #desk .doc::before { content: ""; display: block; height: 34px; background: #e4dfd6; }
    #desk .doc i { display: block; height: 10px; border-radius: 5px; background: #cfc8bc; margin: 20px 56px 0; }
    #desk .bar { position: absolute; inset: auto 0 0; height: 40px; zoom: .75; background: #1a2233cc; display: flex; justify-content: center; align-items: center; gap: 14px; }
    #desk .bar b { width: 20px; height: 20px; border-radius: 6px; background: #ffffff55; }
  </style>
  <div class="doc"><i style="width:46%;height:18px;background:#a89f90"></i>${[82, 78, 84, 60, 0, 80, 84, 72, 81, 38, 0, 76, 83, 55].map((w) => `<i style="width:${w}%"></i>`).join("")}</div>
  <div class="bar"><b></b><b></b><b></b><b></b></div>`;
  desk.style.transform = `scale(${innerWidth / 960})`;
  document.body.append(desk);
  parts.forEach(place);
}

/** The sizes of her small windows (shell.rs), and where they stand on the painted desktop. */
export const PARTS = {
  character: { name: "character", width: 260, height: 490, right: 50, bottom: 26 },
  quick: { name: "quick", width: 460, height: 300, left: 170, top: 225 },
  wheel: { name: "wheel", width: 360, height: 360, left: 70, top: 200 },
  timer: { name: "widget-timer", width: 230, height: 96, left: 370, top: 36 },
  next: { name: "widget-next", width: 280, height: 110, left: 320, top: 142 },
};
/** The part of the page that is one of her small windows. */
export const part = (page, { name }) => page.frameLocator(`iframe[name="${name}"]`);

export async function openStage(page) {
  const cdp = await page.context().newCDPSession(page);
  await page.addInitScript(takeName);
  const op = (name, input = null) => page.evaluate(([name, input]) => window.__TAURI_INTERNALS__.invoke("op", { name, input }), [name, input]);
  return {
    page,
    op,
    /** Shows a window by name ("franziska", "config") or a list of parts on the desktop. */
    async show(what, forVideo) {
      const parts = Array.isArray(what) ? what : null;
      await page.mouse.move(1, 1);
      await cdp.send("Emulation.setDeviceMetricsOverride", { ...(forVideo ? VIDEO : parts ? DESKTOP : PICTURE), mobile: false });
      await page.evaluate((name) => (sessionStorage.demoAs = name), parts ? "desktop" : what);
      await page.reload();
      if (parts) {
        await page.waitForFunction(() => window.__TAURI_EVENT_PLUGIN_INTERNALS__);
        await this.add(...parts);
      } else await page.locator(".navitem").first().waitFor();
      await page.waitForTimeout(700);
    },
    /** Opens more of her small windows on the desktop. */
    async add(...parts) {
      await page.evaluate(paint, parts);
      for (const one of parts) await part(page, one).locator("#root > *").first().waitFor();
      // Her figure is drawn a while after her window is there.
      if (parts.includes(PARTS.character)) await page.waitForTimeout(2000);
    },
    async restore() {
      await page.evaluate(() => sessionStorage.clear());
      await cdp.send("Emulation.clearDeviceMetricsOverride");
    },
  };
}
