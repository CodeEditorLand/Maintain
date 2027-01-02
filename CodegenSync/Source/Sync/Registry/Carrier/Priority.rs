//! # CodegenSync::Sync::Registry::Carrier::Priority: render the channel priority arms
//!
//! ## Contract
//!
//! - `Fn(Rows:&[&Row::Struct]) -> String`: render the `Lane::High` arms for
//!   every `Priority::High` channel row then the `Lane::Low` arms for every
//!   `Priority::Low` channel row, each in `Table::Channels()` order, matching
//!   the checked-in `Priority.rs` arm block.
//! - `MUST` keep the High block before the Low block and leave the authored
//!   `_ => Lane::Normal,` arm to the shell.
//!
//! ## Limits
//!
//! - Renders arms only; the caller splices and stamps the carrier.

/// Render the High and Low priority arms from the Descriptor channel rows.
pub fn Fn(Rows: &[&Row::Struct]) -> String {
	let mut Out = String::new();

	for Each in Rows {
		if Each.Priority == Priority::High {
			Out.push_str(&format!(
				"\t\t{} => Lane::High,\n",
				Each.Variant
			));
		}
	}

	for Each in Rows {
		if Each.Priority == Priority::Low {
			Out.push_str(&format!(
				"\t\t{} => Lane::Low,\n",
				Each.Variant
			));
		}
	}

	Out
}

use Common::IPC::Descriptor::{Priority, Row};
