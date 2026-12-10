//! Which of the two windows a launch asks for. The application is one process (`franziska`);
//! the Studio launcher (`franziska-studio`) starts it, or reaches the running one, with
//! [`STUDIO_FLAG`]. This file uses the standard library only: the launcher compiles it too.

/// File stem of the executable that hosts the application. Only the launcher needs it.
#[allow(dead_code)]
pub const HOST_BINARY: &str = "franziska";

/// File stem of the launcher that opens Franziska Studio.
pub const STUDIO_BINARY: &str = "franziska-studio";

/// The argument that asks for the Studio window instead of the agent window.
pub const STUDIO_FLAG: &str = "--studio";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Launch {
    /// Franziska: the agent window with the main workspace.
    Agent,
    /// Franziska Studio: the window with the configuration workspace.
    Studio,
}

/// Reads the request from a command line whose first item is the program itself, as both
/// `std::env::args` and a second launch forwarded by the single-instance plugin give it.
pub fn requested<S: AsRef<str>>(args: impl IntoIterator<Item = S>) -> Launch {
    if args
        .into_iter()
        .skip(1)
        .any(|arg| arg.as_ref() == STUDIO_FLAG)
    {
        Launch::Studio
    } else {
        Launch::Agent
    }
}

/// The file name of a sibling executable on this platform.
pub fn executable(stem: &str) -> String {
    format!("{stem}{}", std::env::consts::EXE_SUFFIX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_launch_asks_for_the_agent_window() {
        assert_eq!(requested(["franziska.exe"]), Launch::Agent);
        assert_eq!(requested(Vec::<String>::new()), Launch::Agent);
    }

    #[test]
    fn the_flag_asks_for_studio_wherever_it_stands() {
        assert_eq!(requested(["franziska.exe", "--studio"]), Launch::Studio);
        assert_eq!(
            requested(["franziska.exe", "--other", "--studio"]),
            Launch::Studio
        );
    }

    #[test]
    fn a_program_path_that_looks_like_the_flag_is_not_a_request() {
        assert_eq!(requested(["--studio"]), Launch::Agent);
        assert_eq!(
            requested([r"C:\apps\franziska-studio\franziska.exe"]),
            Launch::Agent
        );
    }
}
