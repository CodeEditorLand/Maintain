//! # Build::Transaction::Mountain::Fact::MainThreadOwnership::Fn: render the generated MainThread ownership lookup
//!
//! ## Contract
//!
//! - `Fn(At:&Path) -> Result<String, String>`: render
//!   `Configuration/Generated/Rest/MainThreadOwnership.rs` from the typed
//!   `Store::Derived::MainThreadProtocol` rows of `At`
//!   (`Target/Knowledge.redb`) as `quote!` tokens printed through
//!   `Hosted::Code::Pretty`.
//! - `MUST` key every row by `Shape.Method`, `$method`, bare raw-contract name
//!   and wire name; a key that maps to two different ownership contracts is
//!   omitted so ambiguous bare names never silently choose a shape.
//! - `MUST` refuse a missing derived kind or a row without explicit `RawRelay`,
//!   `MountainForward`, `Guard` or `Origin`.
//! - `MUST NOT` splice the Rust text by hand: every item is a token tree built
//!   with `quote!` and formatted by `prettyplease`.
//!
//! ## Limits
//!
//! - Does not write the file; `EmitMainThreadOwnership` owns the path and
//!   write.

/// Render the generated ownership lookup from the typed derived rows.
///
/// # Errors
///
/// Returns a message naming the store or row when the derived rows cannot be
/// read or lack explicit ownership fields.
pub fn Fn(At:&Path) -> Result<String, String> {

	let Derived = Store::Derived::Read::Fn(
		At,

		Store::Derived::Kind::Enum::MainThreadProtocol,
	)
	.map_err(|Each| format!("{}: {Each}", At.display()))?;

	if Derived.is_empty() {
		return Err(format!(
			"{}: no derived MainThreadProtocol rows; run Maintain Codegen MainThreadProtocol first",

			At.display()
		));
	}

	let mut Aliases:BTreeMap<String, (String, bool, bool, String)> =
		BTreeMap::new();

	let mut Ambiguous:BTreeSet<String> = BTreeSet::new();

	for Each in &Derived {
		let Shape = Text(Each, "Shape").ok_or_else(|| {
			format!("derived MainThreadProtocol row {} lacks Shape", Each.Key)
		})?;

		let Method = Text(Each, "Method").ok_or_else(|| {
			format!("derived MainThreadProtocol row {} lacks Method", Each.Key)
		})?;

		let Wire = Text(Each, "Wire").ok_or_else(|| {
			format!("derived MainThreadProtocol row {} lacks Wire", Each.Key)
		})?;

		let Owner = Text(Each, "Owner").ok_or_else(|| {
			format!("derived MainThreadProtocol row {} lacks Owner", Each.Key)
		})?;

		let SideEffect = Text(Each, "SideEffect").ok_or_else(|| {
			format!(
				"derived MainThreadProtocol row {} lacks SideEffect",

				Each.Key
			)
		})?;

		let Origin = Text(Each, "Origin").ok_or_else(|| {
			format!(
				"derived MainThreadProtocol row {} lacks explicit Origin",

				Each.Key
			)
		})?;

		let _Guard = Text(Each, "Guard").ok_or_else(|| {
			format!(
				"derived MainThreadProtocol row {} lacks explicit Guard",

				Each.Key
			)
		})?;

		let RawRelay = Flag(Each, "RawRelay").ok_or_else(|| {
			format!(
				"derived MainThreadProtocol row {} lacks explicit RawRelay",

				Each.Key
			)
		})?;

		let MountainForward =
			Flag(Each, "MountainForward").ok_or_else(|| {
				format!(
					"derived MainThreadProtocol row {} lacks explicit MountainForward",

					Each.Key
				)
			})?;

		if Shape.is_empty()

			|| Method.is_empty()

			|| Wire.is_empty()

			|| Owner.is_empty()

			|| SideEffect.is_empty()

			|| Origin.is_empty()

		{
			return Err(format!(
				"derived MainThreadProtocol row {} has an empty Shape, Method, Wire, Owner, SideEffect or Origin",

				Each.Key
			));
		}

		let Value = (Owner, RawRelay, MountainForward, SideEffect);

		Insert_Alias(
			&mut Aliases,

			&mut Ambiguous,

			format!("{Shape}.{Method}"),

			&Value,
		);

		Insert_Alias(&mut Aliases, &mut Ambiguous, Method.clone(), &Value);

		Insert_Alias(
			&mut Aliases,

			&mut Ambiguous,

			Method.strip_prefix('$').unwrap_or(&Method).to_string(),

			&Value,
		);

		Insert_Alias(&mut Aliases, &mut Ambiguous, Wire, &Value);
	}

	for Key in &Ambiguous {
		Aliases.remove(Key);
	}

	let Rows:Vec<(&str, &str, bool, bool, &str)> = Aliases
		.iter()
		.map(|(Key, (Owner, RawRelay, MountainForward, SideEffect))| {
			(
				Key.as_str(),

				Owner.as_str(),

				*RawRelay,
				*MountainForward,
				SideEffect.as_str(),
			)
		})
		.collect();

	let RowTokens:Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			let (Key, Owner, RawRelay, MountainForward, SideEffect) = *Row;

			quote! { (#Key, #Owner, #RawRelay, #MountainForward, #SideEffect) }
		})
		.collect();

	Ok(Hosted::Code::Pretty::Fn(
		quote! {
			/// Every ownership lookup row: `(key, owner, raw_relay,
			/// mountain_forward, side_effect)` sorted by key.
			pub const Rows: &[(&str, &str, bool, bool, &str)] = &[#(#RowTokens),*];

			/// Look up the generated MainThread ownership contract by wire
			/// method (`Shape.Method`, `$method`, bare method or wire name).
			pub fn Row(Method: &str) -> Option<(&'static str, bool, bool, &'static str)> {
				Rows
					.binary_search_by(|Each| Each.0.cmp(Method))
					.ok()
					.map(|Index| (Rows[Index].1, Rows[Index].2, Rows[Index].3, Rows[Index].4))
			}
		},

		"// MainThread ownership rows derived by Maintain Build Mountain from the\n\
		 // typed Store::Derived::MainThreadProtocol rows.\n// Do not edit by hand.\n",
	))
}

fn Insert_Alias(
	Aliases:&mut BTreeMap<String, (String, bool, bool, String)>,

	Ambiguous:&mut BTreeSet<String>,

	Key:String,

	Value:&(String, bool, bool, String),
) {

	if Key.is_empty() {
		return;
	}

	match Aliases.get(&Key) {
		Some(Existing) if Existing != Value => {
			Ambiguous.insert(Key);
		},

		Some(_) => {},

		None => {
			Aliases.insert(Key, Value.clone());
		},
	}
}

fn Text(Row:&Store::Derived::Row::Type, Name:&str) -> Option<String> {

	Row.Values.iter().find(|Each| Each.Name == Name).and_then(|Each| {
		match &Each.Value {
			Store::Derived::Value::Enum::Text(Value) => Some(Value.clone()),

			_ => None,
		}
	})
}

fn Flag(Row:&Store::Derived::Row::Type, Name:&str) -> Option<bool> {

	Row.Values.iter().find(|Each| Each.Name == Name).and_then(|Each| {
		match &Each.Value {
			Store::Derived::Value::Enum::Flag(Value) => Some(*Value),

			_ => None,
		}
	})
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

use proc_macro2::TokenStream;

use quote::quote;
