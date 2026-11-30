//! Selected context added to the agent's instructions. Kept small and relevant; grows with
//! memory and the extensions.

use crate::core::Core;

pub fn for_prompt(_core: &Core, _thread_id: &str) -> String {
    String::new()
}
