//! # Derive::Handler::Extract::Record::WireTable: Read the vocabulary constant names and the channel variant names into a
//!
//! ## Contract
//!
//! - `Fn`: Read the vocabulary constant names and the channel variant names into a
//!
//! ## Limits
//!
//! - One leaf of `Derive::Handler::Extract::Record`; the parent module owns the shared contract.

use std::collections::{HashMap, HashSet};

use crate::Derive::Handler::Override;
use crate::Derive::Handler::Project::Handler;
use crate::Derive::Handler::Project::Wire;

use crate::Derive::Handler::Extract::Record::Wires::Struct as Wires;

use crate::Derive::Handler::Extract::Read::Normalise::Fn as Normalise;

/// Read the vocabulary constant names and the channel variant names into a
/// wire table.
///
/// The vocabulary source is read as Rust and only the `pub const` string
/// literals under `mod IPC` are taken; the channel source is read through
/// `Derive::Channel::Extract` so the `Variant => "wire"` table keeps one
/// owner. An unparseable source yields an empty table rather than an error;
/// `Join` then refuses an ARRT module that `Override` does not pin.
pub fn Fn(Vocabulary:&str, Channel:&str) -> Wires {
	let mut Map:HashMap<String, String> = HashMap::new();

	let mut Clashes:HashSet<String> = HashSet::new();

	let mut Add = |Name:&str, Wire:&str| {
		let Key = Normalise(Name);

		if Key.is_empty() || Clashes.contains(&Key) {
			return;
		}

		match Map.get(&Key) {
			Some(Existing) if Existing != Wire => {
				Map.remove(&Key);

				Clashes.insert(Key);
			},

			Some(_) => {},

			None => {
				Map.insert(Key, Wire.to_string());
			},
		}
	};

	if let Ok(Source) = syn::parse_file(Vocabulary) {
		for Item in &Source.items {
			if let syn::Item::Mod(Module) = Item {
				if !Module.ident.eq("IPC") {
					continue;
				}

				if let Some((_, Items)) = &Module.content {
					for Each in Items {
						if let syn::Item::Const(Constant) = Each {
							if let syn::Expr::Lit(Literal) = &*Constant.expr {
								if let syn::Lit::Str(Value) = &Literal.lit {
									Add(
										&Constant.ident.to_string(),
										&Value.value(),
									);
								}
							}
						}
					}
				}
			}
		}
	}

	if let Ok(Events) = crate::Derive::Channel::Extract::Fn::Fn(
		Channel,
		"Channel.rs",
		"DefineChannels",
	) {
		for Event in Events {
			Add(&Event.Variant, &Event.Wire);
		}
	}

	Wires { Map }
}
