//! # Implementation::Read::JSON: Resolve one legacy logical fact key or read a JSON array.
//!
//! ## Contract
//!
//! - `Fn`: the legacy logical keys under `Element/Rest/Generated/Fact/`
//!   (`schemas`, `surfaces`, `proxies`, `services`, `channels`, `events`,
//!   `commands`) are derivation identifiers, not files: each resolves to its
//!   typed `Store` family rows in `Target/Knowledge.redb` through `Family` and
//!   the family's `JSON_Rows`. Any other repository-relative path is read as a
//!   JSON array file.
//! - `Digest`: the canonical row digest of every requested logical Rest fact
//!   key, read from one `Store::Foundation::Family::Snapshot` over the same
//!   family resolved by `Family`. Unknown keys are skipped.
//!
//! ## Limits
//!
//! - One leaf of `Implementation::Read`; the parent module owns the shared
//!   contract.

type Rows_Reader = fn(&Path) -> Result<Vec<serde_json::Value>, String>;

/// Resolve one legacy logical Rest fact key to its typed Store family name and
/// row reader.
fn Family(Relative: &str) -> Option<(String, Rows_Reader)> {
	match Relative {
		"Element/Rest/Generated/Fact/schemas.json" => {
			Some((
				Store::Contract::Schema::Descriptor().Name(),
				Store::Contract::Schema::JSON_Rows as Rows_Reader,
			))
		},

		"Element/Rest/Generated/Fact/surfaces.json" => {
			Some((
				Store::Inventory::Surface::Descriptor().Name(),
				Store::Inventory::Surface::JSON_Rows as Rows_Reader,
			))
		},

		"Element/Rest/Generated/Fact/proxies.json" => {
			Some((
				Store::Contract::Proxy::Descriptor().Name(),
				Store::Contract::Proxy::JSON_Rows as Rows_Reader,
			))
		},

		"Element/Rest/Generated/Fact/services.json" => {
			Some((
				Store::Contract::Service::Descriptor().Name(),
				Store::Contract::Service::JSON_Rows as Rows_Reader,
			))
		},

		"Element/Rest/Generated/Fact/channels.json" => {
			Some((
				Store::Contract::Channel::Descriptor().Name(),
				Store::Contract::Channel::JSON_Rows as Rows_Reader,
			))
		},

		"Element/Rest/Generated/Fact/events.json" => {
			Some((
				Store::Lifecycle::Event::Descriptor().Name(),
				Store::Lifecycle::Event::JSON_Rows as Rows_Reader,
			))
		},

		"Element/Rest/Generated/Fact/commands.json" => {
			Some((
				Store::Contract::Command::Descriptor().Name(),
				Store::Contract::Command::JSON_Rows as Rows_Reader,
			))
		},

		_ => None,
	}
}

/// Resolve one legacy logical Rest fact key to typed redb rows, or read one
/// JSON array file for any other repository-relative path.
pub fn Fn<T: serde::de::DeserializeOwned>(
	LandRoot: &Path,

	Relative: &str,
) -> Result<Vec<T>, String> {
	let Store = LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	if let Some((_, Rows)) = Family(Relative) {
		let Table = Rows(&Store)
			.map_err(|Why| format!("implementation: {Relative}: {Why}"))?;

		return serde_json::from_str(
			&serde_json::to_string(&Table)
				.map_err(|Why| format!("implementation: {Relative}: {Why}"))?,
		)
		.map_err(|Why| format!("implementation: {Relative}: {Why}"));
	}

	let At = LandRoot.join(Relative);

	let Handle = std::fs::File::open(&At).map_err(|Why| {
		format!("implementation: cannot read `{}`: {Why}", At.display())
	})?;

	serde_json::from_reader(std::io::BufReader::new(Handle))
		.map_err(|Why| format!("implementation: {Relative}: {Why}"))
}

/// Canonical row digests of the legacy logical Rest fact keys in `Keys`,
/// resolved to their typed Store family tables through one family snapshot.
pub fn Digest(
	LandRoot: &Path,

	Keys: &[&str],
) -> Result<Vec<(String, String)>, String> {
	let Store = LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Snapshot = Store::Foundation::Family::Snapshot::Fn(&Store)
		.map_err(|Why| format!("implementation: Rest fact store: {Why}"))?;

	let mut Out: Vec<(String, String)> = Vec::new();

	for Key in Keys {
		let Some((Family_Name, _)) = Family(*Key) else {
			continue;
		};

		let Digest = Snapshot
			.Digest(&Family_Name)
			.map_err(|Why| format!("implementation: {Key}: {Why}"))?;

		Out.push(((*Key).to_string(), Digest));
	}

	Ok(Out)
}

#[cfg(test)]
mod Tests {
	use super::Fn;

	#[test]
	fn reads_large_json_array_and_preserves_error_contexts() {
		let Root =
			TestSupport::Scratch::Dir::Fn("land-implementation-json", "root");

		let Padding = "x".repeat(200_000);

		std::fs::write(Root.join("large.json"), format!("[\"{Padding}\"]"))
			.expect("write large json");

		let Rows: Vec<String> =
			Fn(&Root, "large.json").expect("read large array");

		assert_eq!(Rows.len(), 1);

		assert_eq!(Rows[0].len(), 200_000);

		let Missing = Fn::<serde_json::Value>(&Root, "missing.json")
			.expect_err("missing");

		assert!(
			Missing.contains("implementation: cannot read")
				&& Missing.contains("missing.json"),
			"{Missing}"
		);

		std::fs::write(Root.join("bad.json"), b"[not json").expect("write bad");

		let Bad = Fn::<serde_json::Value>(&Root, "bad.json").expect_err("bad");

		assert!(Bad.contains("implementation: bad.json"), "{Bad}");

		TestSupport::Scratch::Clean::Fn(&Root);
	}
}

use std::path::Path;
