// The made-up person, plans and records shown in the demos. Written straight into the demo
// profile's own database, because a few weeks of history cannot be made through the interface.
import { readFileSync, readdirSync } from "node:fs";
import path from "node:path";

const pad = (n) => String(n).padStart(2, "0");
/** The local calendar day `offset` days from today, as YYYY-MM-DD. */
export const day = (offset = 0) => {
  const d = new Date();
  d.setDate(d.getDate() + offset);
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
};
const at = (offset, time) => new Date(`${day(offset)}T${time}:00`).toISOString();

export const SETTINGS = {
  // The start-up window stays closed: the scenes use the character's own window.
  general: { show_window_on_start: false },
  // The place is on the second monitor (it lies left of and above the first one here).
  character: { x: -1500, y: -1000, orb: "with" },
  // Nothing outside the demo: no system notifications, no global keys, no sound.
  notifications: { enabled: false },
  shortcuts: { wheel_hotkey: "", quick_hotkey: "" },
  voice: { input_enabled: false, output_enabled: false },
};

/** Creates the database as the application's own store would (src-tauri/src/store.rs). */
export function migrate(db, root) {
  const folder = path.join(root, "src-tauri/migrations");
  readdirSync(folder)
    .sort()
    .forEach((file, i) =>
      db.exec(`BEGIN;\n${readFileSync(path.join(folder, file), "utf8")}\nPRAGMA user_version = ${i + 1};\nCOMMIT;`),
    );
}

const TABLES =
  "op_log rule_runs rules embeddings memory_watermarks memory_profile memory_profile_due memory_fts message_fts memories exclusions topics messages threads focus_sessions reminders notifications tasks events shortcuts habit_logs habits journal goals outcomes activity settings history";

/** Puts the profile back to the same starting point. */
export function seed(db) {
  db.exec("PRAGMA foreign_keys=OFF; PRAGMA busy_timeout=5000; BEGIN IMMEDIATE");
  for (const table of TABLES.split(" ")) db.exec(`DELETE FROM ${table}`);
  const add = (table, row) => {
    const keys = Object.keys(row);
    db.prepare(`INSERT INTO ${table}(${keys.join()}) VALUES (${keys.map(() => "?").join()})`).run(...Object.values(row));
  };
  const stamps = (offset, time) => ({ created_at: at(offset, time), updated_at: at(offset, time) });

  for (const [key, value] of Object.entries(SETTINGS))
    add("settings", { key, value: JSON.stringify(value), updated_at: at(0, "00:00") });

  const task = (id, title, more = {}) => add("tasks", { id, title, ...stamps(-6, "09:00"), ...more });
  const portfolio = { project: "Portfolio" };
  task("outline", "Write the project outline", { ...portfolio, priority: 3, planned_date: day(), estimate_minutes: 50 });
  task("photos", "Choose twelve photos", { ...portfolio, priority: 2, planned_date: day(), estimate_minutes: 90 });
  task("printer", "Answer the printer about paper", { planned_date: day(), estimate_minutes: 15 });
  task("train", "Book the train to Bremen", { due_date: day(1), priority: 2, estimate_minutes: 15 });
  task("about", "Draft the About page", { ...portfolio, planned_date: day(1), estimate_minutes: 60 });
  task("italian", "Italian course, chapter 4", { project: "Italian", planned_date: day(2), estimate_minutes: 45 });
  task("frame", "Order a frame for the print", { estimate_minutes: 10 });
  const done = (id, title, offset, more) =>
    task(id, title, { ...more, status: "done", planned_date: day(offset), completed_at: at(offset, "16:10") });
  done("refs", "Collect references", -4, portfolio);
  done("sketch", "Sketch the home page", -3, portfolio);
  done("invoice", "Send the invoice to Mira", -2, {});
  done("chapter3", "Italian course, chapter 3", -1, { project: "Italian" });

  const event = (title, offset, start_time, end_time) =>
    add("events", { id: `${title}${offset}`, title, date: day(offset), start_time, end_time, ...stamps(-6, "09:00") });
  event("Video call with Mira", 0, "11:00", "12:00");
  event("Lunch with Jonas", 1, "12:30", "13:30");
  event("Dentist", 3, "09:30", "10:15");
  event("Print shop visit", 4, "15:00", "16:30");

  const session = (offset, time, minutes, task_id) =>
    add("focus_sessions", {
      id: `s${offset}${time}`, task_id, planned_ms: minutes * 60000, status: "completed",
      started_at: at(offset, time), focused_ms: minutes * 60000,
      finished_at: new Date(Date.parse(at(offset, time)) + minutes * 60000).toISOString(),
    });
  session(-1, "09:30", 50, "chapter3");
  session(-1, "14:00", 25, "outline");
  session(-2, "10:00", 25, "invoice");
  session(-3, "09:15", 50, "sketch");
  session(-3, "13:30", 50, "sketch");
  session(-4, "10:20", 25, "refs");

  add("reminders", { id: "r1", text: "Water the plants", due_at: new Date(Date.now() + 5 * 3600e3).toISOString(), ...stamps(-1, "18:00") });

  const habit = (id, name, days, dates) => {
    add("habits", { id, name, days: JSON.stringify(days), ...stamps(-20, "08:00") });
    for (const d of dates) add("habit_logs", { id: `${id}${d}`, habit_id: id, date: day(-d), created_at: at(-d, "19:00") });
  };
  habit("walk", "Walk outside", [0, 1, 2, 3, 4, 5, 6], [1, 2, 3, 5, 6, 8, 9, 10, 12]);
  habit("learn", "Italian, 15 minutes", [0, 1, 2, 3, 4, 5, 6], [1, 2, 4, 5, 7, 8, 11, 12, 13]);

  add("goals", { id: "g1", title: "Portfolio site online", notes: "Twelve photos, one About page, a contact form.", target_date: day(35), progress: 40, ...stamps(-15, "10:00") });
  add("goals", { id: "g2", title: "Order dinner in Italian on the next holiday", kind: "aspiration", ...stamps(-15, "10:05") });

  const entry = (id, offset, title, body) =>
    add("journal", { id, date: day(offset), title, body, learned_body: body, ...stamps(offset, "20:30") });
  entry("j1", -1, "A slow start that turned out well", "Did not feel like working at first. A short walk helped, then the Italian chapter went quickly.");
  entry("j2", -3, "The home page has a shape", "Two long sessions on the sketch. The version with one large photo is the right one.");

  add("outcomes", { id: "o1", date: day(-1), activity: "A ten minute walk before starting", situation: "No energy in the morning", result: "Could concentrate afterwards", helped: 1, created_at: at(-1, "20:40") });
  add("outcomes", { id: "o2", date: day(-5), activity: "Working from the café", situation: "Too quiet at home", result: "Too loud to write", helped: 0, created_at: at(-5, "17:00") });

  const chat = (id, title, offset, time, lines) => {
    add("threads", { id, title, ...stamps(offset, time) });
    lines.forEach(([role, content], seq) => {
      add("messages", { id: `${id}${seq}`, thread_id: id, role, content, created_at: at(offset, time), seq: seq + 1 });
      add("message_fts", { content, message_id: `${id}${seq}`, thread_id: id });
    });
    add("memory_watermarks", { thread_id: id, seq: lines.length, updated_at: at(offset, time) });
  };
  chat("c2", "Which photo should be first", -3, "17:20", [
    ["user", "I cannot decide between the harbour and the market for the first photo."],
    ["assistant", "The harbour is calm and reads at a glance. The market needs a second look, so it works better further down."],
  ]);
  chat("c1", "No energy this morning", -1, "09:05", [
    ["user", "I have no energy this morning, and I work best in the evening anyway."],
    ["assistant", "Then let us keep the start small. A ten minute walk helped you last week. Do you want to try that first?"],
    ["user", "Good idea. Doing that now."],
    ["assistant", "Enjoy it. I will be here when you are back."],
  ]);

  const memory = (id, kind, content, more) => {
    add("memories", { id, kind, content, origin: "conversation", ...stamps(-3, "17:30"), ...more });
    add("memory_fts", { content, memory_id: id });
  };
  memory("m1", "interpretation", "Works best in the evening", { certainty: "tentative", origin: "background", source_thread: "c1", source_excerpt: "I work best in the evening anyway", ...stamps(-1, "09:30") });
  memory("m2", "experience", "A short walk helps on days with little energy", { origin: "background", source_journal: "j1", source_excerpt: "A short walk helped", ...stamps(-1, "20:50") });
  memory("m3", "fact", "Is building a portfolio site with twelve photos", { source_thread: "c2", source_excerpt: "for the first photo" });
  memory("m4", "preference", "Prefers short answers with one clear suggestion", { origin: "user" });
  add("memory_profile", { id: 1, content: "Sam is a photographer who is building a portfolio site and learning Italian. Likes short, concrete suggestions.", updated_at: at(-1, "20:50") });
  add("topics", { id: "p1", title: "The portfolio site", summary: "The home page is sketched. Next: the outline and the twelve photos.", thread_id: "c2", ...stamps(-3, "17:30") });

  const rule = { conditions: "[]", cursor: new Date().toISOString(), ...stamps(-10, "09:00") };
  add("rules", { ...rule, id: "a1", name: "Daily review", enabled: 1, trigger: '{"kind":"time","at":"18:00","days":[0,1,2,3,4]}', action: '{"kind":"review"}' });

  [["Focus 25 min", "focus.start25"], ["Pause or resume", "focus.toggle"], ["Today", "window.today"], ["Talk", "window.talk"], ["Quick question", "quick.open"], ["Quiet mode", "quiet.toggle"]].forEach(
    ([name, action], position) =>
      add("shortcuts", { id: action, name, kind: "internal", payload: JSON.stringify({ action }), position, ...stamps(-10, "09:00") }),
  );
  db.exec("COMMIT");
}
