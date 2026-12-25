// The scripted stand-in for a model: a small local server that speaks Ollama's protocol and
// answers the few sentences the demos say. Everything it asks for (tools, approvals, records) is
// then really done by the application.
import { createServer } from "node:http";
import { day } from "./data.mjs";

export const MODEL = "sample-data";
const call = (name, args = {}) => ({ name, args });

/** What is said to her, and her turns: tools first, then words. `[mood:x]` sets her face. */
const SCRIPT = [
  [/hello/i, ["[mood:happy] Hello! Good to see you. I am right here if you need me."]],
  [
    /what should i do next/i,
    [
      [call("plan_next")],
      "[mood:happy] Start with **Write the project outline**. It is your most important task today and needs about 50 minutes.\n\nAfter that, the answer to the printer is a quick one.",
    ],
  ],
  [
    /frame/i,
    [
      [call("task_create", { title: "Pick up the frame", planned_date: day(1), estimate_minutes: 20 })],
      "[mood:happy] Done. **Pick up the frame** is planned for tomorrow.",
    ],
  ],
  [
    /remind me/i,
    [
      [call("reminder_create", { text: "Take a break", in_minutes: 20 })],
      "[mood:relaxed] I will remind you in 20 minutes.",
    ],
  ],
  [
    /slept badly/i,
    [
      [call("plan_day")],
      [call("plan_propose", { changes: [{ task_id: "photos", planned_date: day(1) }] })],
      "[mood:relaxed] Your day is lighter now. The outline and the printer stay, the photos wait until tomorrow. A short walk first helped you last time.",
    ],
  ],
  [
    /into steps/i,
    [
      [
        call("task_create_many", {
          tasks: [
            { title: "Buy the web address", project: "Portfolio", estimate_minutes: 15 },
            { title: "Upload the photos", project: "Portfolio", estimate_minutes: 40 },
            { title: "Test the contact form", project: "Portfolio", estimate_minutes: 20 },
          ],
        }),
      ],
      "[mood:happy] Saved. The three steps are in your tasks, under Portfolio.",
    ],
  ],
];
const STYLE = {
  playful: "Evening plan, very serious: blanket, tea, one silly film. The rest of the world can wait until tomorrow!",
  other: "That sounds tiring. You do not have to use the evening well. Would something quiet be good, or do you want to talk about the day?",
};

function reply({ messages, format }) {
  const text = messages.map((m) => m.content).join("\n");
  if (format) {
    // Background learning after a journal entry: one item, quoted from what was written.
    const said = "The exhibition opens on Saturday";
    const items = text.includes(said)
      ? [{ action: "add", kind: "circumstance", content: "Has an exhibition opening on Saturday", source_excerpt: said }]
      : [];
    return JSON.stringify({ items });
  }
  const last = messages.findLastIndex((m) => m.role === "user");
  const words = messages[last].content;
  if (/rough day/i.test(words)) return /playful/i.test(messages[0].content) ? STYLE.playful : STYLE.other;
  const turns = SCRIPT.find(([said]) => said.test(words))?.[1] ?? ["I am a scripted stand-in and have no answer to that."];
  const done = messages.slice(last).filter((m) => m.role === "assistant").length;
  return turns[Math.min(done, turns.length - 1)];
}

/** Starts it on a free port. `log` keeps the last requests, for checking a scene. */
export async function startModel() {
  const log = [];
  const server = createServer(async (request, response) => {
    let body = "";
    for await (const part of request) body += part;
    const json = (value) => response.end(JSON.stringify(value));
    if (request.url === "/api/tags") return json({ models: [{ name: MODEL }] });
    if (request.url === "/api/show") return json({ capabilities: ["completion", "tools"] });
    if (request.url !== "/api/chat") return json({});
    const asked = JSON.parse(body);
    log.push(asked);
    const answer = reply(asked);
    const send = (message, done = false) => response.write(`${JSON.stringify({ message: { role: "assistant", ...message }, done })}\n`);
    await new Promise((r) => setTimeout(r, asked.format ? 100 : 1100));
    if (typeof answer === "string") {
      for (const word of answer.split(/(?<= )/)) {
        send({ content: word });
        if (!asked.format) await new Promise((r) => setTimeout(r, 75));
      }
    } else send({ content: "", tool_calls: answer.map((c) => ({ function: { name: c.name, arguments: c.args } })) });
    send({ content: "" }, true);
    response.end();
  });
  await new Promise((done) => server.listen(0, "127.0.0.1", done));
  return { url: `http://127.0.0.1:${server.address().port}`, log, stop: () => server.close() };
}
