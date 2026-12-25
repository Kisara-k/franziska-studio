// The demo pictures and videos of Franziska and Franziska Studio, in demo/ (not in Git).
// `pnpm demo` makes all, `pnpm demo journal` those with "journal" in their name.
// How it is made: scripts/demo/ (the running application, the made-up person, the stage).
// Rules for the content: Tooling/demo-media/README.md in the workspace.
import { demo } from "../../../Tooling/demo-media/demo.mjs";
import { CDP_PORT, startApp } from "./demo/app.mjs";
import { PARTS, openStage, part } from "./demo/stage.mjs";

const app = await startApp();
let stage;
/** The character's window: the one page the scenes use. The hidden main window stays as it is. */
const isStage = async (page) => {
  if (stage) return page === stage.page;
  if (!(await page.evaluate(() => window.__TAURI_INTERNALS__?.metadata.currentWindow.label !== "main").catch(() => false))) return false;
  stage = await openStage(page);
  return true;
};

/** An item that starts from the same records, in the window `what`. */
const on = (what, info, forVideo = false) => ({
  ...info,
  async before(page) {
    app.reset();
    // The pointer drawn for a video would otherwise stay in the pictures after it.
    if (!forVideo) await page.screencast.hideActions();
    await stage.show(what, forVideo);
    await info.before?.(page);
  },
});
const film = (what, info) => on(what, info, true);

const button = (name) => (page) => page.getByRole("button", { name, exact: true }).last();
const place = (name) => (page) => page.locator(".sidenav").getByRole("button", { name, exact: true });
const go = (name) => async (page) => {
  await place(name)(page).click();
  await page.waitForTimeout(400);
};
const record = (text) => (page) => page.locator(".record:visible", { hasText: text }).first();
const section = (title) => (page) => page.locator(".section:visible", { has: page.getByRole("heading", { name: title, exact: true }) }).first();
const setting = (title) => (page) => page.locator(".setting:visible", { hasText: title }).first();
const field = (name) => (page) => page.locator(".page:visible, [role=dialog]").getByLabel(name, { exact: true }).last();
const inPart = (one, selector) => (page) => part(page, one).locator(selector).first();
const scroll = (at) => async (page) => {
  await at(page).evaluate((el) => el.scrollIntoView({ block: "center", behavior: "smooth" }));
  await page.waitForTimeout(700);
};
/** In a video: the caption, then what it announces, then time to look at the result. */
const tell = async (v, caption, act) => {
  await v.say(caption, 1300);
  await act();
  await v.wait(Math.max(1500, caption.length * 48 - 600));
};
const said = "Her words are sample data.";
const message = (page) => page.getByLabel("Message to the character");
const say = async (page, text) => {
  await message(page).fill(text);
  await page.keyboard.press("Enter");
};
const replied = (page, text) => page.getByText(text).last().waitFor();

const scenes = async (d) => {
  // First, because the list of replies there goes back to the start of the application.
  await d.picture(
    "74-workings",
    on("config", {
      title: "Franziska Studio: why did she do that?",
      text: `Workings shows what was behind each reply. She cannot see this page. ${said}`,
      before: async (page) => {
        await stage.op("memory.update", { id: "m1", content: "Works best in the morning, after a walk" });
        await stage.op("conversation.send", { text: "What should I do next?" });
        await page.waitForTimeout(6000);
        await go("Workings")(page);
        await page.locator(".workings-toggle").first().click();
        await page.locator(".workings-detail summary").first().waitFor();
      },
      notes: [
        { at: section("Memory history"), side: "left", text: "What she remembered before, and what replaced it. Only you see the old wording." },
        { at: (page) => page.locator(".workings-toggle").first(), side: "right", text: "Each recent reply opens to what led to it. This is kept only until the application closes." },
        { at: (page) => page.locator(".workings-detail"), side: "right", text: "What she did, with a way to the place it belongs to, and everything she was given to answer from." },
      ],
    }),
  );

  // ---- the whole thing -----------------------------------------------------------------
  await d.video(
    "10-overview",
    film([PARTS.character], {
      title: "Meet Franziska",
      text: `A character on your desktop who helps you plan, focus and remember. ${said}`,
    }),
    async (v) => {
      await v.say("This is Franziska. She stands on your desktop while you work.");
      await tell(v, "Her window opens with Today: your plan, tasks, timer and habits.", () => stage.show("franziska", true));
      await tell(v, "Planner spreads tasks and appointments over the day or week.", async () => {
        await v.click(place("Planner"));
        await v.click((page) => page.getByRole("button", { name: "Week", exact: true }));
      });
      await tell(v, "You can simply talk to her about all of it.", () => v.click(place("Conversations")));
      await v.fill(message, "What should I do next?");
      await v.press("Enter");
      await replied(v.page, "a quick one");
      await v.say("She looked at your real plan before she answered.");
      await tell(v, "What she remembers about you is listed, and you can correct it.", () => v.click(place("Personal Memory")));
      await tell(v, "Reviews adds up what you did, without judging it.", () => v.click(place("Reviews")));
      await tell(v, "Franziska Studio, the second window, holds every setting.", async () => {
        await stage.show("config", true);
        await v.click(place("Character Setup"));
      });
    },
  );

  // ---- on the desktop ------------------------------------------------------------------
  await d.video(
    "20-ask-from-anywhere",
    film([PARTS.character], {
      title: "Ask her without leaving your work",
      text: `The quick window takes a question or a task from any program. ${said}`,
    }),
    async (v) => {
      const input = inPart(PARTS.quick, "input");
      await v.say("You are writing, and something comes to mind.");
      await v.say("Ctrl+Shift+Space opens the quick window over any program.", 1200);
      await stage.add(PARTS.quick);
      await v.wait(1200);
      await v.say("Tell her what to do, in your own words.", 900);
      await v.fill(input, "I have to pick up the frame tomorrow");
      await v.press("Enter");
      await part(v.page, PARTS.quick).getByText("is planned for tomorrow").waitFor();
      await v.say("The task is saved and planned. She says so on the desktop too.", 3800);
      await v.fill(input, "What should I do next?");
      await v.press("Enter");
      await part(v.page, PARTS.quick).getByText("a quick one").waitFor();
      await v.say("A question is answered from your own plan.", 3600);
      await v.say("Escape closes the quick window, and you go on writing.", 900);
      await input(v.page).press("Escape");
      await v.page.evaluate(() => document.querySelector('iframe[name="quick"]').remove());
      await v.wait(1800);
    },
  );
  const hands = (page) => part(page, PARTS.character);
  await d.picture(
    "21-character",
    on([PARTS.character], {
      title: "The character on your desktop",
      text: "She stands above your other windows. Clicks beside her go through to what is behind.",
      crop: { x: 400, y: 60, width: 560, height: 540 },
      before: async (page) => {
        await page.waitForTimeout(2500);
        // Between two of her controls, where no tooltip opens.
        await hands(page).locator(".character-controls").hover({ position: { x: 14, y: 30 } });
      },
      notes: [
        { at: (page) => hands(page).locator(".avatar-stack-orb"), side: "left", text: "The orb shows what she is doing: resting, listening, thinking or speaking." },
        { at: (page) => hands(page).locator(".avatar-stack-figure"), side: "left", text: "Drag her to another place, scroll to change her size, double-click to talk." },
        { at: (page) => hands(page).getByRole("button", { name: /Speak|Voice input/ }), side: "right", text: "Speak to her, once the speech models are downloaded in Studio, Voice." },
        { at: (page) => hands(page).getByRole("button", { name: "Talk", exact: true }), side: "right", text: "Opens the conversation in her window." },
        { at: (page) => hands(page).getByRole("button", { name: "Hide the character" }), side: "right", text: "Hides her. The tray icon brings her back; timers and reminders go on." },
      ],
    }),
  );
  await d.picture(
    "22-widgets-and-wheel",
    on([PARTS.timer, PARTS.next, PARTS.wheel, PARTS.character], {
      title: "Small helpers on the desktop",
      text: "For things you do often, without opening a window. Each is chosen and arranged in Studio.",
      notes: [
        { at: inPart(PARTS.timer, ".surface-frame"), side: "right", text: "Focus widget: start a session with one click, then pause or stop it here." },
        { at: inPart(PARTS.next, ".surface-frame"), side: "right", text: "Next widget: the task your plan suggests. Tick it off or start a session on it." },
        { at: inPart(PARTS.wheel, ".wheel-item"), side: "left", text: "The shortcut wheel opens around the pointer with Ctrl+Alt+Space. One click runs an action, without a model." },
        { at: inPart(PARTS.wheel, ".wheel-center"), side: "left", text: "Leads to Shortcuts in Studio, where you choose what is on the wheel." },
      ],
    }),
  );

  // ---- the day -------------------------------------------------------------------------
  await d.picture(
    "30-today",
    on("franziska", {
      title: "See what today holds",
      text: "Today collects what the other places know about this day. Changes here are changes there.",
      notes: [
        { at: section("Next"), text: "One suggestion for what to do next, with the reason, and a button to start." },
        { at: (page) => page.locator(".section:visible", { has: page.locator(".focus-start") }).first(), text: "Start a focus session. Below it: how much of the working day is still free." },
        { at: record("Write the project outline"), side: "left", text: "Tick a task when it is done, or press play to focus on it." },
        { at: field("New task for today"), side: "right", text: "A task typed here is planned for today." },
        { at: section("Reminders"), text: "Reminders for the coming day. Due ones can be snoozed." },
        { at: place("Franziska Studio"), text: "Opens Franziska Studio, the window with all settings." },
      ],
    }),
  );
  await d.video(
    "31-plan-the-day",
    film("franziska", {
      title: "Plan your day",
      text: "Put tasks on the day, give them a time, and see at once whether they fit.",
      before: go("Planner"),
    }),
    async (v) => {
      await v.say("Planner shows appointments, planned tasks and the time left.");
      await v.say("First, a fixed appointment.", 1100);
      await v.click((page) => section("Commitments")(page).getByRole("button", { name: "Add" }));
      await v.fill(field("Title"), "Pick up Lena");
      await v.fill(field("From"), "");
      await v.page.keyboard.press("Control+A");
      await v.page.keyboard.type("16:00", { delay: 60 });
      await v.page.keyboard.press("Tab");
      await field("Until")(v.page).click();
      await v.page.keyboard.press("Control+A");
      await v.page.keyboard.type("17:00", { delay: 60 });
      await v.page.keyboard.press("Tab");
      await v.click(button("Save"));
      await v.say("The free time above shrinks by that hour.");
      await tell(v, "Tasks without a day wait at the bottom. This one fits today.", () => scroll(record("Book the train"))(v.page));
      await v.click((page) => record("Book the train")(page).getByRole("button", { name: /Plan for today/ }));
      await tell(v, "A planned task can get a time, or move to the next day.", () => scroll(field("Time for Choose twelve photos"))(v.page));
      await v.click(field("Time for Choose twelve photos"));
      await v.page.keyboard.type("13:30", { delay: 60 });
      await v.press("Enter");
      await v.click((page) => page.getByRole("button", { name: "Next day" }).last());
      await tell(v, "Week shows the same plan for seven days. A click opens a day.", async () => {
        await v.page.locator(".page:visible").evaluate((el) => el.scrollTo({ top: 0, behavior: "smooth" }));
        await v.click((page) => page.getByRole("button", { name: "Week", exact: true }));
      });
    },
  );
  await d.picture(
    "32-week",
    on("franziska", {
      title: "Look at the week",
      text: "Seven days side by side, so that a full day is seen before it starts.",
      before: async (page) => {
        await go("Planner")(page);
        await page.getByRole("button", { name: "Week", exact: true }).click();
      },
      notes: [
        { at: (page) => page.locator(".week-day").first(), side: "left", text: "Each day lists its appointments first, then its tasks. Click a day to plan it." },
        { at: (page) => page.locator(".week-day .badge").nth(1), side: "right", text: "Free time of that day. It turns red when more is planned than fits." },
        { at: (page) => page.locator(".toolbar:visible").first(), side: "right", text: "Go a week back or forward, or straight to a date." },
        { at: (page) => page.locator(".week-item.event").last(), side: "right", text: "An appointment, with its time." },
      ],
    }),
  );
  await d.video(
    "33-a-lighter-day",
    film("franziska", {
      title: "Ask for a lighter day",
      text: `She may suggest a new plan. You decide. ${said}`,
      before: go("Conversations"),
    }),
    async (v) => {
      await v.say("Some days start badly. Tell her.", 1100);
      await v.fill(message, "I slept badly. Can you make today lighter?");
      await v.press("Enter");
      const approve = button("Approve");
      await approve(v.page).waitFor();
      await v.say("She looks at the day, then proposes one change and waits.");
      await v.hover((page) => page.locator(".toolrow.pending"));
      await v.say("Nothing is changed yet. You see exactly what would move.");
      await tell(v, "Approved. She also remembers what helped you before.", async () => {
        await v.click(approve);
        await replied(v.page, "helped you last time");
      });
      await tell(v, "The photos have left today's list.", () => v.click(place("Today")));
      await tell(v, "They are planned for tomorrow instead.", async () => {
        await v.click(place("Planner"));
        await v.click(button("Later"));
      });
    },
  );

  // ---- doing ---------------------------------------------------------------------------
  await d.video(
    "40-focus-session",
    film("franziska", {
      title: "Work on one thing",
      text: "A focus session is a timer tied to a task. The time you spend is recorded for you.",
    }),
    async (v) => {
      await tell(v, "Press play beside the task you want to work on.", () => v.click((page) => page.getByRole("button", { name: "Start a focus session on Write the project outline" })));
      await v.say("The timer runs for the 50 minutes the task was estimated at.");
      await v.hover((page) => page.locator(".activity-item.live").first());
      await v.say("It stays in the title bar, wherever you go in the window.");
      const timer = (name) => v.click((page) => part(page, PARTS.timer).getByRole("button", { name }));
      await tell(v, "On the desktop, the focus widget shows the same timer.", () => stage.show([PARTS.character, PARTS.timer], true));
      await tell(v, "Interrupted? Pause it. The clock waits.", () => timer("Pause the focus session"));
      await tell(v, "Go on when you are ready.", () => timer("Resume the focus session"));
      await tell(v, "Stop when you are done, even if it is early.", () => timer("Stop the focus session"));
      await tell(v, "Reviews adds your sessions up, task by task.", async () => {
        await stage.show("franziska", true);
        await v.click(place("Reviews"));
      });
    },
  );
  await d.steps(
    "41-tasks",
    on("franziska", {
      title: "Add a task and finish it",
      text: "The task list is the same one Today, Planner and Franziska use.",
      before: go("Tasks"),
    }),
    async (page, step) => {
      const quick = field("New task");
      await quick(page).fill("Print a test page");
      await step("Type a task and press Enter. That is enough for most.", { at: quick });
      await page.keyboard.press("Enter");
      await record("Print a test page")(page).waitFor();
      await button("Edit Print a test page")(page).click();
      const dialog = page.getByRole("dialog");
      await dialog.getByLabel("Notes").fill("Matte paper, A4");
      await dialog.getByLabel("Estimate (optional)").fill("20");
      await dialog.getByLabel("Project").fill("Portfolio");
      await step("The pencil adds what helps: notes, a day, an estimate, a project.", { at: () => dialog.locator(":scope").first() });
      await button("Save")(page).click();
      await dialog.waitFor({ state: "hidden" });
      await page.getByRole("checkbox", { name: "Complete Print a test page" }).scrollIntoViewIfNeeded();
      await step("Tick the box when it is done.", { at: (p) => p.getByRole("checkbox", { name: "Complete Print a test page" }) });
      await page.getByRole("checkbox", { name: "Complete Print a test page" }).click();
      await page.getByRole("button", { name: "Done", exact: true }).click();
      await step("Finished tasks are kept under Done. Untick one to reopen it.", { at: record("Print a test page") });
    },
  );
  await d.video(
    "42-approve-steps",
    film("franziska", {
      title: "Break a big task into steps",
      text: `She writes the steps, you decide whether they are saved. ${said}`,
      before: go("Conversations"),
    }),
    async (v) => {
      await v.say("A big task is easier to start in small steps. Ask for them.", 1500);
      await v.fill(message, "Break putting the site online into steps");
      await v.press("Enter");
      const approve = button("Approve");
      await approve(v.page).waitFor();
      await v.say("Saving several tasks at once needs your approval.");
      await v.hover((page) => page.locator(".toolrow.pending .detail"));
      await v.say("The request names each task. Decline, and nothing is saved.");
      await tell(v, "Approve, and they are saved.", async () => {
        await v.click(approve);
        await replied(v.page, "under Portfolio");
      });
      await tell(v, "The three steps are ordinary tasks now, with estimates.", async () => {
        await v.click(place("Tasks"));
        await scroll(record("Test the contact form"))(v.page);
      });
      await tell(v, "In Studio, Permissions, you set how often she has to ask.", async () => {
        await stage.show("config", true);
        await v.click(place("Permissions"));
      });
    },
  );

  // ---- looking back --------------------------------------------------------------------
  await d.steps(
    "50-journal",
    on("franziska", {
      title: "Write in your journal",
      text: "Entries are yours to read again. She learns from them what may matter later. What she learned here is sample data.",
      before: go("Reflection"),
    }),
    async (page, step) => {
      await step("Open Reflection and press New entry.", { at: button("New entry") });
      await button("New entry")(page).click();
      const dialog = page.getByRole("dialog");
      await dialog.getByLabel("Title (optional)").fill("Three prints are hanging");
      await dialog.getByLabel("Entry").fill("The exhibition opens on Saturday. I am nervous, but the prints look good.");
      await step("Write as much or as little as you like. The day can be changed.", { at: () => dialog.getByLabel("Entry") });
      await button("Save")(page).click();
      await dialog.waitFor({ state: "hidden" });
      await go("Personal Memory")(page);
      await button("Learn now")(page).click();
      await record("Has an exhibition")(page).waitFor();
      await go("Reflection")(page);
      await step("The entry is in the journal. You can edit or delete it at any time.", { at: record("Three prints are hanging") });
      await go("Personal Memory")(page);
      await step("After a while she reads it once and keeps what matters, with the sentence it came from.", { at: record("Has an exhibition") });
    },
  );
  await d.picture(
    "51-reviews",
    on("franziska", {
      title: "Look back on a week",
      text: "Reviews counts what was recorded: tasks, focus time, habits and entries.",
      before: go("Reviews"),
      notes: [
        { at: (page) => page.locator(".page-head:visible .seg").first(), text: "Choose the last 7, 30 or 90 days." },
        { at: (page) => page.locator(".section:visible", { hasText: "Work and records" }).first(), side: "left", text: "Finished tasks, and where your focus time went." },
        { at: (page) => page.locator(".section:visible", { hasText: "Walk outside" }).last(), side: "right", text: "Habits count the days you did them. A missed day breaks nothing." },
        { at: (page) => page.locator(".section:visible", { hasText: "What these numbers cannot tell" }).first(), side: "right", text: "Says plainly what the numbers do not show." },
        { at: button("Reflect with the character"), side: "left", text: "Talk the week over with her, using these records." },
      ],
    }),
  );
  await d.picture(
    "52-habits",
    on("franziska", {
      title: "Keep a habit without pressure",
      text: "Habits show how often something happened. There is no streak to lose.",
      before: go("Habits"),
      crop: { x: 0, y: 0, width: 1180, height: 420 },
      notes: [
        { at: (page) => record("Walk outside")(page).locator("input"), side: "left", text: "Tick it here or on Today." },
        { at: (page) => page.locator(".dots:visible").first(), side: "left", text: "The last 14 days. Click a day to add or remove it later." },
        { at: (page) => record("Walk outside")(page).getByRole("button", { name: "Pause" }), side: "right", text: "Pause it for a holiday or an illness. The history is kept." },
        { at: button("New habit"), side: "right", text: "Choose the days, and a reminder if you want one." },
      ],
    }),
  );

  // ---- what she knows and does on her own ----------------------------------------------
  await d.picture(
    "60-conversation",
    on("franziska", {
      title: "Talk with Franziska",
      text: `Conversations keeps every chat. What she does is shown apart from what she says. ${said}`,
      before: async (page) => {
        await go("Conversations")(page);
        await say(page, "What should I do next?");
        await replied(page, "a quick one");
        await say(page, "Remind me in 20 minutes to take a break");
        await replied(page, "I will remind you");
      },
      notes: [
        { at: (page) => page.locator(".thread-row").first(), side: "left", text: "Earlier chats can be opened and continued." },
        { at: button(/New private chat/), side: "left", text: "A private chat: nothing from it is remembered." },
        { at: (page) => page.locator(".toolrow").last(), side: "right", text: "What she really did, with its result. If it had failed, it would say so here." },
        { at: (page) => page.locator(".memory-switch"), side: "right", text: "Off: she keeps nothing from this chat in her memory." },
        { at: (page) => page.locator(".composer-bar"), side: "right", text: "Write to her in plain words. Enter sends." },
      ],
    }),
  );
  await d.steps(
    "61-memory",
    on("franziska", {
      title: "Correct what she remembers",
      text: "Personal Memory lists everything she keeps about you, and where it came from.",
      before: go("Personal Memory"),
    }),
    async (page, step) => {
      const guess = record("Works best in the evening");
      await step("She marks what she only guessed, and quotes what you said.", { at: guess });
      await guess(page).getByRole("button", { name: "Correct" }).click();
      const dialog = page.getByRole("dialog");
      await dialog.getByLabel("What should be remembered").fill("Works best in the morning, after a walk");
      await step("Press Correct and write what is true.", { at: () => dialog.getByLabel("What should be remembered") });
      await button("Save")(page).click();
      await dialog.waitFor({ state: "hidden" });
      await step("Your wording counts as confirmed. The old one is not learned again.", { at: record("Works best in the morning") });
      await record("Is building a portfolio")(page).getByRole("button", { name: "Exclude" }).click();
      await step("Exclude goes further: nothing similar is remembered from then on.", { at: (p) => p.getByRole("dialog") });
    },
  );
  await d.steps(
    "62-automation",
    on("franziska", {
      title: "Get your day every morning",
      text: "An automation does one thing at a time or after an event you choose. She cannot change your rules.",
      before: go("Automations"),
    }),
    async (page, step) => {
      const use = button("Use Daily briefing");
      await step("Open Automations and start from a ready-made rule.", { at: use });
      await use(page).click();
      const dialog = page.getByRole("dialog");
      await step("Set the time and the days, then save.", { at: () => dialog });
      await button("Save and turn on")(page).click();
      await dialog.waitFor({ state: "hidden" });
      const rule = record("Daily briefing");
      await step("The rule is on. Run now tries it at once.", { at: rule });
      await rule(page).getByRole("button", { name: "Run now" }).click();
      const result = (p) => p.locator(".section:visible", { has: p.getByRole("heading", { name: "Recent runs" }) }).locator(".record").first();
      await result(page).waitFor();
      await scroll(result)(page);
      await step("Recent runs shows what it did: here, the day from your own records.", { at: result });
    },
  );

  // ---- Studio --------------------------------------------------------------------------
  // Not a video: applying a character resizes her real window, and a recording cannot follow that.
  await d.steps(
    "70-set-up-the-character",
    on("config", {
      title: "Make her look the way you like",
      text: "Character Setup in Franziska Studio. Everything can be tried before it changes the desktop.",
      before: go("Character Setup"),
    }),
    async (page, step) => {
      await button("happy")(page).click();
      await step("Try her moods here. This one is happy.", { at: (p) => p.locator(".chip-row").nth(1) });
      const other = page.getByRole("radio", { name: /VRM 1.0 sample/ });
      // The 3D sample comes from the test profile, if it was downloaded there (scripts/demo/app.mjs).
      if (await other.count()) {
        await other.click();
        await page.waitForTimeout(3000);
        await step("Choose another character. The preview shows the figure, the desktop does not change yet.", { at: () => other });
        await step("Apply puts it on the desktop.", { at: button("Apply") });
        await button("Apply")(page).click();
      } else {
        await step("The orb can stand beside her, replace her, or be turned off.", { at: section("The orb") });
      }
      await page.waitForTimeout(1000);
      await stage.show([PARTS.character]);
      await step("Only the looks are new. Her name, her manner and what she remembers stay.");
    },
  );
  await d.steps(
    "71-personality",
    on("config", {
      title: "Choose how she talks to you",
      text: `Personality changes her words, never what she may do. ${said}`,
      before: go("Personality"),
    }),
    async (page, step) => {
      const sample = async () => {
        await page.locator(".preview-reply").evaluateAll((all) => all.forEach((el) => (el.dataset.old = "1")));
        await button("Preview")(page).click();
        await button("Asking...")(page).waitFor({ state: "visible" }).catch(() => {});
        await button("Preview")(page).waitFor();
        await scroll(section("Preview"))(page);
      };
      await sample();
      await step("Preview lets her answer a sentence in her present manner.", { at: section("Preview") });
      await scroll(setting("Communication style"))(page);
      await page.getByRole("button", { name: "Playful", exact: true }).click();
      await step("Choose another style. Below it you can add your own words.", { at: setting("Communication style") });
      await sample();
      await step("The same sentence, answered playfully. Nothing is applied yet.", { at: section("Preview") });
      await scroll(button("Apply"))(page);
      await step("Apply makes it her manner from now on.", { at: button("Apply") });
    },
  );
  await d.picture(
    "72-character-setup",
    on("config", {
      title: "Franziska Studio: Character Setup",
      text: "Studio is the settings window. It can stay closed while she works.",
      before: go("Character Setup"),
      notes: [
        { at: (page) => page.locator(".sidenav"), side: "left", text: "All settings, by subject: her character, the small helpers, and the system behind them." },
        { at: (page) => page.locator(".setup-stage"), side: "left", text: "A live preview of what you are trying out." },
        { at: (page) => page.locator(".chip-row").first(), side: "left", text: "Look at her in every state before you decide." },
        { at: (page) => page.locator(".pack-list"), side: "right", text: "The characters you have. Your own go into the folder named below." },
        { at: section("Desktop presence"), side: "right", text: "Whether she is on the desktop, how large, and where." },
        { at: (page) => page.locator("#samples"), side: "right", text: "Free 3D characters to download, with their licence." },
      ],
    }),
  );
  await d.picture(
    "73-permissions",
    on("config", {
      title: "Franziska Studio: how far she may go",
      text: "Permissions apply however you talk to her, and also to your automations.",
      before: go("Permissions"),
      crop: { x: 0, y: 0, width: 1180, height: 420 },
      notes: [
        { at: (page) => page.getByRole("button", { name: "Ask for consequential", exact: true }), side: "left", text: "Usual choice: small things you ask for just happen, deleting and big changes wait for your yes." },
        { at: (page) => page.getByRole("button", { name: "Ask for every change", exact: true }), side: "right", text: "She asks before every change." },
        { at: (page) => page.getByRole("button", { name: "Read only", exact: true }), side: "right", text: "She can look and answer, but change nothing." },
        { at: setting("Let rules act"), side: "right", text: "Off: automations still notify you, but do nothing by themselves." },
      ],
    }),
  );
};

try {
  await demo(
    {
      app: "Franziska",
      about: "A character on your Windows desktop who helps you plan, focus and remember, and her settings window, Franziska Studio.",
      root: new URL("..", import.meta.url),
      cdp: { port: CDP_PORT, match: isStage },
    },
    async (d) => {
      await scenes(d);
      // While its page can still be reached, so that the application ends as from its tray menu.
      await stage?.restore();
      await app.stop(() => stage?.op("shell.quit"));
    },
  );
} finally {
  await app.stop();
}
