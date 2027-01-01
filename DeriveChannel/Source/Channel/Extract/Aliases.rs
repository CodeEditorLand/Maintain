//! # DeriveChannel::Channel::Extract::Aliases: Read a named pair table declared in one Rust module.
//!
//! ## Contract
//!
//! - `Fn`: read the `const Aliases` pair table declared in one Rust module.
//!
//! ## Limits
//!
//! - One leaf of `DeriveChannel::Channel::Extract`; the parent module owns the
//!   shared contract.

/// Read the named pair table declared in one Rust module.
///
/// A `const <Name>:&[(&str, &str)] = &[("Rust", "TypeScript"), ...]` may be a
/// module item (as in `Channel/Test/Support/Aliases.rs`) or a local item inside
/// a function (as in `SkyEvent.rs`'s parity test); both are read.
///
/// An existing empty table is a valid alias ledger and returns `Ok(vec![])`;
/// only a missing table is refused.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse or no table named `Name` exists.
pub fn Fn(
	Text: &str,

	Path: &str,

	Name: &str,
) -> Result<Vec<(String, String)>, Vec<String>> {
	let Source = M!(Take_Ok(syn::parse_file(Text), Each, Each, {
		return Err(vec![format!("{Path}: {Each}")]);
	}));

	struct Collector<'a> {
		/// The table name to read.
		Name: &'a str,

		/// The pairs of the last matching declaration seen.
		Found: Option<Vec<(String, String)>>,
	}

	impl<'ast, 'a> syn::visit::Visit<'ast> for Collector<'a> {
		/// Read one named const initializer when it is a pair table.
		fn visit_item_const(&mut self, Node: &'ast syn::ItemConst) {
			if Node.ident == self.Name {
				if let Some(Pairs) =
					crate::Channel::Extract::AliasPairs::Fn(&Node.expr)
				{
					self.Found = Some(Pairs);
				}
			}

			syn::visit::visit_item_const(self, Node);
		}
	}

	let mut Collector = Collector { Name, Found: None };

	syn::visit::Visit::visit_file(&mut Collector, &Source);

	match Collector.Found {
		Some(Pairs) => Ok(Pairs),

		None => Err(vec![format!("{Path}: no `{Name}` table")]),
	}
}
