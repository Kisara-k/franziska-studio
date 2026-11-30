//! Which operations are available to the agent right now. Extensions add their module
//! switch here; a disabled module's operations are not offered and cannot be called.

use crate::core::Core;
use crate::ops::OpDef;

pub fn available(_core: &Core, _op: &OpDef) -> bool {
    true
}
