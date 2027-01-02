//! # DeriveChannel::SkyEvent::CommonAliases: read the Descriptor alias metadata pairs for the Sky event mirror
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Vec<(String, String)>>`: the declared TypeScript
//!   spelling aliases read from `Common::IPC::Descriptor::Table::Aliases()` (the
//!   Descriptor `Row::Ts_Alias` metadata rows); no hand alias file is read.
//! - The parameter is kept for call-site compatibility; the Descriptor table is
//!   compiled data, so no filesystem read can fail.

/// Read the Descriptor alias metadata pairs for the Sky event mirror.
pub fn Fn(_LandRoot: &Path) -> ErrorResultType<Vec<(String, String)>> {
	Ok(Common::IPC::Descriptor::Table::Aliases()
		.into_iter()
		.map(|(Rust, TypeScript)| (Rust.to_string(), TypeScript.to_string()))
		.collect())
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
