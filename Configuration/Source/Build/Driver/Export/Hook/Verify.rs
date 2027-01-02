//! # Build::Driver::Export::Hook::Verify: the `verify` hook: verify the configured distribution artefacts, refresh the derived tables and run the store checks

/// The `verify` hook: verify the pre-existing distribution artefacts a
/// configured `binary` block asks for through `Verify_Distribution`, then
/// refresh the derived tables and run the store checks through
/// `Refresh_Store`, reporting the zero-diagnostic outcome.
pub(crate) fn Fn(Context: &Context) -> Result<Outcome, String> {
	if Distribution_Configured(Context) {
		let Path = Bundle_Path(Context);

		Verify_Distribution(Context, &Path)?;
	}

	crate::Build::Driver::Procedure::Verify::Fn(&Context.Knowledge)
}

use crate::Build::Driver::{
	Export::{
		Bundle::{
			Bundle_Path::Fn as Bundle_Path,
			Distribution_Configured::Fn as Distribution_Configured,
		},
		Contract::Context::ContractContextRowType as Context,
		Distribution::Verify_Distribution::Fn as Verify_Distribution,
		Hook::Build::Fn as Build,
		Store::Refresh_Store::Fn as Refresh_Store,
	},
	Procedure::Outcome::ProcedureOutcomeRow as Outcome,
};
use self::Fn as Verify;
