//! # Build::Coordinator::Outcome::Error::Closed: the closed-session error of a run request

impl super::Struct {
	pub(in crate::Build::Coordinator) fn Closed() -> Self {
		Run_Error {
			Kind: Error_Kind::Closed,

			Stage: None,

			Message: String::from("build coordinator is shut down"),
		}
	}
}

use super::Struct as Run_Error;

use crate::Build::Coordinator::Vocabulary::Error_Kind::Enum as Error_Kind;
