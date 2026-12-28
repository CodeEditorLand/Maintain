//! # Codegen::Generator::Services::Registry::Rows: project bag keys to typed rows
//!
//! ## Contract
//!
//! - `Fn(Manifest:&Manifest) -> Result<Vec<Row>, String>`: project every
//!   `CelServicesProbe` bag key to one unique PascalCase Rust identifier and
//!   the fact identity recorded on its manifest row.
//! - Refuses a missing or duplicate bag key, a key that is not a Rust
//!   identifier and an identifier that collides after the `Alias` suffix rule.
//!
//! ## Limits
//!
//! - Does not resolve facts; `Check::Validate::Fn` owns fact resolution.

/// Project every `CelServicesProbe` bag key to one typed registry row.
///
/// # Errors
///
/// Returns a message naming the first missing, duplicate or invalid bag key.
pub fn Fn(Manifest:&Manifest) -> Result<Vec<Row>, String> {

	let Bag = Manifest
		.Interfaces
		.iter()
		.find(|Each| Each.Kind == "Bag")
		.ok_or_else(|| "services manifest has no Bag row".to_string())?;

	let mut Keys:BTreeSet<&str> = BTreeSet::new();

	let mut Used:BTreeSet<String> = BTreeSet::new();

	let mut Rows:Vec<Row> = Vec::new();

	for Key in &Bag.BagKeys {
		if !Keys.insert(Key.Name.as_str()) {
			return Err(format!(
				"bag key {} appears more than once in {}",

				Key.Name, Bag.Name
			));
		}

		let Base = IdentifierFor(&Key.Name)?;

		let mut Identifier = Base.clone();

		let mut Suffix = 0usize;

		while Used.contains(&Identifier) {
			Suffix += 1;

			Identifier = match Suffix {
				1 => format!("{Base}Alias"),

				Other => format!("{Base}Alias{Other}"),
			};
		}

		Used.insert(Identifier.clone());

		let (ServiceID, Symbol, Module) = match &Key.Fact {
			Some(Fact) => {
				(Fact.ID.clone(), Fact.Symbol.clone(), Fact.Module.clone())
			},

			None => (String::new(), String::new(), String::new()),
		};

		Rows.push(Row {
			Key:Key.Name.clone(),
			Identifier,
			ServiceID,
			Symbol,
			Module,
		});
	}

	if Rows.is_empty() {
		return Err(format!("bag {} has no keys to register", Bag.Name));
	}

	Ok(Rows)
}

/// Turn one bag key into a Rust enum variant name.
fn IdentifierFor(Key:&str) -> Result<String, String> {

	let mut Chars = Key.chars();

	let First = Chars.next().ok_or_else(|| "bag key is empty".to_string())?;

	let mut Name = String::new();

	Name.push(First.to_ascii_uppercase());

	Name.push_str(Chars.as_str());

	let Valid =
		Name.chars().all(|Each| Each.is_ascii_alphanumeric() || Each == '_');

	if !Valid || Name == "Self" {
		return Err(format!("bag key `{Key}` is not a Rust identifier"));
	}

	Ok(Name)
}

use std::collections::BTreeSet;

use super::Row::Struct as Row;

use crate::Codegen::Generator::Services::Record::Manifest::Struct as Manifest;
