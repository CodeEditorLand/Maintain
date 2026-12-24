//! # Codegen::Generator::Services::Check::Validate: validate the manifest against the fact rows
//!
//! ## Contract
//!
//! - `Fn(Manifest:&Manifest, Services:&[Store::Contract::Service::Type],
//!   Schemas:&[Store::Contract::Schema::Type]) -> Result<(), String>`: every
//!   interface/bag row names one unique row; every fact reference resolves by
//!   ID, module, line and `SourceSha256`; every non-empty `FactMember` exists
//!   in its upstream schema; no interface or bag key repeats.
//! - `MUST` refuse a manifest row whose fact does not resolve to the committed
//!   fact tree (mechanism: `Resolve` over `Build::Contract::Fact::Read::Fn` rows).
//! - Refuses an unreadable manifest, an unresolved fact, an absent fact member
//!   or a duplicate name as a message naming the first refusal.
//!
//! ## Limits
//!
//! - Does not check the rendered declarations type-check against the upstream
//!   interfaces; `FactMember` records the member name and
//!   `Gate::Check::Surface::Services_Parity::Fn` checks it exists in the schema row.

/// Validate the manifest against the fact rows.
///
/// # Errors
///
/// Returns a message naming the first unresolved fact, absent fact member,
/// duplicate interface or duplicate bag key.
pub fn Fn(
	Manifest:&Manifest,

	Services:&[Store::Contract::Service::Type],

	Schemas:&[Store::Contract::Schema::Type],
) -> Result<(), String> {
	if Manifest.Source != Target {
		return Err(format!(
			"manifest source `{}` differs from target {Target}",
			Manifest.Source
		));
	}

	let mut Names:BTreeMap<&str, usize> = BTreeMap::new();

	let mut Bags = 0usize;

	for Row in &Manifest.Interfaces {
		*Names.entry(Row.Name.as_str()).or_default() += 1;

		match Row.Kind.as_str() {
			"Bag" => {
				Bags += 1;

				if let Some(Fact) = &Row.Fact {
					super::Resolve::Fn(
						Fact, Services, Schemas,
					)
					.map_err(|Why| format!("bag {}: {Why}", Row.Name))?;
				}

				if Row.BagKeys.is_empty() {
					return Err(format!("bag {} has no keys", Row.Name));
				}

				let mut Keys:BTreeMap<&str, usize> = BTreeMap::new();

				for Key in &Row.BagKeys {
					*Keys.entry(Key.Name.as_str()).or_default() += 1;

					if let Some(Fact) = &Key.Fact {
						super::Resolve::Fn(
							Fact, Services, Schemas,
						)
						.map_err(|Why| {
							format!("bag key {}: {Why}", Key.Name)
						})?;

						if let Some(Member) = &Key.FactMember {
							if Fact.Table == "schemas" {
								let Schema = super::SchemaFor::Fn(Fact, Schemas)?;

								super::MemberExists::Fn(
									Schema,
									Member,
									&format!("bag key {}", Key.Name),
								)?;
							}
						}
					} else if Key.FactMember.is_some() {
						return Err(format!(
							"bag key {} names a fact member without a fact row",
							Key.Name
						));
					}
				}

				for (Name, Count) in &Keys {
					if *Count != 1 {
						return Err(format!(
							"bag key {Name} appears {Count} times in {}",
							Row.Name
						));
					}
				}
			},

			"Interface" => {
				let Fact = Row.Fact.as_ref().ok_or_else(|| {
					format!("interface {} has no fact row", Row.Name)
				})?;

				super::Resolve::Fn(Fact, Services, Schemas)
					.map_err(|Why| format!("interface {}: {Why}", Row.Name))?;

				let Schema = super::SchemaFor::Fn(Fact, Schemas)
				.map_err(|Why| format!("interface {}: {Why}", Row.Name))?;

				for Member in &Row.Members {
					if let Some(Name) = &Member.FactMember {
						super::MemberExists::Fn(
							Schema,
							Name,
							&format!("interface {}", Row.Name),
						)?;
					}
				}
			},

			"Derived" => {
				if Row.Fact.is_some() {
					return Err(format!(
						"derived row {} must use Derived::From, not Fact",
						Row.Name
					));
				}

				let Derived = Row.Derived.as_ref().ok_or_else(|| {
					format!("derived row {} has no derivation", Row.Name)
				})?;

				if Derived.From.is_empty() {
					return Err(format!(
						"derived row {} names no source fact",
						Row.Name
					));
				}

				let mut Schema = None;

				for Fact in &Derived.From {
					super::Resolve::Fn(Fact, Services, Schemas)
					.map_err(|Why| {
						format!("derived row {}: {Why}", Row.Name)
					})?;

					if Schema.is_none() && Fact.Table == "schemas" {
						Schema = Some(super::SchemaFor::Fn(Fact, Schemas)?);
					}
				}

				for Member in &Row.Members {
					if let Some(Name) = &Member.FactMember {
						let Schema = Schema.ok_or_else(|| {
							format!(
								"derived row {} names fact member `{Name}` without a schema source",
								Row.Name
							)
						})?;

						super::MemberExists::Fn(
							Schema,
							Name,
							&format!("derived row {}", Row.Name),
						)?;
					}
				}
			},

			Other => {
				return Err(format!(
					"row {} has unknown kind `{Other}`",
					Row.Name
				));
			},
		}
	}

	for (Name, Count) in &Names {
		if *Count != 1 {
			return Err(format!(
				"interface {Name} appears {Count} times in the manifest"
			));
		}
	}

	if Bags != 1 {
		return Err(format!(
			"manifest has {Bags} bag rows, expected exactly 1"
		));
	}

	Ok(())
}

use std::collections::BTreeMap;

use crate::Codegen::Generator::Services::Record::Manifest::Struct as Manifest;

use super::super::Constants::Target::Const as Target;
