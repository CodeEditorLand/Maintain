//! # CodegenTransport::Output::Transport::Rust::Entry: pack the manifest entries into column tokens
//!
//! ## Contract
//!
//! - `Fn(Rows:&[Entry], Table:&mut super::Table::RustTable)`: intern every
//!   entry string into the shared pool and append one `&[...]` column token
//!   list per `Common::Transport::Manifest::Entry::Compact::Columns::Entry::Struct`
//!   field, in field order: `ID`, `Kind`, `Direction`, `Wire`, `ShapeSource`,
//!   `ShapeName`, `ShapeSchemaID`, `ProxyID`, `ProxyInterface`, `HandlerWire`,
//!   `HandlerModule`, `HandlerFunction`, `EffectClaimDomain`,
//!   `EffectClaimMethod`, `ChannelID`, `Priority`, `Owner`, `TransportStart`
//!   and `Transports`.
//! - `MUST` spell the vocabulary variants from `Debug`/`Rust()`/`AsStr()` and
//!   `PriorityName`, flatten every row's `Transports` in row order, and map an
//!   absent optional reference to index 0.
//!
//! ## Limits
//!
//! - Does not validate the rows; the model was validated before rendering.
//! - Column token packing is intentionally serial: `Table::Index` mutates the
//!   shared string pool and `proc_macro2::TokenStream` is `!Send`/`!Sync`;
//!   independent output files are parallelized by `Output::Transport::Fn`.

/// Pack every manifest entry into column tokens.
pub fn Fn(Rows: &[Entry], Table: &mut super::Table::RustTable) {
	let ID: Vec<TokenStream> =
		Rows.iter().map(|Row| Table.Index(&Row.NoticeID)).collect();

	Table.Column("ID", ID);

	let Kind: Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			let Variant = format_ident!("{}", format!("{:?}", Row.Body.Kind));

			quote! { Kind::#Variant }
		})
		.collect();

	Table.Column("Kind", Kind);

	let Direction: Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			let Variant =
				format_ident!("{}", format!("{:?}", Row.Body.Direction));

			quote! { Direction::#Variant }
		})
		.collect();

	Table.Column("Direction", Direction);

	let Wire: Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			let Variant = format_ident!("{}", Row.Body.Wire.Rust());

			quote! { Wire::#Variant }
		})
		.collect();

	Table.Column("Wire", Wire);

	let ShapeSource: Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			let Variant =
				format_ident!("{}", format!("{:?}", Row.Body.Shape.Source));

			quote! { ShapeSource::#Variant }
		})
		.collect();

	Table.Column("ShapeSource", ShapeSource);

	let ShapeName: Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			match Row.Body.Shape.Source {
				ShapeSource::None => Table.OptionalIndex(None),

				_ => Table.Index(&Row.Body.Shape.Name),
			}
		})
		.collect();

	Table.Column("ShapeName", ShapeName);

	let ShapeSchemaID: Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			match Row.Body.Shape.Source {
				ShapeSource::None => Table.OptionalIndex(None),

				_ => Table.Index(&Row.Body.Shape.SchemaID),
			}
		})
		.collect();

	Table.Column("ShapeSchemaID", ShapeSchemaID);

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

	let HandlerWire: Vec<TokenStream> =
		Rows.iter().map(|Row| Table.Index(&Row.Body.Handler.Wire)).collect();

	Table.Column("HandlerWire", HandlerWire);

	let HandlerModule: Vec<TokenStream> =
		Rows.iter().map(|Row| Table.Index(&Row.Body.Handler.Module)).collect();

	Table.Column("HandlerModule", HandlerModule);

	let HandlerFunction: Vec<TokenStream> = Rows
		.iter()
		.map(|Row| Table.Index(&Row.Body.Handler.Function))
		.collect();

	Table.Column("HandlerFunction", HandlerFunction);

	let EffectClaimDomain: Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			match &Row.Body.EffectClaim {
				Some(Value) => Table.Index(&Value.Domain),

				None => Table.OptionalIndex(None),
			}
		})
		.collect();

	Table.Column("EffectClaimDomain", EffectClaimDomain);

	let EffectClaimMethod: Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			match &Row.Body.EffectClaim {
				Some(Value) => Table.Index(&Value.Method),

				None => Table.OptionalIndex(None),
			}
		})
		.collect();

	Table.Column("EffectClaimMethod", EffectClaimMethod);

	let ChannelID: Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			match &Row.Body.ChannelID {
				Some(Value) => Table.Index(Value.AsStr()),

				None => Table.OptionalIndex(None),
			}
		})
		.collect();

	Table.Column("ChannelID", ChannelID);

	let Priority: Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			let Variant = format_ident!("{}", PriorityName(&Row.Body.Priority));

			quote! { Priority::#Variant }
		})
		.collect();

	Table.Column("Priority", Priority);

	let Owner: Vec<TokenStream> = Rows
		.iter()
		.map(|Row| {
			let Variant = format_ident!("{}", Row.Body.Owner.AsStr());

			quote! { Plane::#Variant }
		})
		.collect();

	Table.Column("Owner", Owner);

	let mut TransportStart: Vec<TokenStream> =
		Vec::with_capacity(Rows.len() + 1);

	let Zero = Literal::u16_unsuffixed(0);

	TransportStart.push(quote! { #Zero });

	let mut Transports: Vec<TokenStream> = Vec::new();

	let mut Offset: usize = 0;

	for Row in Rows {
		for Each in &Row.Body.Transports {
			let Variant = format_ident!("{}", Each.Rust());

			Transports.push(quote! { Wire::#Variant });

			Offset += 1;
		}

		let Literal = Literal::u16_unsuffixed(
			u16::try_from(Offset).unwrap_or_else(|_| {
				panic!("transport manifest transports exceed u16::MAX entries")
			}),
		);

		TransportStart.push(quote! { #Literal });
	}

	Table.Column("TransportStart", TransportStart);

	Table.Column("Transports", Transports);
}

use Common::Transport::Manifest::Entry::{Entry, PriorityName, ShapeSource};
use proc_macro2::{Literal, TokenStream};
use quote::{format_ident, quote};
