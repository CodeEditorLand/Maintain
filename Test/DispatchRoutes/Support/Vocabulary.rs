//! # Test::DispatchRoutes::Support::Vocabulary: Read the `IPC` module's string constants from `Foundation/Vocabulary.rs`.

/// Read the `IPC` module's string constants from `Foundation/Vocabulary.rs`.
pub(crate) fn Fn(Text:&str) -> Result<BBTreeMap<String, String>, String> {

	let File = syn::parse_file(Text).map_err(|Cause| Cause.to_string())?;

	let mut Map = BBTreeMap::new();

	for Item in &File.items {
		let Item::Mod(Module) = Item else {
			continue;
		};

		if Module.ident != "IPC" {
			continue;
		}

		let Some((_, Items)) = &Module.content else {
			continue;
		};

		for Each in Items {
			let Item::Const(Constant) = Each else {
				continue;
			};

			let Expr::Lit(Literal) = &*Constant.expr else {
				continue;
			};

			let Lit::Str(Text) = &Literal.lit else {
				continue;
			};

			Map.insert(Constant.ident.to_string(), Text.value());
		}
	}

	Ok(Map)
}

use bbtree::unsync::BBTreeMap;

use syn::{Expr, Item, Lit};
