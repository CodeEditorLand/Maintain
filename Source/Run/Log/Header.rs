//! # Run::Log::Header: the run banner
//!
//! ## What this is
//!
//! The three-line banner that opens a run, plus the workbench line when a
//! workbench is known.
//!
//! ## What it refuses
//!
//! - A rewritten text: the rule width and the label are the contract.

/// Log the banner of one run.
pub fn Fn(Profile:&str, Workbench:Option<&str>) {
	use log::info;

	info!("========================================");

	info!("Land Run: {}", Profile);

	info!("========================================");

	match Workbench {
		Some(Chosen) => {
			info!("Workbench: {}", Chosen);
		},

		None => {},
	}
}
