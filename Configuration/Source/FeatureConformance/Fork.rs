//! # FeatureConformance::Fork: detect forked feature registries
//!
//! ## Contract
//!
//! - `Registry_Forks(Root) -> Result<Vec<Finding>, String>`: the one check
//!   `FeatureCore::Validate` does not own: no first-party source file outside
//!   the canonical `FeatureCore/` registry directory may declare a parallel
//!   feature or capability row table (`FeatureRow::New(` /
//!   `CapabilityRow::New(` constructor calls, or a `const`/`static` slice typed
//!   `&[FeatureRow]` / `&[CapabilityRow]`). Such a file is a fork of the
//!   canonical registry and is reported by path.
//! - Registry/manifest parity, unique IDs, requirement closure, umbrella
//!   membership and profile coverage are owned by `FeatureCore::Validate`;
//!   their failures are projected from the canonical `Core` output by `Facts`,
//!   never re-implemented here.
//!
//! ## Limits
//!
//! - The source scan is lexical over `.rs` files; it looks for the registry
//!   constructor/type spelling, not arbitrary lookalike tables. It never edits
//!   files.
//! - The fork scanner's own directory (`FeatureConformance/`) holds the
//!   signature literals it searches for and is skipped.

use std::path::Path;

use super::Contract;

/// One fork finding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {

	pub Severity:String,

	pub Code:String,

	pub Message:String,

	pub Subject:String,
}

/// Scan for forked feature or capability registries outside `FeatureCore/`.
///
/// # Errors
///
/// Returns a message when a source root cannot be walked or read.
pub fn Registry_Forks(Root:&Path) -> Result<Vec<Finding>, String> {

	let mut Out:Vec<Finding> = Vec::new();

	let Canonical =
		Contract::Join(Root, Contract::Canonical_Registry_Directory);

	let Scanner = Contract::Join(Root, Contract::Scanner_Directory);

	for Relative in Contract::Fork_Scan_Roots {
		let At = Contract::Join(Root, Relative);

		let mut Pending = vec![At];

		while let Some(Directory) = Pending.pop() {
			let Entries = std::fs::read_dir(&Directory)
				.map_err(|Why| format!("{}: {Why}", Directory.display()))?;

			for Entry in Entries.flatten() {
				let Path = Entry.path();

				if Path.is_dir() {
					if Path.starts_with(&Canonical)

						|| Path.starts_with(&Scanner)

					{
						continue;
					}

					Pending.push(Path);

					continue;
				}

				if Path.extension().and_then(|Each| Each.to_str()) != Some("rs")

				{
					continue;
				}

				if Path.starts_with(&Canonical) || Path.starts_with(&Scanner) {
					continue;
				}

				let Text = std::fs::read_to_string(&Path)
					.map_err(|Why| format!("{}: {Why}", Path.display()))?;

				let Relative = Path
					.strip_prefix(Root)
					.unwrap_or(&Path)
					.to_string_lossy()
					.replace('\\', "/");

				for Signature in Fork_Signatures(&Text) {
					Out.push(Finding {
						Severity:String::from("Error"),
						Code:String::from("fork-feature-registry"),
						Message:format!(
							"{Relative} declares `{Signature}` outside the canonical FeatureCore registry; reuse FeatureCore::Registry instead of forking the table"
						),
						Subject:Relative.clone(),
					});
				}
			}
		}
	}

	Ok(Out)
}

/// The parallel-registry signatures present in one Rust source text.
///
/// A constructor call (`FeatureRow::New(` / `CapabilityRow::New(`) is always
/// a registry row declaration. A `:&[FeatureRow]` slice type is only a
/// registry table when it sits on a `const` or `static` item; a function
/// parameter such as `FeatureMatrix::Validate`'s derived rows is not a fork.
fn Fork_Signatures(Text:&str) -> Vec<String> {

	let mut Out:Vec<String> = Vec::new();

	for Line in Text.lines() {
		let mut Push = |Signature:&str| {
			if !Out.iter().any(|Each| Each == Signature) {
				Out.push(Signature.to_string());
			}
		};

		if Line.contains("FeatureRow::New(") {
			Push("FeatureRow::New(");
		}

		if Line.contains("CapabilityRow::New(") {
			Push("CapabilityRow::New(");
		}

		let Table = Line.contains("const ") || Line.contains("static ");

		if Table {
			for Signature in [
				":&[FeatureRow]",

				":&[CapabilityRow]",

				":&'static [FeatureRow]",

				":&'static [CapabilityRow]",
			] {
				if Line.contains(Signature) {
					Push(Signature);
				}
			}
		}
	}

	Out
}
