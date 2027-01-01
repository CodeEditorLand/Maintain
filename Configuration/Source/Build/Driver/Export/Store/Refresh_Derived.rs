//! # Build::Driver::Export::Store::Refresh_Derived: Refresh the derived tables (`Cascade::Run`, `Key::Collect`,

/// Refresh the derived tables (`Cascade::Run`, `Key::Collect`,
/// `Store::Interface::Boundary::Derive` and write) when the knowledge store
/// exists; `Ok(())` when the store is current.
///
/// A store locked by another process (a running `Rest Server` or the parent
/// build holding it) is retried with bounded backoff; if it stays locked the
/// refresh is skipped with a note rather than failing the verify cascade.
///
/// # Errors
///
/// Returns a message naming the refresh step when a reducer, boundary derive
/// or boundary write fails for a reason other than the store lock.
pub(crate) fn Fn(Knowledge:&std::path::Path) -> Result<(), String> {

	if Absent(Knowledge) {
		return Ok(());
	}

	match (|| -> Result<(), String> {
		M!((Retry(|| Store::Flow::Reducer::Run::Fn(Knowledge, "Cascade::Run"))) |> Context("verify cascade refresh"))?;

		M!((Retry(|| Store::Flow::Reducer::Run::Fn(Knowledge, "Key::Collect"))) |> Context("verify keys refresh"))?;

		let Boundaries = M!((Retry(|| Store::Interface::Boundary::Derive(Knowledge))) |> Context("verify boundary derive"))?;

		M!((Retry(|| Store::Interface::Boundary::Write(Knowledge, &Boundaries))) |> Context("verify boundary write"))?;

		Ok(())
	})() {
		Ok(()) => Ok(()),

		Err(Cause) if Locked(&Cause) => {
			Hosted::BestEffort_Stderr!(
				"note: derived refresh skipped, store locked: {Cause}"
			);

			Ok(())
		},

		Err(Cause) => Err(Cause),
	}
}

use crate::Build::Driver::{
	Export::{
		Contract::Context::ContractContextRowType as Context,
		Hook::{
			Build::Fn as Build,
			Derive::Fn as Derive,
		},
		Pipeline::{
			Run::Fn as Run,
		},
		Store::{
			Absent::Fn as Absent,
			Locked::Fn as Locked,
			Retry::Fn as Retry,
		},
	},
};

use self::Fn as Refresh_Derived;
