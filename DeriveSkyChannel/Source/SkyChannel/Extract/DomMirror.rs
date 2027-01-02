//! # DeriveSkyChannel::SkyChannel::Extract::DomMirror: read the authored Sky DOM mirror names

/// Read the authored `Common::IPC::SkyEvent::DomMirrors` table from the Common
/// source and return `wire -> cel:* DOM event name`.
pub fn Fn(LandRoot: &Path) -> ErrorResultType<BBTreeMap<String, String>> {
	let At = LandRoot
		.join("Element/Common/Configuration/Source/Workbench/IPC/SkyEvent.rs");

	let Text =
		::Hosted::File::Reads::Read::Fn(&At).map_err(RuntimeErrorEnum::Manifest)?;

	let File = syn::parse_file(&Text).map_err(|Why| {
		RuntimeErrorEnum::Manifest(format!(
			"dom-mirror: {}: {Why}",
			At.display()
		))
	})?;

	let mut Out: BBTreeMap<String, String> = BBTreeMap::new();

	for Item in File.items {
		let syn::Item::Const(Constant) = Item else {
			continue;
		};

		if Constant.ident != "DomMirrors" {
			continue;
		}

		let syn::Expr::Reference(Reference) = &*Constant.expr else {
			continue;
		};

		let syn::Expr::Array(Array) = &*Reference.expr else {
			continue;
		};

		for Elem in &Array.elems {
			let syn::Expr::Tuple(Tuple) = Elem else {
				continue;
			};

			if Tuple.elems.len() != 2 {
				continue;
			}

			let (
				syn::Expr::Lit(syn::ExprLit {
					lit: syn::Lit::Str(Wire), ..
				}),
				syn::Expr::Lit(syn::ExprLit {
					lit: syn::Lit::Str(Dom), ..
				}),
			) = (
				Tuple.elems.first().expect("wire literal"),
				Tuple.elems.get(1).expect("dom literal"),
			)
			else {
				continue;
			};

			Out.insert(Wire.value(), Dom.value());
		}
	}

	Ok(Out)
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
