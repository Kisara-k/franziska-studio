// Inspect and drive the running development build through WebView2's DevTools protocol.
//
// Start the app with remote debugging enabled:
//   $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=9223"; pnpm app:dev
//
// Then:
//   node scripts/devtools.mjs list
//   node scripts/devtools.mjs shot <window> <file.png>
//   node scripts/devtools.mjs eval <window> "<javascript expression, may await>"
//   node scripts/devtools.mjs op <window> <operation> '<json input>'
//
// <window> is matched against the window label (main, character, ...), read from the page.
const PORT = process.env.DEVTOOLS_PORT ?? "9223";
const base = `http://127.0.0.1:${PORT}`;

async function targets() {
  const res = await fetch(`${base}/json`);
  return (await res.json()).filter((t) => t.type === "page");
}

function connect(target) {
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  let id = 0;
  const pending = new Map();
  ws.addEventListener("message", (event) => {
    const msg = JSON.parse(event.data);
    if (msg.id && pending.has(msg.id)) {
      const { resolve, reject } = pending.get(msg.id);
      pending.delete(msg.id);
      if (msg.error) reject(new Error(msg.error.message));
      else resolve(msg.result);
    }
  });
  const ready = new Promise((resolve, reject) => {
    ws.addEventListener("open", resolve);
    ws.addEventListener("error", () => reject(new Error("cannot connect to the window")));
  });
  return {
    async send(method, params = {}) {
      await ready;
      return new Promise((resolve, reject) => {
        pending.set(++id, { resolve, reject });
        ws.send(JSON.stringify({ id, method, params }));
      });
    },
    close: () => ws.close(),
  };
}

async function evaluate(client, expression) {
  const result = await client.send("Runtime.evaluate", {
    expression: `(async () => (${expression}))()`,
    awaitPromise: true,
    returnByValue: true,
  });
  if (result.exceptionDetails) {
    throw new Error(result.exceptionDetails.exception?.description ?? result.exceptionDetails.text);
  }
  return result.result.value;
}

async function find(label) {
  for (const target of await targets()) {
    const client = connect(target);
    try {
      const found = await evaluate(client, "window.__TAURI_INTERNALS__?.metadata?.currentWindow?.label");
      if (found === label) return client;
    } catch {
      // not a Tauri page
    }
    client.close();
  }
  throw new Error(`no window with label "${label}"`);
}

const [command, ...args] = process.argv.slice(2);
try {
  if (command === "list") {
    for (const target of await targets()) {
      const client = connect(target);
      const label = await evaluate(client, "window.__TAURI_INTERNALS__?.metadata?.currentWindow?.label").catch(() => "?");
      console.log(`${label}\t${target.url}`);
      client.close();
    }
  } else if (command === "shot") {
    const client = await find(args[0]);
    const { data } = await client.send("Page.captureScreenshot", { format: "png" });
    const { writeFileSync } = await import("node:fs");
    writeFileSync(args[1], Buffer.from(data, "base64"));
    console.log(args[1]);
    client.close();
  } else if (command === "eval") {
    const client = await find(args[0]);
    console.log(JSON.stringify(await evaluate(client, args[1]), null, 2));
    client.close();
  } else if (command === "op") {
    const client = await find(args[0]);
    const input = args[2] ?? "null";
    const expression = `window.__TAURI_INTERNALS__.invoke("op", { name: ${JSON.stringify(args[1])}, input: ${input} })`;
    console.log(JSON.stringify(await evaluate(client, expression), null, 2));
    client.close();
  } else {
    console.error("usage: devtools.mjs list | shot <window> <file> | eval <window> <js> | op <window> <name> [json]");
    process.exit(2);
  }
} catch (e) {
  console.error(String(e.message ?? e));
  process.exit(1);
}
