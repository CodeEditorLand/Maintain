//! # Build::Coordinator::Plan::Stage_Spec::New: build one stage row with the session deadline

impl super::Struct {
	/// Build one stage row with the session deadline.
	pub fn New(Kind: Stage_Kind, Name: impl Into<String>) -> Self {
		Stage_Spec { Kind, Name: Name.into(), Timeout: None }
	}
}

use super::Struct as Stage_Spec;

use crate::Build::Coordinator::Vocabulary::Stage_Kind::Enum as Stage_Kind;
