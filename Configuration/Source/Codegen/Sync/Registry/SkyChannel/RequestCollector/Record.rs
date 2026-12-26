//! # Codegen::Sync::Registry::SkyChannel::RequestCollector::Record: record one `SendUserInterfaceRequest` call
//!
//! ## Contract
//!
//! - `Record`: record one call when its argument at `Index` resolves to a
//!   `sky://` wire.

impl Struct<'_> {

	/// Record one call when its argument at `Index` resolves to a `sky://`
	/// wire.
	pub(super) fn Record(
		&mut self,

		Arguments:&syn::punctuated::Punctuated<syn::Expr, syn::Token![,]>,

		Index:usize,
	) {
		let Wire = match Arguments
			.iter()
			.nth(Index)
			.and_then(|Each| self.Wire(Each))

		{
			Some(Value) => Value,

			None => return,
		};

		if !Wire.starts_with("sky://") {
			return;
		}

		self.Found.push(Emit::Struct { File:self.File.clone(), Name:Wire });
	}
}

use crate::Derive::SkyChannel::Project::Emit;

use super::Struct::Struct;
