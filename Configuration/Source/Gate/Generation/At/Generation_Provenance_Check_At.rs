//! # Gate::Generation::At::Generation_Provenance_Check_At: the generation provenance check at an explicit root: generated outputs carry the producer banner
//!
//! ## Contract
//!
//! - `Fn(LandRoot)` / `Check(LandRoot, Ledger)`: every generated `.rs`/`.ts`/
//!   `.md` output outside `Target/` carries the producer banner;
//!   section-spliced authored files are skipped.
//! - Per-file pass outcomes are cached through `Outcome_Cache` (shared
//!   `maintain-gate` verification ledger, slot
//!   `GenerationProvenanceCheck/<relative path>`): content SHA-256 + producer/
//!   version + header schema form the identity, a hit skips reading the output
//!   and scanning its banner, only passing outcomes are recorded and a failing
//!   recheck evicts any stale pass marker. `LAND_GATE_OUTCOME_RECHECK=1` forces
//!   a recheck and `LAND_REACTOR_BUILD=0` disables the cache.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::At`; the parent module owns the shared
//!   contract.

const Check_Name: &str = "GenerationProvenanceCheck";

const Owner: &str =
	"Element/Maintain/Configuration/Source/Provenance/Header.rs";

const Schema: &str = "land.generation-provenance/1";

fn Generator() -> String {
	format!("Maintain.Gate.GenerationProvenanceCheck@{Schema}")
}

/// The generation provenance check at an explicit root: every generated
/// `.rs`/`.ts`/`.md` output outside `Target/` carries the producer banner;
/// section-spliced authored files are skipped.
pub fn Fn(LandRoot: &Path) -> Result<(), String> {
	Check(LandRoot, &crate::Registry::Ledger::Fn())
}

/// The generation provenance check over an explicit ledger view.
pub fn Check(
	LandRoot: &Path,

	Ledger: &crate::Registry::Ledger::RegistryLedgerRow,
) -> Result<(), String> {
	for Row in &Ledger.Generators {
		if Row.Status == "Retired" {
			continue;
		}

		for Output in &Row.Outputs {
			let (Path, Section) = match Output.split_once('#') {
				Some((Path, Section)) => (Path, Some(Section)),

				None => (Output.as_str(), None),
			};

			if Section.is_some() {
				continue;
			}

			if Path.starts_with("Target/") || Path.contains("/Target/") {
				continue;
			}

			if !crate::Provenance::Header::Applies(Path) {
				crate::Provenance::Header::Fn(
					LandRoot,
					Path,
					&Row.Producer,
					&Row.Version,
				)
				.map_err(|Why| format!("{Why} ({})", Row.ID))?;

				continue;
			}

			let At = LandRoot.join(Path);

			let Ok(Digest) = Hosted::Digest::File::Fn(&At) else {
				crate::Provenance::Header::Fn(
					LandRoot,
					Path,
					&Row.Producer,
					&Row.Version,
				)
				.map_err(|Why| format!("{Why} ({})", Row.ID))?;

				continue;
			};

			let Configuration = [
				("check", Check_Name),
				("producer", Row.Producer.as_str()),
				("version", Row.Version.as_str()),
				("schema", Schema),
			];

			if let Ok(Probe) = super::Outcome_Cache::Probe(
				LandRoot,
				Check_Name,
				Path,
				&Digest,
				Owner,
				&Generator(),
				&Configuration,
			) {
				if Probe.Is_Hit() {
					continue;
				}
			}

			match crate::Provenance::Header::Fn(
				LandRoot,
				Path,
				&Row.Producer,
				&Row.Version,
			) {
				Ok(()) => {
					let _ = super::Outcome_Cache::Record(
						LandRoot,
						Check_Name,
						Path,
						&Digest,
						Owner,
						&Generator(),
						&Configuration,
					);
				},

				Err(Why) => {
					let _ = super::Outcome_Cache::Invalidate(
						LandRoot,
						Check_Name,
						Path,
						&Digest,
						Owner,
						&Generator(),
						&Configuration,
					);

					return Err(format!("{Why} ({})", Row.ID));
				},
			}
		}
	}

	Ok(())
}

use std::path::Path;
