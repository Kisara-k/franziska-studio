// Runs the real application for the demos, apart from everything else: its own identifier (so its
// own data folder and lock), its own shared folder, a scripted model, and only the character's
// window, which takes no focus and stands on the second monitor.
//
// `node scripts/demo/app.mjs` starts it and leaves it running, so that `pnpm demo <item>` is quick
// while working on a scene. Otherwise `pnpm demo` starts it and stops it again.
import { spawn } from "node:child_process";
import { existsSync, cpSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import path from "node:path";
import { DatabaseSync } from "node:sqlite";
import { fileURLToPath } from "node:url";
import { migrate, seed } from "./data.mjs";
import { MODEL, startModel } from "./model.mjs";

const root = fileURLToPath(new URL("../..", import.meta.url));
// Must end in .test: only then does the application keep away from personal data (lib.rs).
const IDENTIFIER = "studio.franziska.demo.test";
const PROFILE = path.join(process.env.APPDATA, IDENTIFIER);
const WEBVIEW = path.join(process.env.LOCALAPPDATA, IDENTIFIER);
const SHARED = path.join(PROFILE, "shared");
const VITE_PORT = 1427;
export const CDP_PORT = 9227;
const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

const answers = () =>
  fetch(`http://127.0.0.1:${CDP_PORT}/json`).then(
    async (r) => (await r.json()).some((t) => t.url.startsWith(`http://localhost:${VITE_PORT}`)),
    () => false,
  );
const taken = (port) =>
  new Promise((done) => {
    const probe = createServer();
    probe.once("error", () => done(true));
    probe.listen(port, "127.0.0.1", () => probe.close(() => done(false)));
  });

/** Points every task of hers at the scripted model. The application reads this file on each use. */
function chooseModel(url) {
  const preset = (id, name) => ({ builtin: true, id, name, provider: "ollama", model: MODEL, reasoning: null });
  mkdirSync(path.join(SHARED, "models"), { recursive: true });
  const task = (id, name, description, needs, start) => [
    `franziska.${id}`,
    { app: "franziska", name, description, needs: [needs], preset: start, starts_at: start },
  ];
  writeFileSync(
    path.join(SHARED, "models/models.json"),
    JSON.stringify({
      version: 1,
      presets: [preset("quick", "Quick"), preset("standard", "Standard"), preset("deep", "Deep")],
      providers: { ollama: { base_url: url } },
      tasks: Object.fromEntries([
        task("chat", "Chat", "Talks with you and uses her tools", "tools", "standard"),
        task("remember", "Remember", "Saves what is worth keeping after a conversation", "schema", "quick"),
      ]),
    }),
  );
}

function openDb(first) {
  const db = new DatabaseSync(path.join(PROFILE, "franziska.db"));
  if (first) {
    db.exec("PRAGMA journal_mode=WAL");
    migrate(db, root);
  }
  return db;
}

/** Joins the running demo application, or starts one. */
export async function startApp() {
  const model = await startModel();
  const joined = await answers();
  let child, stopped = false;
  if (!joined) {
    for (const port of [VITE_PORT, CDP_PORT]) if (await taken(port)) throw new Error(`Port ${port} is in use by another program`);
    rmSync(PROFILE, { recursive: true, force: true });
    mkdirSync(path.join(PROFILE, "characters"), { recursive: true });
    // A 3D character to choose from, if the test profile has downloaded the sample. Only read.
    const sample = path.join(process.env.APPDATA, "studio.franziska.desktop.test/characters/sample-vrm1");
    if (existsSync(sample)) cpSync(sample, path.join(PROFILE, "characters/sample-vrm1"), { recursive: true });
    const db = openDb(true);
    seed(db);
    db.close();
    chooseModel(model.url);
    const config = {
      productName: "Franziska",
      identifier: IDENTIFIER,
      build: { devUrl: `http://localhost:${VITE_PORT}`, beforeDevCommand: `pnpm exec vite --port ${VITE_PORT}` },
    };
    console.log("Starting Franziska (the first build takes several minutes)");
    let log = "";
    child = spawn(
      process.execPath,
      [path.join(root, "node_modules/@tauri-apps/cli/tauri.js"), "dev", "--no-watch", "--config", JSON.stringify(config)],
      {
        cwd: root,
        windowsHide: true,
        stdio: ["ignore", "pipe", "pipe"],
        env: {
          ...process.env,
          AGENTIC_SHARED_DIR: SHARED,
          AGENTIC_PRESETS_DIR: path.join(SHARED, "presets"),
          // A covered window must go on drawing.
          WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${CDP_PORT} --disable-features=CalculateNativeWinOcclusion --disable-backgrounding-occluded-windows --disable-renderer-backgrounding`,
        },
      },
    );
    for (const stream of [child.stdout, child.stderr]) stream.on("data", (d) => (log = (log + d).slice(-4000)));
    while (!(await answers())) {
      if (child.exitCode !== null) throw new Error(`The application did not start\n${log}`);
      await sleep(500);
    }
    await sleep(3000);
  } else chooseModel(model.url);

  return {
    model,
    /** The starting point again. The page must be loaded anew after it. */
    reset() {
      const db = openDb();
      seed(db);
      db.close();
    },
    /** `quit` ends the application from inside, as its tray menu does. */
    async stop(quit) {
      if (stopped) return;
      stopped = true;
      model.stop();
      if (!child) return;
      await quit?.().catch(() => {});
      for (let i = 0; i < 30 && child.exitCode === null; i++) await sleep(300);
      if (child.exitCode === null)
        await new Promise((done) => spawn("taskkill", ["/PID", child.pid, "/T", "/F"], { stdio: "ignore", windowsHide: true }).on("close", done));
      for (const folder of [PROFILE, WEBVIEW]) rmSync(folder, { recursive: true, force: true, maxRetries: 20, retryDelay: 300 });
    },
  };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const app = await startApp();
  console.log("Running. Ctrl+C ends it.");
  process.on("SIGINT", () => app.stop().then(() => process.exit(0)));
  setInterval(() => {}, 1e6);
}
