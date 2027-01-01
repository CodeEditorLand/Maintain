//! # CodegenTransport::Output::Transport::Rust::Channel: pack the manifest channels into column tokens
//!
//! ## Contract
//!
//! - `Fn(Rows:&[Channel], Table:&mut super::Table::RustTable)`: intern every
//!   channel string into the shared pool and append one `&[...]` column token
//!   list per `Common::Transport::Manifest::Entry::Compact::Columns::Channel::Struct`
//!   field, in field order: `ID`, `Wire`, `NumericID`, `Kind`, `MethodStart`,
//!   `Methods`, `EventStart`, `Events`, `ProxyID`, `ProxyInterface`,
//!   `HandlerWire`, `HandlerModule` and `HandlerFunction`.
//! - `MUST` spell the vocabulary variants from `Rust()`/`Debug`, flatten every
//!   row's `Methods` and `Events` behind prefix sums, and map an absent proxy
//!   or handler to index 0.
//!
//! ## Limits
//!
//! - Does not validate the rows; the model was validated before rendering.
//! - Column token packing is intentionally serial: `Table::Index` mutates the
//!   shared string pool and `proc_macro2::TokenStream` is `!Send`/`!Sync`;
//!   independent output files are parallelized by `Output::Transport::Fn`.

/// Pack every manifest channel into column tokens.
pub fn Fn(Rows: &[Channel], Table: &mut super::Table::RustTable) {
	let ID: Vec<TokenStream> =
		Rows.iter().map(|Row| Table.Index(Row.NoticeID.as_str())).collect();

	Table.Column("ID", ID);

	let Wire: Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			let Variant = format_ident!("{}", Row.Body.Wire.Rust());

			quote! { Wire::#Variant }
		})
		.collect();

	Table.Column("Wire", Wire);

	let NumericID: Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			let Literal = Literal::u32_unsuffixed(Row.Body.NumericID);

			quote! { #Literal }
		})
		.collect();

	Table.Column("NumericID", NumericID);

	let Kind: Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			let Variant = format_ident!("{}", format!("{:?}", Row.Body.Kind));

			quote! { ChannelKind::#Variant }
		})
		.collect();

	Table.Column("Kind", Kind);

	let mut MethodStart: Vec<TokenStream> = Vec::with_capacity(Rows.len() + 1);

	let Zero = Literal::u16_unsuffixed(0);

	MethodStart.push(quote! { #Zero });

	let mut Methods: Vec<TokenStream> = Vec::new();

	let mut MethodOffset: usize = 0;

	for Row in Rows {
		for Name in &Row.Body.Methods {
			Methods.push(Table.Index(Name));

			MethodOffset += 1;
		}

		let Literal = Literal::u16_unsuffixed(
			u16::try_from(MethodOffset).unwrap_or_else(|_| {
				panic!(
					"transport manifest channel methods exceed u16::MAX entries"
				)
			}),
		);

		MethodStart.push(quote! { #Literal });
	}

	Table.Column("MethodStart", MethodStart);

	Table.Column("Methods", Methods);

	let mut EventStart: Vec<TokenStream> = Vec::with_capacity(Rows.len() + 1);

	EventStart.push(quote! { #Zero });

	let mut Events: Vec<TokenStream> = Vec::new();

	let mut EventOffset: usize = 0;

	for Row in Rows {
		for Name in &Row.Body.Events {
			Events.push(Table.Index(Name));

			EventOffset += 1;
		}

		let Literal = Literal::u16_unsuffixed(
			u16::try_from(EventOffset).unwrap_or_else(|_| {
				panic!(
					"transport manifest channel events exceed u16::MAX entries"
				)
			}),
		);

		EventStart.push(quote! { #Literal });
	}

	Table.Column("EventStart", EventStart);

	Table.Column("Events", Events);

	let ProxyID: Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			match &Row.Body.Proxy {
				Some(Value) => Table.Index(&Value.ID),

				None => Table.OptionalIndex(None),
			}
		})
		.collect();

	Table.Column("ProxyID", ProxyID);

	let ProxyInterface: Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			match &Row.Body.Proxy {
				Some(Value) => Table.Index(&Value.Interface),

				None => Table.OptionalIndex(None),
			}
		})
		.collect();

	Table.Column("ProxyInterface", ProxyInterface);

	let HandlerWire: Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			match &Row.Body.Handler {
				Some(Value) => Table.Index(&Value.Wire),

				None => Table.OptionalIndex(None),
			}
		})
		.collect();

	Table.Column("HandlerWire", HandlerWire);

	let HandlerModule: Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			match &Row.Body.Handler {
				Some(Value) => Table.Index(&Value.Module),

				None => Table.OptionalIndex(None),
			}
		})
		.collect();

	Table.Column("HandlerModule", HandlerModule);

	let HandlerFunction: Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			match &Row.Body.Handler {
				Some(Value) => Table.Index(&Value.Function),

				None => Table.OptionalIndex(None),
			}
		})
		.collect();

	Table.Column("HandlerFunction", HandlerFunction);
}

use Common::Transport::Manifest::Entry::Channel;
use proc_macro2::{Literal, TokenStream};
use quote::{format_ident, quote};
