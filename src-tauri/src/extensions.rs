//! Where the extensions plug into the core: their operations, the state they add to the
//! character's context, and what they do at start. The core depends on nothing else of
//! them.

use crate::core::Core;
use crate::ops::OpDef;
use std::sync::Arc;

pub fn ops() -> Vec<OpDef> {
    crate::ext::ops()
}

/// Short summaries of current state the character may need to answer truthfully.
pub fn context(core: &Core) -> Vec<String> {
    crate::ext::context(core)
}

/// Runs once after the core is ready and owns the profile.
pub fn start(core: &Arc<Core>) {
    crate::ext::automations::reconcile(core);
    crate::ext::scheduler::start(core);
}
