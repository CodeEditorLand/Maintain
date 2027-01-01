//! # CodegenTransport::Output::Transport::Rust::Table: intern the compact manifest string pool and collect packed columns
//!
//! ## Contract
//!
//! - `Struct::New()` seeds the shared string pool with the absent-value index
//!   0; `Index(Value)` interns a required string as an unsuffixed `u16`
//!   literal, `OptionalIndex(Value)` maps `None` to index 0, `Column(Name,
//!   Values)` appends one `&[...]` column, `Clear_Columns()` starts another
//!   table over the same pool, and `Strings()`/`Columns()` expose the pool and
//!   columns to `RenderRust`.
//! - `MUST` refuse a pool larger than `u16::MAX` entries and an empty present
//!   optional string (index 0 is reserved for absence).
//!
//! ## Limits
//!
//! - Builds token streams only; `RenderRust` owns the emitted item names and
//!   the Common column types.

/// One shared manifest string pool and named column set.
pub struct RustTable {
	Strings: Vec<String>,

	Seen: BBTreeMap<String, u16>,

	Columns: Vec<(&'static str, TokenStream)>,
}

impl RustTable {
	/// An empty table whose string pool holds only the absent-value index 0.
	pub fn New() -> Self {
		let mut Seen: BBTreeMap<String, u16> = BBTreeMap::new();

		Seen.insert(String::new(), 0);

		Self { Strings: vec![String::new()], Seen, Columns: Vec::new() }
	}

	/// The index of `Value`, interning it when it is new.
	pub fn Intern(&mut self, Value: &str) -> u16 {
		if let Some(Index) = self.Seen.get(Value) {
			return *Index;
		}

		let Index = u16::try_from(self.Strings.len()).unwrap_or_else(|_| {
			panic!("transport manifest string pool exceeds u16::MAX entries")
		});

		self.Strings.push(Value.to_string());

		self.Seen.insert(Value.to_string(), Index);

		Index
	}

	/// The unsuffixed `u16` index literal of a required string.
	pub fn Index(&mut self, Value: &str) -> TokenStream {
		let Index = self.Intern(Value);

		let Literal = Literal::u16_unsuffixed(Index);

		quote! { #Literal }
	}

	/// The unsuffixed `u16` index literal of an optional string: `None` is
	/// index 0, and a present value must be non-empty.
	pub fn OptionalIndex(&mut self, Value: Option<&str>) -> TokenStream {
		let Index = match Value {
			Some(Text) => {
				assert!(
					!Text.is_empty(),
					"transport manifest optional string must be non-empty"
				);

				self.Intern(Text)
			},

			None => 0,
		};

		let Literal = Literal::u16_unsuffixed(Index);

		quote! { #Literal }
	}

	/// Append one `&[...]` column under `Name`.
	pub fn Column(&mut self, Name: &'static str, Values: Vec<TokenStream>) {
		self.Columns.push((Name, quote! { &[#(#Values),*] }));
	}

	/// Clear the collected columns so the same pool can back another table.
	pub fn Clear_Columns(&mut self) { self.Columns.clear(); }

	/// The string pool values, index 0 first.
	pub fn Strings(&self) -> &[String] { &self.Strings }

	/// The named column token streams, in column order.
	pub fn Columns(&self) -> &[(&'static str, TokenStream)] { &self.Columns }
}

use bbtree::unsync::BBTreeMap;
use proc_macro2::{Literal, TokenStream};
use quote::quote;
