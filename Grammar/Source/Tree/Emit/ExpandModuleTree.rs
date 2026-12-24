//! # Grammar::Tree::Emit::ExpandModuleTree: expand one `ModuleTree!` declaration
//!
//! ## Contract
//!
//! - `Fn(Decl:ModuleTreeDecl) -> syn::Result<TokenStream>`: scan the directory,
//!   check the surface table and emit the module tree, `Implemented`/`Missing`
//!   and the watches.
//!
//! ## Limits
//!
//! - One leaf of `Grammar::Tree::Emit`; the parent module owns the shared
//!   contract.

/// Expand one `ModuleTree!` declaration.
pub(crate) fn Fn(
	Decl:ModuleTreeDecl,
) -> syn::Result<proc_macro2::TokenStream> {
	let Root = match std::env::var("CARGO_MANIFEST_DIR") {
		Ok(Each) => std::path::PathBuf::from(Each),

		Err(Why) => {
			return Err(syn::Error::new(
				proc_macro2::Span::call_site(),
				format!("CARGO_MANIFEST_DIR unavailable: {Why}"),
			));
		},
	};

	let Directory = Root.join(Decl.Directory.value());

	if !Directory.is_dir() {
		return Err(syn::Error::new(
			proc_macro2::Span::call_site(),
			format!("ModuleTree: {} is not a directory", Directory.display()),
		));
	}

	let Family = match &Decl.Family {
		Some(Each) => Each.value(),

		None => {
			match &Decl.Module {
				Some(Each) => Each.to_string(),

				None => String::new(),
			}
		},
	};

	let mut Tree = TreeDirectory::New();

	let mut Implemented:Vec<String> = Vec::new();

	let mut Watches:Vec<String> = Vec::new();

	WalkModuleTree(
		&Directory,
		"",
		&Family,
		&mut Tree,
		&mut Implemented,
		&mut Watches,
	)?;

	Implemented.sort();

	Implemented.dedup();

	if Implemented.is_empty() {
		return Err(syn::Error::new(
			proc_macro2::Span::call_site(),
			format!("ModuleTree: no `.rs` files under {}", Directory.display()),
		));
	}

	let mut Declared:Vec<String> = Vec::new();

	if let Some(Surfaces) = &Decl.Surfaces {
		let File = Root.join(Surfaces.value());

		let Rows = SurfaceRows(&File, &Family)?;

		if Rows.is_empty() {
			return Err(syn::Error::new(
				proc_macro2::Span::call_site(),
				format!(
					"ModuleTree: {} has no `Surface` rows for family `{Family}`",
					File.display()
				),
			));
		}

		for Surface in &Implemented {
			if !Rows.iter().any(|Row| SameSurface(Row, Surface)) {
				return Err(syn::Error::new(
					proc_macro2::Span::call_site(),
					format!(
						"ModuleTree: implemented surface `{Surface}` is absent from {}",
						File.display()
					),
				));
			}
		}

		Declared = Rows
			.into_iter()
			.filter(|Row| {
				!Implemented.iter().any(|Surface| SameSurface(Row, Surface))
			})
			.collect();

		Watches.push(File.to_string_lossy().to_string());
	}

	let Implemented_Literals:Vec<LitStr> = Implemented
		.iter()
		.map(|Each| LitStr::new(Each, proc_macro2::Span::call_site()))
		.collect();

	let Missing_Literals:Vec<LitStr> = Declared
		.iter()
		.map(|Each| LitStr::new(Each, proc_macro2::Span::call_site()))
		.collect();

	let Watch_Items:Vec<proc_macro2::TokenStream> = Watches
		.iter()
		.map(|Each| {
			let Path = LitStr::new(Each, proc_macro2::Span::call_site());

			quote! { const _:&str = include_str!(#Path); }
		})
		.collect();

	let Tree_Tokens = EmitModuleTree(&Tree);

	let Body = quote! {
		#Tree_Tokens

		/// Surface ids implemented by the files in this tree, derived at
		/// compile time from the Source tree.
		pub const Implemented:&[&str] = &[#(#Implemented_Literals),*];

		/// Water surface rows with no Source file in this tree, derived at
		/// compile time from the Water table.
		pub const Missing:&[&str] = &[#(#Missing_Literals),*];
	};

	let Emitted = match &Decl.Module {
		Some(Module) => {
			quote! {
				/// Derived module tree.
				pub mod #Module {
					#Body
				}
			}
		},

		None => Body,
	};

	Ok(quote! {
		#(#Watch_Items)*

		#Emitted
	})
}

use quote::quote;
use syn::LitStr;

use crate::Tree::Contract::ModuleTreeDecl::Struct as ModuleTreeDecl;
use crate::Tree::Contract::TreeDirectory::Struct as TreeDirectory;
use crate::Tree::Emit::EmitModuleTree::Fn as EmitModuleTree;
use crate::Tree::Read::SameSurface::Fn as SameSurface;
use crate::Tree::Read::SurfaceRows::Fn as SurfaceRows;
use crate::Tree::Read::WalkModuleTree::Fn as WalkModuleTree;
