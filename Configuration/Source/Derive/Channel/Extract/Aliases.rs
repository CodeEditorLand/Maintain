//! # Derive::Channel::Extract::Aliases: Read the `const Aliases` pair table declared in one Rust module.
//!
//! ## Contract
//!
//! - `Fn`: read the `const Aliases` pair table declared in one Rust module.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Channel::Extract`; the parent module owns the shared
//!   contract.

/// Read the `const Aliases` pair table declared in one Rust module.
///
/// A `const Aliases:&[(&str, &str)] = &[("Rust", "TypeScript"), ...]` may be a
/// module item (as in `Channel.rs`'s test module) or a local item inside a
/// function (as in `SkyEvent.rs`'s parity test); both are read.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse or no `Aliases` table exists.
pub fn Fn(Text:&str, Path:&str) -> Result<Vec<(String, String)>, Vec<String>> {
	let Source = M!(Take_Ok(syn::parse_file(Text), Each, Each, {
		return Err(vec![format!("{Path}: {Each}")]);
	}));

	struct Collector {
		/// The pairs of the last `Aliases` declaration seen.
		Found:Vec<(String, String)>,
	}

	impl<'ast> syn::visit::Visit<'ast> for Collector {
		/// Read one `const Aliases` initializer when it is a pair table.
		fn visit_item_const(&mut self, Node:&'ast syn::ItemConst) {
			if Node.ident == "Aliases" {
				if let Some(Pairs) =
					crate::Derive::Channel::Extract::AliasPairs::Fn(&Node.expr)
				{
					self.Found = Pairs;
				}
			}

			syn::visit::visit_item_const(self, Node);
		}
	}

	let mut Collector = Collector { Found:Vec::new() };

	syn::visit::Visit::visit_file(&mut Collector, &Source);

	if Collector.Found.is_empty() {
		return Err(vec![format!("{Path}: no `Aliases` table")]);
	}

	Ok(Collector.Found)
}
