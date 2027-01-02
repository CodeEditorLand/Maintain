//! # Build::Coordinator::Vocabulary::Stage_Kind::As_Str: the coordinator lifecycle spelling used in ledger rows, plan keys and reports

impl super::Enum {
	/// The coordinator lifecycle spelling used in ledger rows, plan keys and
	/// reports; not a `Build::Order` stage id or `Build::Pipeline::Stage::Enum` id
	/// (label overlap is spelling-only; see the module contract).
	pub fn As_Str(&self) -> &str {
		match self {
			Stage_Kind::Resolve => crate::Build::Order::Stage_Resolve,

			Stage_Kind::Facts => "facts",

			Stage_Kind::Derive => crate::Build::Order::Stage_Derive,

			Stage_Kind::Prepare => crate::Build::Order::Stage_Prepare,

			Stage_Kind::Execute => crate::Build::Order::Stage_Execute,

			Stage_Kind::Compile => crate::Build::Order::Stage_Compile,

			Stage_Kind::Stage => crate::Build::Order::Stage_Stage,

			Stage_Kind::Build => crate::Build::Order::Stage_Build,

			Stage_Kind::Package => crate::Build::Order::Stage_Package,

			Stage_Kind::Verify => crate::Build::Order::Stage_Verify,

			Stage_Kind::Settle => crate::Build::Order::Stage_Settle,

			Stage_Kind::Size => crate::Build::Order::Stage_Size,

			Stage_Kind::Named(Name) => Name.as_str(),
		}
	}
}

use super::Enum as Stage_Kind;
