//! # StateAuthority::Support::Fact::CocoonFact: build the Cocoon ownership fact for one generated shape

/// Build the Cocoon ownership fact for one generated shape.
pub(crate) fn Fn(
	Shape: &str,

	SetName: &str,

	Methods: Vec<String>,
) -> CocoonOwnership {
	CocoonOwnership {
		Source: MainThreadProtocolRows.to_string(),

		Set: SetName.to_string(),

		Methods: Methods.len(),

		MethodNames: Methods.clone(),

		Present: !Methods.is_empty(),
	}
}

use crate::Constant::Source::MainThreadProtocolRows::Const as MainThreadProtocolRows;
use crate::Model::Fact::CocoonOwnership::Struct::Struct as CocoonOwnership;
