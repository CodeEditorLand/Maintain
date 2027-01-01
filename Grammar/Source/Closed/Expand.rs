//! # Grammar::Closed::Expand: expand one `Closed_Forms!` declaration
//!
//! ## Contract
//!
//! - `Fn(Input:TokenStream) -> TokenStream`: emit `Action`, `Form`, `FORMS`,
//!   per-class `FORMS_<CLASS>` consts, `Classify`, `Has` and `Help`.
//!
//! ## Limits
//!
//! - One leaf of `Grammar::Closed`; the parent module owns the shared contract.

/// Expand one `Closed_Forms!` declaration.
pub(crate) fn Fn(Input: TokenStream) -> TokenStream {
	let Decl = match syn::parse::<ClosedDecl>(Input) {
		Ok(Each) => Each,

		Err(Why) => return Why.to_compile_error().into(),
	};

	let Form_Classes: Vec<Ident> =
		Decl.Forms.iter().map(|Class| Class.Class.clone()).collect();

	let Form_Variants: Vec<Ident> = Decl
		.Forms
		.iter()
		.flat_map(|Class| {
			Class
				.Rows
				.iter()
				.map(|(Name, _)| {
					Ident::new(&Pascal(Name), proc_macro2::Span::call_site())
				})
				.collect::<Vec<_>>()
		})
		.collect();

	let Form_Rows: Vec<proc_macro2::TokenStream> = Decl
		.Forms
		.iter()
		.flat_map(|Class| {
			let Class_Ident = &Class.Class;

			Class
				.Rows
				.iter()
				.map(
					move |(Name, Help)| quote!((#Name, Action::#Class_Ident, #Help)),
				)
				.collect::<Vec<_>>()
		})
		.collect();

	let Form_Names: Vec<proc_macro2::TokenStream> = Decl
		.Forms
		.iter()
		.flat_map(|Class| {
			Class
				.Rows
				.iter()
				.map(|(Name, _)| {
					let Variant = Ident::new(
						&Pascal(Name),
						proc_macro2::Span::call_site(),
					);

					quote! { Form::#Variant => #Name, }
				})
				.collect::<Vec<_>>()
		})
		.collect();

	let Form_Actions: Vec<proc_macro2::TokenStream> = Decl
		.Forms
		.iter()
		.flat_map(|Class| {
			let Class_Ident = &Class.Class;

			Class
				.Rows
				.iter()
				.map(move |(Name, _)| {
					let Variant = Ident::new(
						&Pascal(Name),
						proc_macro2::Span::call_site(),
					);

					quote! { Form::#Variant => Action::#Class_Ident, }
				})
				.collect::<Vec<_>>()
		})
		.collect();

	let Form_Match: Vec<proc_macro2::TokenStream> = Decl
		.Forms
		.iter()
		.flat_map(|Class| {
			Class
				.Rows
				.iter()
				.map(|(Name, _)| {
					let Variant = Ident::new(
						&Pascal(Name),
						proc_macro2::Span::call_site(),
					);

					quote! { #Name => Some(Form::#Variant), }
				})
				.collect::<Vec<_>>()
		})
		.collect();

	let Class_Consts: Vec<proc_macro2::TokenStream> = Decl
		.Forms
		.iter()
		.map(|Class| {
			let Const = Ident::new(
				&format!("FORMS_{}", Class.Class.to_string().to_uppercase()),
				proc_macro2::Span::call_site(),
			);

			let Rows_Tokens: Vec<proc_macro2::TokenStream> = Class
				.Rows
				.iter()
				.map(|(Name, Help)| quote!((#Name, #Help)))
				.collect();

			quote! {
				pub const #Const:&[(&str, &str)] = &[#(#Rows_Tokens),*];
			}
		})
		.collect();

	let Form_Help: Vec<proc_macro2::TokenStream> = Decl
		.Forms
		.iter()
		.flat_map(|Class| {
			Class
				.Rows
				.iter()
				.map(
					|(Name, Help)| quote!(Out.Line(&format!("  {:<34} {}", #Name, #Help));),
				)
				.collect::<Vec<_>>()
		})
		.collect();

	quote! {
		#[derive(Clone, Copy, PartialEq, Eq, Debug)]
		pub enum Action {
			#(#Form_Classes),*
		}

		impl Action {
			pub fn Name(self) -> &'static str {
				match self {
					#(Action::#Form_Classes => stringify!(#Form_Classes)),*
				}
			}
		}

		#[derive(Clone, Copy, PartialEq, Eq, Debug)]
		pub enum Form {
			#(#Form_Variants),*
		}

		impl Form {
			pub fn Name(self) -> &'static str {
				match self {
					#(#Form_Names)*
				}
			}

			pub fn Action(self) -> Action {
				match self {
					#(#Form_Actions)*
				}
			}
		}

		pub const FORMS:&[(&str, Action, &str)] = &[#(#Form_Rows),*];

		#(#Class_Consts)*

		pub fn Classify(Form:&str) -> Option<Form> {
			match Form {
				#(#Form_Match)*

				_ => None,
			}
		}

		pub fn Has(Form:&str) -> bool {
			Classify(Form).is_some()
		}

		pub fn Help() -> String {
			let mut Out = Hosted::Text::Builder::TextBuilderRow::New();

			Out.Line("commands:");

			#(#Form_Help)*

			Out.Finish()
		}
	}
	.into()
}

use proc_macro::TokenStream;
use quote::quote;
use syn::Ident;

use super::{ClosedDecl::ClosedClosedDecl as ClosedDecl, Pascal::Fn as Pascal};
