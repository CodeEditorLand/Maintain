//! # Build::Coordinator::View::Options::Default: safe programmatic defaults

impl Default for super::Struct {
	fn default() -> Self {
		Options {
			Capacity: 64,

			Completion_Capacity: 64,

			Max_In_Flight: 1,

			Timeout: Duration::from_secs(6 * 3600),

			Ledger: 64,
		}
	}
}

use std::time::Duration;

use super::Struct as Options;
