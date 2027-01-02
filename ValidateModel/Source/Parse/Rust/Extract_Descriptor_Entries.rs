//! # ValidateModel::Parse::Rust::Extract_Descriptor_Entries: leaf

/// Parse the generated `Profile_Descriptors.rs` table into descriptor rows.
pub fn Fn(
	Source: &str,
) -> Result<Vec<Descriptor>, String> {
	let File = syn::parse_file(Source)
		.map_err(|Error| format!("Profile_Descriptors.rs: {Error}"))?;

	let mut Entries: Vec<Descriptor> = Vec::new();

	for Item in &File.items {
		let syn::Item::Const(Value) = Item else {
			continue;
		};

		if Value.ident != "Const" {
			continue;
		}

		let syn::Expr::Array(Array) = Unwrap_Reference(&Value.expr) else {
			continue;
		};

		for Each in &Array.elems {
			let syn::Expr::Struct(Structure) = Each else {
				continue;
			};

			if !Structure
				.path
				.segments
				.last()
				.is_some_and(|Segment| Segment.ident == "Descriptor")
			{
				continue;
			}

			let mut Name: Option<String> = None;

			let mut Base: Option<String> = None;

			let mut Reactor: Option<bool> = None;

			let mut Cargo_Profile: Option<String> = None;

			let mut Preset: Option<String> = None;

			let mut Shell: Option<String> = None;

			let mut Workbench: Option<String> = None;

			let mut Extension_Host: Option<String> = None;

			let mut Transport: Option<String> = None;

			let mut Preset_Compile: Option<String> = None;

			let mut LandRoute: Option<String> = None;

			let mut Variant: Option<String> = None;

			let mut Pack: Option<String> = None;

			let mut Boot: Option<bool> = None;

			let mut Product: Option<String> = None;

			let mut Flavor: Option<String> = None;

			let mut Icon: Option<String> = None;

			let mut Route_Features: Vec<String> = Vec::new();

			let mut DevLog: Option<bool> = None;

			let mut Features: Vec<String> = Vec::new();

			for Field in &Structure.fields {
				let syn::Member::Named(Key) = &Field.member else {
					continue;
				};

				match Key.to_string().as_str() {
					"Name" => Name = Str_Lit(&Field.expr),

					"Base" => Base = Str_Lit(&Field.expr),

					"Reactor" => Reactor = Bool_Lit(&Field.expr),

					"Cargo_Profile" => Cargo_Profile = Str_Lit(&Field.expr),

					"Preset" => Preset = Str_Lit(&Field.expr),

					"Shell" => Shell = Str_Lit(&Field.expr),

					"Workbench" => Workbench = Str_Lit(&Field.expr),

					"ExtensionHost" => Extension_Host = Str_Lit(&Field.expr),

					"Transport" => Transport = Str_Lit(&Field.expr),

					"Preset_Compile" => Preset_Compile = Str_Lit(&Field.expr),

					"LandRoute" => LandRoute = Str_Lit(&Field.expr),

					"Variant" => Variant = Str_Lit(&Field.expr),

					"Pack" => Pack = Str_Lit(&Field.expr),

					"Boot" => Boot = Bool_Lit(&Field.expr),

					"Product" => Product = Str_Lit(&Field.expr),

					"Flavor" => Flavor = Str_Lit(&Field.expr),

					"Icon" => Icon = Str_Lit(&Field.expr),

					"Route_Features" => {
						Route_Features =
							Str_Array(&Field.expr).unwrap_or_default()
					},

					"DevLog" => DevLog = Bool_Lit(&Field.expr),

					"Features" => {
						Features = Str_Array(&Field.expr).unwrap_or_default()
					},

					_ => {},
				}
			}

			if let Some(Name) = Name {
				Entries.push(Descriptor {
					Name,
					Base,
					Reactor,
					Cargo_Profile,
					Preset,
					Shell,
					Workbench,
					Extension_Host,
					Transport,
					Preset_Compile,
					LandRoute,
					Variant,
					Pack,
					Boot,
					Product,
					Flavor,
					Icon,
					Route_Features,
					DevLog,
					Features,
				});
			}
		}
	}

	Ok(Entries)
}

use crate::Parse::Rust::Descriptor::Struct as Descriptor;
use crate::Parse::Rust::Expression::Str_Lit::Fn as Str_Lit;
use crate::Parse::Rust::Expression::Bool_Lit::Fn as Bool_Lit;
use crate::Parse::Rust::Expression::Unwrap_Reference::Fn as Unwrap_Reference;
use crate::Parse::Rust::Expression::Str_Array::Fn as Str_Array;
