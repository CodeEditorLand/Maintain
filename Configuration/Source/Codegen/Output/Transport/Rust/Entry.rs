//! # Codegen::Output::Transport::Rust::Entry: render one entry as a compact Rust struct literal
//!
//! ## Contract
//!
//! - `Fn(Row:&Entry) -> TokenStream`: render one entry as a compact borrowed
//!   struct literal through `quote!`, spelling the `Kind`, `Direction`, `Wire`,
//!   `Priority` and `Plane` variants from `AsStr`/`PriorityName` and the
//!   compact reference structs with `&'static str` literals.
//!
//! ## Limits
//!
//! - Does not validate the row; the model was validated before rendering.

/// Render one entry as a compact Rust struct literal.
pub fn Fn(Row:&Entry) -> TokenStream {
	let Shape = match Row.Shape.Source {
		Common::Transport::Manifest::Entry::ShapeSource::None => {
			quote! { None }
		},

		Source => {
			let Name = &Row.Shape.Name;

			let SchemaID = &Row.Shape.SchemaID;

			let Source = format_ident!("{}", format!("{:?}", Source));

			quote! {
				Some(CompactShape {
					Name: #Name,

					SchemaID: #SchemaID,

					Source: ShapeSource::#Source,
				})
			}
		},
	};

	let Proxy = match &Row.Proxy {
		Some(Value) => {
			let ID = &Value.ID;

			let Interface = &Value.Interface;

			quote! {
				Some(CompactProxy {
					ID: #ID,

					Interface: #Interface,
				})
			}
		},

		None => quote! { None },
	};

	let Handler = {
		let Wire = &Row.Handler.Wire;

		let Module = &Row.Handler.Module;

		let Function = &Row.Handler.Function;

		quote! {
			CompactHandler {
				Wire: #Wire,

				Module: #Module,

				Function: #Function,
			}
		}
	};

	let EffectClaim = match &Row.EffectClaim {
		Some(Value) => {
			let Domain = &Value.Domain;

			let Method = &Value.Method;

			quote! {
				Some(CompactEffectClaim {
					Domain: #Domain,

					Method: #Method,
				})
			}
		},

		None => quote! { None },
	};

	let ChannelID = match &Row.ChannelID {
		Some(Value) => {
			let ID = Value.AsStr();

			quote! { Some(#ID) }
		},

		None => quote! { None },
	};

	let Kind = format_ident!("{}", format!("{:?}", Row.Kind));

	let Direction = format_ident!("{}", format!("{:?}", Row.Direction));

	let Wire = format_ident!("{}", Row.Wire.Rust());

	let Priority = format_ident!("{}", PriorityName(&Row.Priority));

	let Owner = format_ident!("{}", Row.Owner.AsStr());

	let ID = &Row.ID;

	let Transports = super::Wires::Fn(&Row.Transports);

	quote! {
		CompactEntry {
			ID: #ID,

			Kind: Kind::#Kind,

			Direction: Direction::#Direction,

			Wire: Wire::#Wire,

			Shape: #Shape,

			Proxy: #Proxy,

			Handler: #Handler,

			EffectClaim: #EffectClaim,

			ChannelID: #ChannelID,

			Priority: Priority::#Priority,

			Owner: Plane::#Owner,

			Transports: #Transports,
		}
	}
}

use Common::Transport::Manifest::Entry::{Entry, PriorityName};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
