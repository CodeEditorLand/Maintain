//! # Codegen::Output::Transport::Rust::Channel: render one channel as a compact Rust struct literal
//!
//! ## Contract
//!
//! - `Fn(Row:&Channel) -> TokenStream`: render one channel as a compact borrowed
//!   struct literal through `quote!`, spelling the `Wire` and `Kind` variants
//!   from `AsStr`/`Debug` and the compact reference structs with `&'static str`
//!   literals.
//!
//! ## Limits
//!
//! - Does not validate the row; the model was validated before rendering.

/// Render one channel as a compact Rust struct literal.
pub fn Fn(Row:&Channel) -> TokenStream {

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

	let Handler = match &Row.Handler {
		Some(Value) => {
			let Wire = &Value.Wire;

			let Module = &Value.Module;

			let Function = &Value.Function;

			quote! {
				Some(CompactHandler {
					Wire: #Wire,

					Module: #Module,

					Function: #Function,
				})
			}
		},

		None => quote! { None },
	};

	let ID = Row.ID.AsStr();

	let Wire = format_ident!("{}", Row.Wire.Rust());

	let NumericID = Row.NumericID;

	let Kind = format_ident!("{}", format!("{:?}", Row.Kind));

	let Methods = super::Names::Fn(&Row.Methods);

	let Events = super::Names::Fn(&Row.Events);

	quote! {
		CompactChannel {
			ID: #ID,

			Wire: Wire::#Wire,

			NumericID: #NumericID,

			Kind: ChannelKind::#Kind,

			Methods: #Methods,

			Events: #Events,

			Proxy: #Proxy,

			Handler: #Handler,
		}
	}
}

use Common::Transport::Manifest::Entry::Channel;

use proc_macro2::TokenStream;

use quote::{format_ident, quote};
