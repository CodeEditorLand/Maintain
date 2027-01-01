//! # CLI::Run::Generate::FactKeys: derive or check the fact-derived key tables
//!
//! ## Contract
//!
//! - `Fn(Check) -> Type<()>`: the `FactKeys` verb over the catalog row
//!   `Maintain.FactKeys` on `Catalog::Shared_Machine()`. With `--Check`,
//!   `Catalog::Check_One` compares a fresh derivation with the committed
//!   `Keys.rs` and certificate and writes nothing (refuse when stale);
//!   otherwise `Catalog::Emit_One` writes changed artifacts atomically and
//!   reports the changed count.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the derivation lives in
//!   `DeriveFactKeys::FactKeys` and the catalog row is the single handler seam
//!   (the generic `Maintain Derivations Emit|Check --Only Maintain.FactKeys`
//!   reaches the same row). The per-file
//!   `DeriveFactKeys::FactKeys::{Write,Check}` helpers remain the
//!   library/validator seam and are not called here.

/// Derive or check the fact-derived key tables.
pub fn Fn(Check: bool) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Machine = crate::Derivation::Catalog::Shared_Machine();

	let ID =
		<::DeriveFactKeys::FactKeys::Domain::Domain as Hosted::Derivation::Domain>::ID;

	let Missing = || {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(format!(
			"derivation `{ID}` is not registered"
		))
	};

	if Check {
		// Read-only check: verify facts, never regenerate inside `--Check`.
		::Facts::Ensure::Check(&LandRoot)
			.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

		// Keep the shared machine's facts prelude read-only for the whole
		// check: a fact change between the ensure above and the derivation
		// must refuse instead of auto-regenerating during `--Check`.
		let _Read_Only = ::Facts::Read_Only::Enter();

		let Stale =
			crate::Derivation::Catalog::Check_One(ID, Machine, &LandRoot)
				.ok_or_else(Missing)?
				.map_err(|Why| {
					::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
						Why.to_string(),
					)
				})?;

		if !Stale.is_empty() {
			let Names: Vec<String> = Stale
				.iter()
				.map(|Each| {
					std::path::Path::new(Each)
						.strip_prefix(&LandRoot)
						.map(|Rel| Rel.display().to_string())
						.unwrap_or_else(|_| Each.clone())
				})
				.collect();

			return Err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
					format!(
						"stale: {} generated key artifact(s) differ: {}; run `Maintain FactKeys`",
						Names.len(),
						Names.join(", ")
					),
				),
			);
		}

		println!("fact keys: current");

		return Ok(());
	}

	// A plain generator run refreshes stale facts through the existing Rest
	// generator before deriving.
	::Facts::Ensure::Auto(&LandRoot)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	let Emitted = crate::Derivation::Catalog::Emit_One(ID, Machine, &LandRoot)
		.ok_or_else(Missing)?
		.map_err(|Why| {
			::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
				Why.to_string(),
			)
		})?;

	let Changed = Emitted.iter().filter(|Each| Each.Changed).count();

	println!("fact keys: {Changed} artifact(s) changed");

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
