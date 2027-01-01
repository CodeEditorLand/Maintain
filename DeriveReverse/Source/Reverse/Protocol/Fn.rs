//! # DeriveReverse::Reverse::Protocol::Fn: Build the ext-host protocol index from the Rest fact rows.
//!
//! ## Contract
//!
//! - `Fn`: Build the ext-host protocol index from the Rest fact rows. `Members`
//!   records each ExtHost proxy ID and, when absent, the
//!   interface-minus-`Shape` alias so authored RouteBindings shapes resolve the
//!   same protocol signatures.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Protocol`; the parent module owns the
//!   shared contract.

/// Build the ext-host protocol index from the Rest fact rows.
///
/// # Errors
///
/// Returns `Err` when a proxy names an interface absent from the schema rows.
pub fn Fn(
	Proxies: &[Store::Contract::Proxy::Type],

	Schemas: &[Store::Contract::Schema::Type],
) -> Result<ReverseProtocolRow, Vec<String>> {
	let mut Interfaces: BBTreeMap<&str, &Store::Contract::Schema::Type> =
		BBTreeMap::new();

	for Each in Schemas {
		if Each.Kind == "interface" {
			Interfaces.insert(Each.Name.as_str(), Each);
		}
	}

	let mut Out = ReverseProtocolRow {
		Shapes: BBTreeSet::new(),

		Members: BBTreeMap::new(),

		Owners: BBTreeMap::new(),

		MainThread: BBTreeSet::new(),
	};

	let mut Errors: Vec<String> = Vec::new();

	for Each in Proxies {
		let Interface = match Interfaces.get(Each.Interface.as_str()) {
			Some(Value) => *Value,

			None => {
				Errors.push(format!(
					"proxy `{}` names interface `{}` absent from the Store::Contract::Schema rows",

					Each.ID, Each.Interface
				));

				continue;
			},
		};

		if Each.ID.starts_with("ExtHost") {
			Out.Shapes.insert(Each.ID.clone());

			let Alias = Each.Interface.replace("Shape", "");

			Out.Shapes.insert(Alias.clone());

			let mut Members: BBTreeMap<String, String> = BBTreeMap::new();

			for Member in &Interface.Members {
				if Member.Kind != "method" {
					continue;
				}

				Members.insert(Member.Name.clone(), Member.Signature.clone());

				Out.Owners
					.entry(Member.Name.clone())
					.or_default()
					.push(Each.ID.clone());
			}

			if Alias != Each.ID && !Out.Members.contains_key(&Alias) {
				Out.Members.insert(Alias, Members.clone());
			}

			Out.Members.insert(Each.ID.clone(), Members);
		} else if Each.ID.starts_with("MainThread") {
			for Member in &Interface.Members {
				if Member.Kind == "method" {
					Out.MainThread.insert(Member.Name.clone());
				}
			}
		}
	}

	for Owners in Out.Owners.values_mut() {
		Owners.sort();

		Owners.dedup();
	}

	if Errors.is_empty() { Ok(Out) } else { Err(Errors) }
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Reverse::Protocol::Struct::ReverseProtocolRow;
