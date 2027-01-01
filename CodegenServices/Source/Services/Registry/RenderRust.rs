//! # CodegenServices::Services::Registry::RenderRust: render the Common Rust registry
//!
//! ## Contract
//!
//! - `Fn(Rows:&[Row]) -> String`: render one deterministic Rust module with the
//!   `ServiceIdentifier` enum, its `Key`/`ServiceID`/`FromKey` lookups, the
//!   `Registry` table and `Lookup`, built as `quote!` tokens with one shared
//!   `STRINGS` pool and five `u16` columns (including the key-sorted `ORDER`
//!   index) through `Hosted::Code::Pool`, formatted through
//!   `Hosted::Code::Pretty`.
//! - Deterministic: the same rows yield identical text; no timestamps.
//! - Emits no file-level `use` block: the module needs no imports.
//!
//! ## Limits
//!
//! - Does not write the module; `Run::Fn` owns the write through
//!   `Generator::Codegen::Engine::Emit::Write`, which stamps the provenance
//!   banner.

/// Render the typed service registry as Rust.
pub fn Fn(Rows: &[Row]) -> String {
	let mut Pool = Hosted::Code::Pool::Pool::Empty();

	let mut Keys: Vec<u16> = Vec::new();

	let mut ServiceIDs: Vec<u16> = Vec::new();

	let mut Symbols: Vec<u16> = Vec::new();

	let mut Modules: Vec<u16> = Vec::new();

	for Row in Rows {
		Keys.push(Pool.Intern(&Row.Key));

		ServiceIDs.push(Pool.Intern(&Row.ServiceID));

		Symbols.push(Pool.Intern(&Row.Symbol));

		Modules.push(Pool.Intern(&Row.Module));
	}

	let mut Order: Vec<u16> = (0..Rows.len() as u16).collect();

	Order.sort_by(|Left, Right| {
		Rows[*Left as usize].Key.cmp(&Rows[*Right as usize].Key)
	});

	let Count = Rows.len();

	let First = Rows
		.first()
		.map(|Row| Row.Identifier.as_str())
		.unwrap_or("Notification");

	let First_Ident =
		syn::parse_str::<syn::Ident>(First).unwrap_or_else(|_| {
			syn::Ident::new("Notification", proc_macro2::Span::call_site())
		});

	let Identifiers: Vec<proc_macro2::TokenStream> = Rows
		.iter()
		.map(|Row| {
			let Ident = syn::Ident::new(
				&Row.Identifier,
				proc_macro2::Span::call_site(),
			);
			quote! { #Ident }
		})
		.collect();

	let Variant_Items: Vec<proc_macro2::TokenStream> = Rows
		.iter()
		.map(|Row| {
			let Ident = syn::Ident::new(
				&Row.Identifier,
				proc_macro2::Span::call_site(),
			);
			let Doc = format!("`{}` from the services manifest.", Row.Key);
			quote! { #[doc = #Doc] #Ident, }
		})
		.collect();

	let Identifier_Items: Vec<proc_macro2::TokenStream> = Identifiers
		.iter()
		.map(|Ident| quote! { ServiceIdentifier::#Ident })
		.collect();

	let Strings = Pool.Render_Strings("STRINGS");

	let Key_Column = Hosted::Code::Pool::Pool::Render_Column_u16("KEY", &Keys);

	let Service_Column =
		Hosted::Code::Pool::Pool::Render_Column_u16("SERVICE_ID", &ServiceIDs);

	let Symbol_Column =
		Hosted::Code::Pool::Pool::Render_Column_u16("SYMBOL", &Symbols);

	let Module_Column =
		Hosted::Code::Pool::Pool::Render_Column_u16("MODULE", &Modules);

	let Order_Column =
		Hosted::Code::Pool::Pool::Render_Column_u16("ORDER", &Order);

	let Text_Fn = Hosted::Code::Pool::Pool::Render_Text_Fn("Text");

	let Tokens = quote! {
		/// One row of the typed service registry: the `__CEL_SERVICES__` bag key and its Rest fact identity.
		#[derive(Debug, Clone, Copy, PartialEq, Eq)]
		pub struct Entry {
			/// The exact `__CEL_SERVICES__` bag key.
			pub Key:&'static str,

			/// The generated Rust identifier for the key.
			pub Identifier:ServiceIdentifier,

			/// The Rest `services` fact ID behind the key, or an empty string for an authored key.
			pub ServiceID:&'static str,

			/// The upstream service symbol, or an empty string for an authored key.
			pub Symbol:&'static str,

			/// The tree-relative module declaring the service, or an empty string for an authored key.
			pub Module:&'static str,
		}

		/// Generated service identifiers: one variant per `__CEL_SERVICES__` bag key, in manifest order.
		#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
		pub enum ServiceIdentifier {
			#(#Variant_Items)*
		}

		/// Every generated identifier in manifest order.
		const IDENTIFIERS:&[ServiceIdentifier] = &[ #(#Identifier_Items),* ];

		impl ServiceIdentifier {
			/// Every generated identifier, in manifest order.
			pub const All:&[ServiceIdentifier] = IDENTIFIERS;

			/// The exact `__CEL_SERVICES__` bag key for this identifier.
			pub const fn Key(self) -> &'static str { STRINGS[KEY[self as usize] as usize] }

			/// The Rest `services` fact ID behind this identifier, or an empty string for an authored key.
			pub const fn ServiceID(self) -> &'static str { STRINGS[SERVICE_ID[self as usize] as usize] }

			/// Resolve a `__CEL_SERVICES__` bag key to its typed identifier; `None` for an unknown key.
			pub fn FromKey(Key:&str) -> Option<ServiceIdentifier> {
				let mut Low = 0usize;
				let mut High = ORDER.len();
				while Low < High {
					let Middle = (Low + High) / 2;
					let Index = ORDER[Middle] as usize;
					let Current = Text(STRINGS, KEY, Index);
					if Current == Key { return Some(IDENTIFIERS[Index]); }
					if Current < Key { Low = Middle + 1; } else { High = Middle; }
				}
				None
			}
		}

		#Strings

		#Key_Column

		#Service_Column

		#Symbol_Column

		#Module_Column

		#Order_Column

		#Text_Fn

		const fn Build_Registry() -> [Entry; #Count] {
			let mut Rows:[Entry; #Count] = [Entry { Key:"", Identifier:ServiceIdentifier::#First_Ident, ServiceID:"", Symbol:"", Module:"" }; #Count];

			let mut Index = 0usize;

			while Index < #Count {
				Rows[Index] = Entry {
					Key: Text(STRINGS, KEY, Index),
					Identifier: IDENTIFIERS[Index],
					ServiceID: Text(STRINGS, SERVICE_ID, Index),
					Symbol: Text(STRINGS, SYMBOL, Index),
					Module: Text(STRINGS, MODULE, Index),
				};

				Index += 1;
			}

			Rows
		}

		/// Every generated service row, in manifest order.
		pub const Registry:&[Entry] = &Build_Registry();

		/// Look up one service row by its exact `__CEL_SERVICES__` bag key; `None` for an unknown key.
		pub fn Lookup(Key:&str) -> Option<&'static Entry> {
			let mut Low = 0usize;
			let mut High = ORDER.len();
			while Low < High {
				let Middle = (Low + High) / 2;
				let Index = ORDER[Middle] as usize;
				let Current = Registry[Index].Key;
				if Current == Key { return Some(&Registry[Index]); }
				if Current < Key { Low = Middle + 1; } else { High = Middle; }
			}
			None
		}

		// Validates one Entry row: Key is required.
		pub fn Validate_Entry(Body:&Entry) -> Result<(), String> {
			if Body.Key.trim().is_empty() {
				return Err(String::from("CodegenServicesEntry: Key is required"));
			}

			Ok(())
		}

		// Canonical CodegenServicesEntry Container kind (`Body = Entry`).
		Carrier::Define_Container_Kind!(
			EntryKind,
			"CodegenServicesEntry",
			Entry,
			Columns = ["Key", "Identifier", "ServiceID", "Symbol", "Module"],
			Validate = Validate_Entry
		);

		/// Canonical Container row for one Entry.
		pub type EntryContainer = Carrier::Row<EntryKind>;

		impl Entry {
			/// Wraps this Entry row as one canonical Container row.
			pub fn As_Container(&self) -> EntryContainer {
				EntryContainer::From_Body(format!("CodegenServicesEntry:{}", self.Key), self.clone())
			}
		}
	};

	let Header = "//! # ServiceRegistry: generated typed service identifiers and lookup table for the workbench service bag\n//!\n//! Projected from `CodegenServices::Services::Record::Manifest` by `Maintain Codegen Services`;\n//! consume through `Common::Generated::ServiceRegistry`. Do not edit by hand.";

	Hosted::Code::Pretty::Fn(Tokens, Header)
}

use quote::quote;

use super::Row::RegistryRowRow as Row;
