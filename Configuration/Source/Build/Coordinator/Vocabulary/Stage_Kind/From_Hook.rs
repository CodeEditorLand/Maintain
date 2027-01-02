//! # Build::Coordinator::Vocabulary::Stage_Kind::From_Hook: map one export hook name to its coordinator lifecycle kind

impl super::Enum {
	/// Map one export hook name owned by
	/// `Store::Workflow::Procedure::Export_Handlers::Const` to its coordinator
	/// lifecycle kind; `None` when the name is not one of the eight export
	/// hooks (for example `facts`, `extract-facts`, or a legacy stage id).
	pub fn From_Hook(Hook: &str) -> Option<Self> {
		if !Store::Workflow::Procedure::Export_Handlers::Const.contains(&Hook) {
			return None;
		}

		match Hook {
			crate::Build::Order::Stage_Resolve => Some(Stage_Kind::Resolve),

			crate::Build::Order::Stage_Derive => Some(Stage_Kind::Derive),

			crate::Build::Order::Stage_Compile => Some(Stage_Kind::Compile),

			crate::Build::Order::Stage_Stage => Some(Stage_Kind::Stage),

			crate::Build::Order::Stage_Build => Some(Stage_Kind::Build),

			crate::Build::Order::Stage_Package => Some(Stage_Kind::Package),

			crate::Build::Order::Stage_Verify => Some(Stage_Kind::Verify),

			crate::Build::Order::Stage_Settle => Some(Stage_Kind::Settle),

			_ => None,
		}
	}
}

use super::Enum as Stage_Kind;
