//! Where the extensions plug into the core: their operations, the state they add to the
//! character's context, and what they do at start. The core depends on nothing else of
//! them.

use crate::core::Core;
use crate::ops::OpDef;
use std::sync::Arc;

pub fn ops() -> Vec<OpDef> {
    Vec::new()
}

/// Short summaries of current state the character may need to answer truthfully.
pub fn context(_core: &Core) -> Vec<String> {
    Vec::new()
}

/// Runs once after the core is ready and owns the profile.
pub fn start(_core: &Arc<Core>) {}
