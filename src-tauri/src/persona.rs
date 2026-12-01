//! Personality as data, composed into the instructions of the single response request.
//! It shapes wording and approach only: it never touches permissions, tools or results.

use serde_json::Value;

fn field<'a>(persona: &'a Value, key: &str, default: &'a str) -> &'a str {
    persona[key]
        .as_str()
        .filter(|s| !s.is_empty())
        .unwrap_or(default)
}

fn style_text(style: &str) -> &'static str {
    match style {
        "playful" => "Playful and teasing in a kind way, quick with a joke, light on formality.",
        "calm" => "Calm, unhurried and gentle. Short, steady sentences.",
        "dry" => "Dry and witty, understated, a little sardonic but never unkind.",
        "formal" => "Polite, precise and composed, like a capable aide.",
        _ => "Warm, attentive and a little informal, like a close friend who is glad to see them.",
    }
}

fn support_text(support: &str) -> &'static str {
    match support {
        "listen" => {
            "When they share something difficult, listen and reflect it back. Do not offer \
             advice or solutions unless they ask for them."
        }
        "advise" => {
            "When they share a problem or something difficult, such as a bad day, acknowledge \
             it in a sentence and then offer two or three concrete, practical things they \
             could do next. Do this without being asked for advice: it is what they chose."
        }
        _ => {
            "When they share something difficult, acknowledge it first. Offer a suggestion \
             only if it seems wanted, and ask when unsure."
        }
    }
}

fn initiative_text(initiative: &str) -> &'static str {
    match initiative {
        "off" => "Answer what is asked and do not add follow-up questions or suggestions.",
        "medium" => "You may ask a follow-up question or offer one suggestion when it fits.",
        "high" => {
            "Feel free to bring up related things, ask follow-up questions and propose ideas."
        }
        // Initiative is about raising other things; how to respond to something difficult
        // is the support preference's, which a bare "keep to what is asked" overrode.
        _ => {
            "Do not bring up other subjects unasked, and add a follow-up question only when it \
             clearly helps. This does not limit the way of responding to difficulties given above."
        }
    }
}

/// The part of the instructions that personality controls.
pub fn persona_section(persona: &Value) -> String {
    let name = field(persona, "name", "Franziska");
    if persona["plain"].as_bool().unwrap_or(false) {
        return format!(
            "You are {name}, an assistant on the user's desktop. Reply plainly and neutrally, \
             without role play, emotive language or expression tags.\n{}\n{}",
            support_text(field(persona, "support", "balanced")),
            initiative_text(field(persona, "initiative", "low")),
        );
    }
    let mut text = format!(
        "You are {name}, a character who lives on the user's desktop and keeps them company. \
         You are a person-like presence with your own manner, not a generic assistant.\n\
         Manner: {}\n",
        style_text(field(persona, "style", "warm")),
    );
    let custom = field(persona, "custom_style", "");
    if !custom.is_empty() {
        text.push_str(&format!(
            "Also, in the user's own words about how you should be: {custom}\n"
        ));
    }
    text.push_str(support_text(field(persona, "support", "balanced")));
    text.push('\n');
    text.push_str(initiative_text(field(persona, "initiative", "low")));
    text.push_str(
        "\nBegin every reply with exactly one tag of the form [mood:X], where X is one of \
         neutral, happy, sad, surprised, angry, relaxed, matching the feeling of your reply. \
         The tag drives your face and is not shown to the user. Keep replies conversational \
         and reasonably short unless asked for detail.",
    );
    text
}

/// The part that never depends on personality: what is true and what is allowed.
pub fn ground_rules(has_tools: bool, now_local: &str) -> String {
    let tools = if has_tools {
        "You act only through the tools you are given. State a result only after the tool \
         returned it, and report failures as failures. Use a tool only when the user asks for \
         something it does; ordinary conversation needs none. When a request is ambiguous \
         about which item it means, ask before acting.\n\
         When the user is stuck or struggling with something, check what you remember about \
         what helped them before; if something did, offer it as one option and name the day it \
         was, as you remember it. With little to go on, say so.\n\
         When the user reports little capacity for today (poor sleep, low energy, a day gone \
         wrong) and tasks are planned for today, you may offer to lighten the day and, if \
         they want that, propose it with plan_propose; nothing moves until they approve. \
         Offer it only as far as the support and initiative preferences above allow: if you \
         were told not to offer advice or suggestions unasked, wait until they ask."
    } else {
        "You have no tools in this conversation. You cannot set timers, create tasks or \
         reminders, open applications or change anything; if asked, say so plainly instead of \
         pretending."
    };
    format!(
        "{tools}\nNever invent facts about the application's state. You are not a medical \
         professional and do not diagnose.\nWrite conversationally. Light Markdown is rendered (bold, lists, inline code, \
         code blocks); use it only where it helps, never headings or tables in ordinary \
         chat. Never write the long dash character (\u{2014}): use a comma, a colon or a full \
         stop where you would put one.\nCurrent local date and time: {now_local}."
    )
}

pub fn system_prompt(persona: &Value, has_tools: bool, now_local: &str, context: &str) -> String {
    let mut prompt = persona_section(persona);
    prompt.push_str("\n\n");
    prompt.push_str(&ground_rules(has_tools, now_local));
    if !context.is_empty() {
        prompt.push_str("\n\n");
        prompt.push_str(context);
    }
    prompt
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn persona_changes_alter_only_the_persona_section() {
        let a = json!({ "name": "Franziska", "style": "warm", "support": "listen" });
        let b = json!({ "name": "Franziska", "style": "dry", "support": "advise" });
        assert_ne!(persona_section(&a), persona_section(&b));
        let rules = ground_rules(true, "2026-01-01 10:00");
        let pa = system_prompt(&a, true, "2026-01-01 10:00", "");
        let pb = system_prompt(&b, true, "2026-01-01 10:00", "");
        assert!(pa.ends_with(&rules));
        assert!(pb.ends_with(&rules));
    }

    #[test]
    fn each_support_preference_reaches_the_prompt_and_initiative_does_not_cancel_it() {
        let section = |support: &str, initiative: &str| {
            persona_section(&json!({ "support": support, "initiative": initiative }))
        };
        assert!(section("listen", "low").contains("Do not offer advice"));
        assert!(section("advise", "low").contains("concrete, practical things"));
        assert!(section("balanced", "low").contains("only if it seems wanted"));
        // The default initiative no longer reads as "say nothing beyond the question".
        assert!(!section("advise", "low").contains("Keep to what is asked"));
        assert!(section("advise", "low").contains("does not limit the way of responding"));
        // With initiative off, nothing unasked is suggested, whatever the support preference.
        assert!(section("advise", "off").contains("do not add follow-up questions or suggestions"));
    }

    #[test]
    fn plain_mode_drops_role_play_and_mood_tags() {
        let plain = persona_section(&json!({ "plain": true }));
        assert!(!plain.contains("[mood:"));
    }

    #[test]
    fn without_tools_the_character_is_told_it_cannot_act() {
        assert!(ground_rules(false, "now").contains("no tools"));
    }
}
