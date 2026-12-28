//! # Codegen::Output::Transport::Rust::Entry: render one entry as a Rust struct literal
//!
//! ## Contract
//!
//! - `Fn(Row:&Entry) -> TokenStream`: render one entry as a Rust struct literal
//!   through `quote!`, spelling the `Kind`, `Direction`, `Wire`, `Priority` and
//!   `Plane` variants from `AsStr`/`PriorityName`.
//!
//! ## Limits
//!
//! - Does not validate the row; the model was validated before rendering.

/// Render one entry as a Rust struct literal.
pub fn Fn(Row:&Entry) -> TokenStream {

	let Shape = match Row.Shape.Source {
		Common::Transport::Manifest::Entry::ShapeSource::None => {
			quote! {
				Common::Transport::Manifest::Entry::ShapeRef::None()
			}
		},

		Source => {
			let Name = &Row.Shape.Name;

			let SchemaID = &Row.Shape.SchemaID;

			let Source = format_ident!("{}", format!("{:?}", Source));

			quote! {
				Common::Transport::Manifest::Entry::ShapeRef::New(
					#Name,

					#SchemaID,

					Common::Transport::Manifest::Entry::ShapeSource::#Source,
				)
			}
		},
	};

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

	let Handler = {
		let Wire = &Row.Handler.Wire;

		let Module = &Row.Handler.Module;

		let Function = &Row.Handler.Function;

		quote! {
			Common::Transport::Manifest::Entry::HandlerRef::New(
				#Wire,

				#Module,

				#Function,
			)
		}
	};

	let EffectClaim = match &Row.EffectClaim {
		Some(Value) => {
			let Domain = &Value.Domain;

			let Method = &Value.Method;

			quote! {
				Some(Common::Transport::Manifest::Entry::EffectClaimRef::New(
					#Domain,

					#Method,
				))
			}
		},

		None => quote! { None },
	};

	let ChannelID = match &Row.ChannelID {
		Some(Value) => {
			let ID = Value.AsStr();

			quote! {
				Some(Common::Transport::Manifest::Entry::ChannelID::New(#ID))
			}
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
		Common::Transport::Manifest::Entry::Entry {
			ID: String::from(#ID),

			Kind: Common::Transport::Manifest::Entry::Kind::#Kind,

			Direction: Common::Transport::Manifest::Entry::Direction::#Direction,

			Wire: Common::Transport::Manifest::Entry::Wire::#Wire,

			Shape: #Shape,

			Proxy: #Proxy,

			Handler: #Handler,

			EffectClaim: #EffectClaim,

			ChannelID: #ChannelID,

			Cancellation: Common::Transport::Manifest::Entry::Cancellation::None(),

			Priority: Common::IPC::Channel::Priority::Enum::#Priority,

			Owner: Common::Transport::Manifest::Entry::Plane::#Owner,

			Transports: #Transports,
		}
	}
}

use Common::Transport::Manifest::Entry::{Entry, PriorityName};

use proc_macro2::TokenStream;

use quote::{format_ident, quote};
