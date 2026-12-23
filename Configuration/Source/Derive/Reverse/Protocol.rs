//! # Derive::Reverse::Protocol: the ext-host protocol index for reverse targets
//!
//! ## Contract
//!
//! - `Fn(Proxies:&[Store::Proxy::Type], Schemas:&[Store::Schema::Type]) ->
//!   Result<Struct, Vec<String>>`: read the Rest `proxies.json` and
//!   `schemas.json` rows into an index of the `ExtHost*` proxy shapes, their
//!   `ExtHost*Shape` interface methods and signatures, the method owners
//!   (method name to the proxy IDs that declare it), the known shape names
//!   (proxy ID and interface name with `Shape` removed) and the
//!   `MainThread*Shape` method names.
//! - `MUST` refuse a proxy row whose named interface is absent from
//!   `schemas.json` as `Err(Vec<String>)` (mechanism: interface lookup).
//! - `MUST` collect both `ExtHost*Shape` and `MainThread*Shape` methods:
//!   `ExtHost*` proxies are the reverse targets and `MainThread*` shapes are
//!   recorded separately so a reverse target is never confused with a
//!   main-thread callback (mechanism: `Members` vs `MainThread`).
//!
//! ## Limits
//!
//! - Reads declarations only; it does not resolve call sites, overloads or
//!   inherited members. A method declared only on an extended interface is
//!   absent, which is why the authored `RouteBindings` and
//!   `RouteKindOverrides` tables exist.
//! - Does not parse TypeScript; the Rest fact rows already carry the
//!   interface member names and signature text.
//!
//! Because: the reverse targets must come from the protocol declarations rather
//! than from the hand tables the generator replaces.

use std::collections::{BTreeMap, BTreeSet};

/// One `ExtHost*` proxy shape and the methods its interface declares.
pub struct Struct {
	/// Every known ext-host shape name: proxy IDs plus interface names with
	/// `Shape` removed.
	pub Shapes:BTreeSet<String>,

	/// Proxy ID to its declared method names and signatures.
	pub Members:BTreeMap<String, BTreeMap<String, String>>,

	/// Method name to every `ExtHost*` proxy ID that declares it.
	pub Owners:BTreeMap<String, Vec<String>>,

	/// Every `MainThread*Shape` method name, recorded as the opposite
	/// direction of the protocol.
	pub MainThread:BTreeSet<String>,
}

/// Build the ext-host protocol index from the Rest fact rows.
///
/// # Errors
///
/// Returns `Err` when a proxy names an interface absent from the schema rows.
pub fn Fn(
	Proxies:&[Store::Proxy::Type],

	Schemas:&[Store::Schema::Type],
) -> Result<Struct, Vec<String>> {
	let mut Interfaces:BTreeMap<&str, &Store::Schema::Type> = BTreeMap::new();

	for Each in Schemas {
		if Each.Kind == "interface" {
			Interfaces.insert(Each.Name.as_str(), Each);
		}
	}

	let mut Out = Struct {
		Shapes:BTreeSet::new(),

		Members:BTreeMap::new(),

		Owners:BTreeMap::new(),

		MainThread:BTreeSet::new(),
	};

	let mut Errors:Vec<String> = Vec::new();

	for Each in Proxies {
		let Interface = match Interfaces.get(Each.Interface.as_str()) {
			Some(Value) => *Value,

			None => {
				Errors.push(format!(
					"proxy `{}` names interface `{}` absent from schemas.json",
					Each.ID, Each.Interface
				));

				continue;
			},
		};

		if Each.ID.starts_with("ExtHost") {
			Out.Shapes.insert(Each.ID.clone());

			Out.Shapes.insert(Each.Interface.replace("Shape", ""));

			let mut Members:BTreeMap<String, String> = BTreeMap::new();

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

	if Errors.is_empty() {
		Ok(Out)
	} else {
		Err(Errors)
	}
}
