//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Parse::WireOwnerMap: decode the generated WIRE_OWNERS table
//!
//! ## Contract
//!
//! - `Fn(LandRoot) -> BTreeMap<String, (String, String)>`: decodes the
//!   `WIRE_OWNERS` table from `HandlerRegistry.rs` into `wire -> (class,
//!   detail)` rows; an unreadable or malformed table yields an empty map.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Parse`; the
//!   parent module owns the shared contract.

/// Decode the generated `WIRE_OWNERS` table from `HandlerRegistry.rs` into
/// `wire -> (class, detail)`.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	LandRoot: &Path,
) -> std::collections::BTreeMap<String, (String, String)> {
	let mut Out: std::collections::BTreeMap<String, (String, String)> =
		std::collections::BTreeMap::new();

	let Path = LandRoot.join(
		"Element/Mountain/Configuration/Source/IPC/Generated/HandlerRegistry.rs",
	);

	let Ok(Text) = std::fs::read_to_string(&Path) else {
		return Out;
	};

	let Ok(File) = syn::parse_file(&Text) else {
		return Out;
	};

	let mut Strings: Vec<String> = Vec::new();

	let mut Wires: Vec<u16> = Vec::new();

	let mut Classes: Vec<u16> = Vec::new();

	let mut Details: Vec<u16> = Vec::new();

	for Item in &File.items {
		let syn::Item::Const(Constant) = Item else {
			continue;
		};

		let Name = Constant.ident.to_string();

		let Expr = match &*Constant.expr {
			syn::Expr::Reference(Each) => &*Each.expr,

			Each => Each,
		};

		let syn::Expr::Array(Array) = Expr else {
			continue;
		};

		match Name.as_str() {
			"WIRE_OWNER_STRINGS" => {
				for Each in &Array.elems {
					if let syn::Expr::Lit(Literal) = Each {
						if let syn::Lit::Str(Value) = &Literal.lit {
							Strings.push(Value.value());
						}
					}
				}
			},

			"WIRE_OWNER_WIRE" | "WIRE_OWNER_CLASS" | "WIRE_OWNER_DETAIL" => {
				let mut Values: Vec<u16> = Vec::new();

				for Each in &Array.elems {
					if let syn::Expr::Lit(Literal) = Each {
						if let syn::Lit::Int(Value) = &Literal.lit {
							if let Ok(Index) = Value.base10_parse::<u16>() {
								Values.push(Index);
							}
						}
					}
				}

				match Name.as_str() {
					"WIRE_OWNER_WIRE" => Wires = Values,

					"WIRE_OWNER_CLASS" => Classes = Values,

					_ => Details = Values,
				}
			},

			_ => {},
		}
	}

	for Index in 0..Wires.len() {
		let Some(Wire) = Strings.get(Wires[Index] as usize) else {
			continue;
		};

		let Class = Classes
			.get(Index)
			.and_then(|At| Strings.get(*At as usize))
			.cloned()
			.unwrap_or_default();

		let Detail = Details
			.get(Index)
			.and_then(|At| Strings.get(*At as usize))
			.cloned()
			.unwrap_or_default();

		Out.insert(Wire.clone(), (Class, Detail));
	}

	Out
}

use std::path::Path;
