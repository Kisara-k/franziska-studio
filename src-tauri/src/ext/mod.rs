//! The extensions: capabilities added on the character core. Each owns its state and
//! registers operations; direct controls and the character use the same ones.

pub mod activity;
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
    all
}

/// Current state for the character's context, so that what it says about the application
/// matches what is true.
pub fn context(core: &Core) -> Vec<String> {
    let mut parts = Vec::new();
    if crate::capability::module_enabled(core, "focus") {
        parts.push(focus::summary_for_prompt(core));
    }
    if crate::capability::module_enabled(core, "tasks") {
        parts.push(tasks::summary_for_prompt(core));
    }
    if crate::capability::module_enabled(core, "planner") {
        parts.push(planner::summary_for_prompt(core));
    }
    if crate::capability::module_enabled(core, "habits") {
        parts.push(personal::habits_for_prompt(core));
    }
    if crate::capability::module_enabled(core, "wellbeing") {
        parts.push(personal::wellbeing_for_prompt(core));
    }
    if crate::capability::module_enabled(core, "reminders") {
        parts.push(reminders::summary_for_prompt(core));
    }
    parts.retain(|p| !p.trim().is_empty());
    vec![format!(
        "Current state of the application (authoritative; never contradict it):\n{}",
        parts.join("\n")
    )]
}

/// The character's optional remark when a focus session completes. It is a separate,
/// later step: the session is already finalized and notified. It happens only when the
/// user enabled it, quiet mode is off and a model is configured.
pub fn comment_on_completion(core: &std::sync::Arc<Core>, at: DateTime<Utc>) {
    let enabled = crate::settings::get(core, "notifications")
        .map(|s| s["character_comment"].as_bool().unwrap_or(false))
        .unwrap_or(false);
    let configured = crate::agent::provider_config(core)
        .map(|(url, model)| !url.is_empty() && !model.is_empty())
        .unwrap_or(false);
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
    if crate::capability::module_enabled(core, "habits") {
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
    if crate::capability::module_enabled(core, "activity") && activity::enabled(core) {
        let _ = activity::sample(core, at, activity::foreground());
    }
    delivered
}
