//! The extensions: capabilities added on the character core. Each owns its state and
//! registers operations; direct controls and the character use the same ones.

pub mod activity;
pub mod apps;
pub mod automations;
pub mod focus;
pub mod notifications;
pub mod personal;
pub mod planner;
pub mod reminders;
pub mod review;
pub mod scheduler;
pub mod shortcuts;
pub mod tasks;

use crate::core::Core;
use crate::ops::OpDef;
use chrono::{DateTime, Utc};

pub fn ops() -> Vec<OpDef> {
    let mut all = Vec::new();
    all.extend(tasks::ops());
    all.extend(focus::ops());
    all.extend(reminders::ops());
    all.extend(notifications::ops());
    all.extend(planner::ops());
    all.extend(shortcuts::ops());
    all.extend(personal::ops());
    all.extend(review::ops());
    all.extend(activity::ops());
    all.extend(automations::ops());
    all.extend(apps::ops());
    all
}

/// A length of time as the pages write it (`minutesText` in `src/core/ext.ts`).
pub fn duration_text(minutes: i64) -> String {
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    }
}

/// Current state for the character's context, so that what it says about the application
/// matches what is true.
pub fn context(core: &Core) -> Vec<String> {
    let mut parts = vec![
        focus::summary_for_prompt(core),
        tasks::summary_for_prompt(core),
        planner::summary_for_prompt(core),
    ];
    if crate::capability::module_enabled(core, "personal") {
        parts.push(personal::habits_for_prompt(core));
    }
    parts.push(reminders::summary_for_prompt(core));
    parts.retain(|p| !p.trim().is_empty());
    let mut sections = vec![format!(
        "Current state of the application (authoritative; never contradict it):\n{}",
        parts.join("\n")
    )];
    sections.push(apps::summary_for_prompt(core));
    sections.retain(|s| !s.trim().is_empty());
    sections
}

/// The character's optional remark when a focus session completes. It is a separate,
/// later step: the session is already finalized and notified. It happens only when the
/// user enabled it, quiet mode is off and a model is configured.
pub fn comment_on_completion(core: &std::sync::Arc<Core>, at: DateTime<Utc>) {
    let enabled = crate::settings::get(core, "notifications")
        .map(|s| s["character_comment"].as_bool().unwrap_or(false))
        .unwrap_or(false);
    let configured = crate::agent::chat_model(core).is_ok();
    if !enabled || !configured || notifications::quiet_now(core, at) {
        return;
    }
    let _ = crate::agent::start_prompted_turn(
        core,
        "(The user's focus session has just completed; the application already recorded and announced it. Say one short, warm sentence about it. Do not use any tool.)",
    );
}

/// Further time-driven work: habit reminders, and the activity sample when the user
/// opted in. The sample rides on the scheduler's wake-ups, so it adds no timer of its own.
pub fn tick_more(core: &Core, at: DateTime<Utc>) -> usize {
    let mut delivered = 0;
    if crate::capability::module_enabled(core, "personal") {
        match personal::fire_habit_reminders(core, at) {
            Ok(notices) => {
                for id in notices {
                    notifications::deliver(core, &id, at, None);
                    delivered += 1;
                }
            }
            Err(e) => eprintln!("scheduler: habits: {}", e.message),
        }
    }
    if activity::enabled(core) {
        let _ = activity::sample(core, at, activity::foreground());
    }
    delivered
}
