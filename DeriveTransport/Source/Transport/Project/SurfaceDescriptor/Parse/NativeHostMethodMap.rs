//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Parse::NativeHostMethodMap: decode the generated NATIVE_HOST_METHODS table
//!
//! ## Contract
//!
//! - `Fn(LandRoot) -> Vec<(String, String, String, String)>`: decodes the
//!   `NATIVE_HOST_METHODS` table from `HandlerRegistry.rs` into `(wire, method,
//!   class, detail)` rows; an unreadable or malformed table yields no rows.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Parse`; the
//!   parent module owns the shared contract.

/// Decode the generated `NATIVE_HOST_METHODS` table from `HandlerRegistry.rs`
/// into `(wire, method, class, detail)` rows.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	LandRoot: &Path,
) -> Vec<(String, String, String, String)> {
	let mut Out: Vec<(String, String, String, String)> = Vec::new();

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

	let mut Methods: Vec<u16> = Vec::new();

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
			"NATIVE_HOST_STRINGS" => {
				for Each in &Array.elems {
					if let syn::Expr::Lit(Literal) = Each {
						if let syn::Lit::Str(Value) = &Literal.lit {
							Strings.push(Value.value());
						}
					}
				}
			},

			"NATIVE_HOST_WIRE" | "NATIVE_HOST_METHOD" | "NATIVE_HOST_CLASS"
			| "NATIVE_HOST_DETAIL" => {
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
					"NATIVE_HOST_WIRE" => Wires = Values,

					"NATIVE_HOST_METHOD" => Methods = Values,

					"NATIVE_HOST_CLASS" => Classes = Values,

					_ => Details = Values,
				}
			},

			_ => {},
		}
	}

	let Read = |Column: &Vec<u16>, Index: usize| -> String {
		Column
			.get(Index)
			.and_then(|At| Strings.get(*At as usize))
			.cloned()
			.unwrap_or_default()
	};

	for Index in 0..Wires.len() {
		Out.push((
			Read(&Wires, Index),
			Read(&Methods, Index),
			Read(&Classes, Index),
			Read(&Details, Index),
		));
	}

	Out
}

use std::path::Path;
