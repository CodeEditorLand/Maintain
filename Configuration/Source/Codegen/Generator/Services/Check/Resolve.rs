//! # Codegen::Generator::Services::Check::Resolve: resolve a fact reference to its fact row
//!
//! ## Contract
//!
//! - `Fn(Fact:&FactRef, Services:&[Store::Contract::Service::Type],
//!   Schemas:&[Store::Contract::Schema::Type]) -> Result<(), String>`: check
//!   that a fact reference resolves to the committed fact row by ID, module,
//!   line and `SourceSHA256`.
//!
//! ## Limits
//!
//! - Refuses an unknown fact table and a service symbol or schema name that
//!   differs from the manifest.

/// Check that a fact reference resolves to the committed fact row by ID,
/// module, line and `SourceSHA256`.
pub fn Fn(
	Fact:&FactRef,

	Services:&[Store::Contract::Service::Type],

	Schemas:&[Store::Contract::Schema::Type],
) -> Result<(), String> {

	match Fact.Table.as_str() {
		"services" => {
			let Row = Services
				.iter()
				.find(|Each| Each.ID == Fact.ID && Each.Symbol == Fact.Symbol)
				.ok_or_else(|| {
					match Services.iter().find(|Each| Each.ID == Fact.ID) {
						Some(Other) => {
							format!(
								"service {} symbol `{}` differs from manifest `{}`",

								Fact.ID, Other.Symbol, Fact.Symbol
							)
						},

						None => {
							format!(
								"service {} is absent from the fact tree",

								Fact.ID
							)
						},
					}
				})?;

			super::Evidence::Fn(
				&Fact.ID,

				&Fact.Module,

				Fact.Line,

				&Fact.SourceSHA256,

				&Row.Module,

				Row.Line,

				Row.SourceSHA256.as_deref(),
			)
		},

		"schemas" => {
			let Row = Schemas
				.iter()
				.find(|Each| Each.ID == Fact.ID)
				.ok_or_else(|| {
					format!("schema {} is absent from the fact tree", Fact.ID)
				})?;

			if !Fact.Symbol.is_empty() && Row.Name != Fact.Symbol {
				return Err(format!(
					"schema {} name `{}` differs from manifest `{}`",

					Fact.ID, Row.Name, Fact.Symbol
				));
			}

			super::Evidence::Fn(
				&Fact.ID,

				&Fact.Module,

				Fact.Line,

				&Fact.SourceSHA256,

				&Row.Module,

				Row.Line,

				Row.SourceSHA256.as_deref(),
			)
		},

		Other => Err(format!("unknown fact table `{Other}` for {}", Fact.ID)),
	}
}

use crate::Codegen::Generator::Services::Record::FactRef::Struct as FactRef;
