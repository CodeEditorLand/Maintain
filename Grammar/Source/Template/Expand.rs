//! # Grammar::Template::Expand: expand one `Template!` declaration
//!
//! ## Contract
//!
//! - `Fn(Input:TokenStream) -> TokenStream`: scan every Element's
//!   `Source/Template.rs` (falling back to legacy `Template.rs`) and emit the
//!   template registry.
//!
//! ## Limits
//!
//! - One leaf of `Grammar::Template`; the parent module owns the shared
//!   contract.

/// Expand one `Template!` declaration.
pub(crate) fn Fn(Input:TokenStream) -> TokenStream {

	let Declaration = match syn::parse::<TemplateDecl>(Input) {
		Ok(Each) => Each,

		Err(Why) => return Why.to_compile_error().into(),
	};

	let Root = match Hosted::Environment::Read::String("CARGO_MANIFEST_DIR") {
		Some(Each) => std::path::PathBuf::from(Each),

		None => {
			return syn::Error::new(
				proc_macro2::Span::call_site(),

				"CARGO_MANIFEST_DIR unavailable",
			)
			.to_compile_error()
			.into();
		},
	};

	let Parent = Root.join("..");

	let Entries = match std::fs::read_dir(&Parent) {
		Ok(Each) => Each,

		Err(Why) => {
			return syn::Error::new(
				proc_macro2::Span::call_site(),

				format!("cannot read {}: {Why}", Parent.display()),
			)
			.to_compile_error()
			.into();
		},
	};

	let mut Found:Vec<(String, std::path::PathBuf)> = Vec::new();

	for Entry in Entries.flatten() {
		let Directory = Entry.path();

		if !Directory.is_dir() {
			continue;
		}

		let Current = Directory.join("Source/Template.rs");

		let Legacy = Directory.join("Template.rs");

		// A migrated Element has only `Source/Template.rs`; an Element with
		// both keeps its legacy card at the crate root and a module index at
		// `Source/Template.rs`, so the legacy card wins while it exists.
		let File = if Legacy.is_file() { Legacy } else { Current };

		if !File.is_file() {
			continue;
		}

		Found.push((
			match Directory.file_name().and_then(|Each| Each.to_str()) {
				Some(Each) => Each.to_string(),

				None => continue,
			},

			File,
		));
	}

	Found.sort_by(|A, B| A.0.cmp(&B.0));

	let Model = &Declaration.Model;

	let Render = &Declaration.Render;

	let mut Modules = Vec::new();

	let mut Watches = Vec::new();

	let mut Names = Vec::new();

	let mut Emojis = Vec::new();

	let mut Renders = Vec::new();

	for (Name, File) in &Found {
		let Text = match Hosted::Scan::File::Text(File) {
			Ok(Each) => Each,

			Err(Why) => {
				return syn::Error::new(
					proc_macro2::Span::call_site(),

					format!("cannot read {}: {Why}", File.display()),
				)
				.to_compile_error()
				.into();
			},
		};

		let Parsed = match syn::parse_file(&Text) {
			Ok(Each) => Each,

			Err(Why) => {
				return syn::Error::new(
					proc_macro2::Span::call_site(),

					format!("{}: {Why}", File.display()),
				)
				.to_compile_error()
				.into();
			},
		};

		let Ident = syn::Ident::new(Name, proc_macro2::Span::call_site());

		let Literal = syn::LitStr::new(Name, proc_macro2::Span::call_site());

		let Path = syn::LitStr::new(
			&File.to_string_lossy(),

			proc_macro2::Span::call_site(),
		);

		let Items = Parsed.items;

		Modules.push(quote! {
			#[allow(dead_code)]
			pub mod #Ident {
				#(#Items)*
			}
		});

		Watches.push(quote! {
			const _:&str = include_str!(#Path);
		});

		Names.push(quote! { #Literal });

		Emojis.push(quote! { #Literal => Some(#Ident::Emoji) });

		Renders.push(quote! { #Literal => #Render(#Ident::Template(Model)) });
	}

	quote! {
		#(#Watches)*

		#(#Modules)*

		pub const Names:&[&str] = &[#(#Names),*];

		pub fn Emoji(Name:&str) -> Option<&'static str> {
			match Name {
				#(#Emojis,)*

				_ => None,
			}
		}

		pub fn Render(Name:&str, Model:&#Model) -> Result<String, String> {
			match Name {
				#(#Renders,)*

				Other => Err(format!(
					"template: no Element exports a template for {Other}"
				)),
			}
		}
	}
	.into()
}

use proc_macro::TokenStream;

use quote::quote;

use super::TemplateDecl::TemplateTemplateDecl as TemplateDecl;
