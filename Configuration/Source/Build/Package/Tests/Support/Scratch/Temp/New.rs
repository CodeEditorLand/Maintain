//! # Build::Package::Tests::Support::Scratch::Temp::New: create one unique scratch directory

impl Struct {
	/// Create one unique scratch directory for a package fixture.
	pub(crate) fn New(Name: &str) -> Self {
		let Unique = SystemTime::now()
			.duration_since(UNIX_EPOCH)
			.map(|Each| Each.as_nanos())
			.unwrap_or(0);

		let Path = std::env::temp_dir().join(format!(
			"land-package-{Name}-{}-{Unique}",
			std::process::id()
		));

		std::fs::create_dir_all(&Path).expect("create temp root");

		Self { Path }
	}
}

use std::time::{SystemTime, UNIX_EPOCH};

use super::Struct;
