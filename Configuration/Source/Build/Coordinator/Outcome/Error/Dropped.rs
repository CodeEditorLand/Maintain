//! # Build::Coordinator::Outcome::Error::Dropped: the dropped-request error of a run request

impl super::Struct {
	pub(in crate::Build::Coordinator) fn Dropped() -> Self {
		Run_Error {
			Kind: Error_Kind::Closed,

			Stage: None,

			Message: String::from("build coordinator dropped the request"),
		}
	}
}

use super::Struct as Run_Error;

use crate::Build::Coordinator::Vocabulary::Error_Kind::Enum as Error_Kind;
