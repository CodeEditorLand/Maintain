//! # Test::Provenance::Support::Shard::Seed_Shard_Store: seed sealed command and constant tables under a scratch Target store.

/// Seed sealed command and constant tables under a scratch Target store.
pub(crate) fn Fn(Root: &Path) -> PathBuf {
	let Store_Path = Root.join("Target/Knowledge.redb");

	std::fs::create_dir_all(Root.join("Target")).expect("target directory");

	Store::Contract::Command::Write(
		&Store_Path,
		&[Store::Contract::Command::Type {
			ID: String::from("test.command"),

			Module: String::from("vs/test.ts"),

			Line: Some(1),

			SourceSHA256: None,

			Side: String::from("browser"),

			Derivation: String::from("test"),
		}],
	)
	.expect("seed command table");

	Store::Upstream::Constant::Write(
		&Store_Path,
		&[Store::Upstream::Constant::Type {
			Name: String::from("test.constant"),

			Value: String::from("value"),

			Family: String::from("family"),

			Origin: String::from("origin:1"),
		}],
	)
	.expect("seed upstream constant table");

	Store::Shard::Seal::All::Fn(&Store_Path).expect("seal every shard");

	Store_Path
}

use std::path::{Path, PathBuf};
