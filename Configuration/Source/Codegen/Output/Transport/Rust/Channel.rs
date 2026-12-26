//! # Codegen::Output::Transport::Rust::Channel: render one channel as a Rust struct literal
//!
//! ## Contract
//!
//! - `Fn(Row:&Channel) -> TokenStream`: render one channel as a Rust struct
//!   literal through `quote!`, spelling the `Wire` and `Kind` variants from
//!   `AsStr`/`Debug`.
//!
//! ## Limits
//!
//! - Does not validate the row; the model was validated before rendering.

/// Render one channel as a Rust struct literal.
pub fn Fn(Row:&Channel) -> TokenStream {

	let Proxy = match &Row.Proxy {
		Some(Value) => {
			let ID = &Value.ID;

			let Interface = &Value.Interface;

			quote! {
				Some(Common::Transport::Manifest::Entry::ProxyRef::New(
					#ID,

					#Interface,
				))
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
				Some(Common::Transport::Manifest::Entry::HandlerRef::New(
					#Wire,

					#Module,

					#Function,
				))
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
		Common::Transport::Manifest::Entry::Channel {
			ID: Common::Transport::Manifest::Entry::ChannelID::New(#ID),

			Wire: Common::Transport::Manifest::Entry::Wire::#Wire,

			NumericID: #NumericID,

			Kind: Common::Transport::Manifest::Entry::ChannelKind::#Kind,

			Methods: vec![#Methods],

			Events: vec![#Events],

			Proxy: #Proxy,

			Handler: #Handler,

			Cancellation: Common::Transport::Manifest::Entry::Cancellation::None(),

			Backpressure: Common::Transport::Manifest::Entry::Backpressure::None(),

			Reconnect: Common::Transport::Manifest::Entry::Reconnect::None(),
		}
	}
}

use Common::Transport::Manifest::Entry::Channel;

use proc_macro2::TokenStream;

use quote::{format_ident, quote};
