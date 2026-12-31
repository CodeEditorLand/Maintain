//! # Gate::Generation::At::Generation_Splice_Check_At: The generation splice check at an explicit root: manual code-text splicing
//!
//! ## Contract
//!
//! - `Fn(LandRoot)` / `Check(LandRoot, Ledger)`: manual code-text splicing
//!   (`format!`, `.push_str(`, `.replace(`, `.find(`) is allowlisted only for
//!   sources named in the ledger's `SpliceAllow`, every allowlist entry must
//!   name a registered generator source, and every other source is refused.
//! - Allowlisted sources are never read: their result is always a pass. Every
//!   non-allowlisted generator source is checked through `Outcome_Cache`
//!   (shared `maintain-gate` verification ledger, slot
//!   `GenerationSpliceCheck/<source path>`): content SHA-256 + pattern/allowlist
//!   schema form the identity, a hit skips reading and scanning the source, only
//!   clean sources are recorded and a failing recheck evicts any stale pass
//!   marker. `LAND_GATE_OUTCOME_RECHECK=1` forces a recheck and
//!   `LAND_REACTOR_BUILD=0` disables the cache.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::At`; the parent module owns the shared
//!   contract.

const Check:&str = "GenerationSpliceCheck";

const Owner:&str =
	"Element/Maintain/Configuration/Source/Gate/Generation/At/Generation_Splice_Check_At.rs";

const Schema:&str = "land.generation-splice/1";

const Pattern_Schema:&str = "land.generation-splice-patterns/1";

fn Generator() -> String { format!("Maintain.Gate.GenerationSpliceCheck@{Schema}") }

/// The generation splice check at an explicit root: manual code-text splicing
/// (`format!`, `.push_str(`, `.replace(`, `.find(`) is allowlisted only for
/// sources named in the ledger's `SpliceAllow`, every allowlist entry must
/// name a registered generator source, and every other source is refused.
pub fn Fn(LandRoot:&Path) -> Result<(), String> {
	Check(LandRoot, &crate::Registry::Ledger::Fn())
}

/// The generation splice check over an explicit ledger view.
pub fn Check(
	LandRoot:&Path,

	Ledger:&crate::Registry::Ledger::RegistryLedgerRow,
) -> Result<(), String> {
	const Patterns:[&str; 4] =
		["format!(", ".push_str(", ".replace(", ".find("];

	for Allowed in &Ledger.SpliceAllow {
		if !Ledger.Generators.iter().any(|Each| &Each.Source == Allowed) {
			return Err(format!(
				"generation splice allowlist entry `{Allowed}` names no \
				 registered generator source"
			));
		}
	}

	for Row in &Ledger.Generators {
		if Row.Status == "Retired" {
			continue;
		}

		if Ledger.SpliceAllow.iter().any(|Each| Each == &Row.Source) {
			continue;
		}

		let At = LandRoot.join(&Row.Source);

		let Ok(Digest) = Hosted::Digest::File::Fn(&At) else {
			continue;
		};

		let Configuration = [
			("check", Check),
			("patterns", Pattern_Schema),
			("allowlisted", "false"),
		];

		if let Ok(Probe) = super::Outcome_Cache::Probe(
			LandRoot,

			Check,

			&Row.Source,

			&Digest,

			Owner,

			&Generator(),

			&Configuration,
		)
		{
			if Probe.Is_Hit() {
				continue;
			}
		}

		let Ok(Text) = Hosted::Scan::File::Text(&At) else {
			continue;
		};

		let Mutated:Vec<&str> = Patterns
			.iter()
			.copied()
			.filter(|Pattern| Text.contains(*Pattern))
			.collect();

		if Mutated.is_empty() {
			let _ = super::Outcome_Cache::Record(
				LandRoot,

				Check,

				&Row.Source,

				&Digest,

				Owner,

				&Generator(),

				&Configuration,
			);

			continue;
		}

		let _ = super::Outcome_Cache::Invalidate(
			LandRoot,

			Check,

			&Row.Source,

			&Digest,

			Owner,

			&Generator(),

			&Configuration,
		);

		return Err(format!(
			"generation source `{}` ({}) splices code text with {}; only \
			 explicitly allowlisted sources may splice",
			Row.Source,
			Row.ID,
			Mutated.join(", ")
		));
	}

	Ok(())
}

use std::path::Path;
