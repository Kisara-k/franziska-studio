// Says something to the character in the running development build and prints the reply
// with the operations it ran. For live checks of conversation behaviour.
//
//   node scripts/say.mjs "<text>" [--thread <id>] [--mode normal|private] [--memory on|off]
//
// Without --thread a new chat is created (in the given mode, with the memory switch set).
// Needs the app started with remote debugging, as scripts/devtools.mjs does.
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const devtools = fileURLToPath(new URL("./devtools.mjs", import.meta.url));
const args = process.argv.slice(2);
const flag = (name) => {
  const at = args.indexOf(`--${name}`);
  return at >= 0 ? args.splice(at, 2)[1] : undefined;
};
const thread = flag("thread");
const mode = flag("mode") ?? "normal";
const memory = flag("memory");
const text = args[0];
if (!text) {
  console.error('usage: node scripts/say.mjs "<text>" [--thread <id>] [--mode normal|private] [--memory on|off]');
  process.exit(2);
}

const script = `(async () => {
  const op = (name, input) => window.__TAURI_INTERNALS__.invoke("op", { name, input: input ?? null });
  let id = ${JSON.stringify(thread ?? null)};
  if (!id) id = (await op("thread.create", { mode: ${JSON.stringify(mode)} })).id;
  const memory = ${JSON.stringify(memory ?? null)};
  if (memory) await op("thread.set_memory", { id, on: memory === "on" });
  await op("conversation.send", { thread_id: id, text: ${JSON.stringify(text)} });
  for (let i = 0; i < 240; i++) {
    await new Promise((r) => setTimeout(r, 500));
    const active = await op("agent.status");
    if (!active.some((t) => t.thread_id === id)) break;
  }
  const t = await op("thread.get", { id });
  const tail = [];
  for (const m of t.messages.slice().reverse()) {
    if (m.role === "user") break;
    tail.unshift(m.role === "tool"
      ? "[" + (m.meta?.op ?? m.meta?.tool) + " " + (m.meta?.ok ? "ok" : "not done") + "] " + JSON.stringify(m.meta?.input)
      : m.content + (m.status === "complete" ? "" : " (" + m.status + ")"));
  }
  return JSON.stringify({ thread: id, mode: t.mode, memory_writes: t.memory_writes, use_memory: t.use_memory, reply: tail });
})()`;

const out = execFileSync(process.execPath, [devtools, "eval", "main", script], { encoding: "utf8" });
console.log(JSON.stringify(JSON.parse(JSON.parse(out)), null, 2));
