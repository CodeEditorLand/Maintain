//! # Grammar: Maintain's own proc macros
//!
//! ## Contract
//!
//! - `Closed_Forms!(Class("name" => "help", ...), ...) -> TokenStream`: expand
//!   `Action`, `Form`, `FORMS`, per-class `FORMS_<CLASS>` consts, `Classify`,
//!   `Has` and `Help`.
//! - `Template!(Model: <Path>, Render: <Path>) -> TokenStream`: scan every
//!   Element's `Source/Template.rs` (falling back to legacy `Template.rs`)
//!   relative to the calling crate's parent directory and emit `pub mod
//!   <Element>`, `Names`, `Emoji`, `Render` and `include_str!` watches.
//! - `MUST` prefer `Template.rs` over `Source/Template.rs` when both exist
//!   (mechanism: `if Legacy.is_file()`).
//! - `MUST` emit a compile error naming the file for a missing/unreadable
//!   template or an invalid Rust file (mechanism:
//!   `syn::Error::to_compile_error`).
//! - Refuses a malformed `Closed_Forms!` declaration or a malformed `Template!`
//!   declaration (mechanism: `syn::parse` error converted to a compile error).
//!
//! ## Limits
//!
//! - Maintain-local macros only; nothing is shared through a separate
//!   proc-macro crate.
//! - `Template!` does not write files; it only expands code at compile time.
//! - Does not guarantee a rebuild when a new Element directory appears unless
//!   an existing `include_str!` watch changes.
//!
//! Crate root: `Grammar` declares the two proc-macro entry points and their
//! parse helpers.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use proc_macro::TokenStream;
use quote::quote;
use syn::{
	Ident,
	LitStr,
	Token,
	parse::{Parse, ParseStream},
};

/// One class of closed forms: `Class("name" => "help", ...)`.
struct FormClass {
	/// The action name the class generates.
	Class:Ident,

	/// Each form name paired with its help text, in source order.
	Rows:Vec<(String, String)>,
}

impl Parse for FormClass {
	fn parse(Input:ParseStream) -> syn::Result<Self> {
		let Class:Ident = Input.parse()?;

		let Content;

		syn::parenthesized!(Content in Input);

		let mut Rows:Vec<(String, String)> = Vec::new();

		while !Content.is_empty() {
			let Name:LitStr = Content.parse()?;

			let _Arrow:Token![=>] = Content.parse()?;

			let Help:LitStr = Content.parse()?;

			Rows.push((Name.value(), Help.value()));

			if Content.peek(Token![,]) {
				let _Comma:Token![,] = Content.parse()?;
			}
		}

		Ok(Self { Class, Rows })
	}
}

/// One `Closed_Forms!` declaration: every class, in source order.
struct ClosedDecl {
	/// The declared classes, in source order.
	Forms:Vec<FormClass>,
}

impl Parse for ClosedDecl {
	fn parse(Input:ParseStream) -> syn::Result<Self> {
		let mut Forms:Vec<FormClass> = Vec::new();

		while !Input.is_empty() {
			Forms.push(Input.parse()?);

			if Input.peek(Token![,]) {
				let _Comma:Token![,] = Input.parse()?;
			}
		}

		Ok(Self { Forms })
	}
}

/// Uppercase the first ASCII character of `Name`; an acronym command name
/// keeps its fully cased spelling (`ipc` -> `IPC`).
fn Pascal(Name:&str) -> String {
	match Name {
		"ipc" => return String::from("IPC"),

		_ => {},
	}

	let mut Chars = Name.chars();

	match Chars.next() {
		Some(First) => {
			format!("{}{}", First.to_ascii_uppercase(), Chars.as_str())
		},

		None => String::new(),
	}
}

/// Declare the closed Console command grammar: `Action`, `Form`, `FORMS`,
/// per-class `FORMS_<CLASS>` consts, `Classify`, `Has` and `Help`.
///
/// A declaration is `Class("name" => "help", ...)`. A malformed declaration
/// produces a compile error (mechanism: `syn::parse` error converted with
/// `to_compile_error`).
#[proc_macro]
pub fn Closed_Forms(Input:TokenStream) -> TokenStream {
	let Decl = match syn::parse::<ClosedDecl>(Input) {
		Ok(Each) => Each,

		Err(Why) => return Why.to_compile_error().into(),
	};

	let Form_Classes:Vec<Ident> =
		Decl.Forms.iter().map(|Class| Class.Class.clone()).collect();

	let Form_Variants:Vec<Ident> = Decl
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

	let Form_Rows:Vec<proc_macro2::TokenStream> = Decl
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

	let Form_Names:Vec<proc_macro2::TokenStream> = Decl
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

	let Form_Actions:Vec<proc_macro2::TokenStream> = Decl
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

	let Form_Match:Vec<proc_macro2::TokenStream> = Decl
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

	let Class_Consts:Vec<proc_macro2::TokenStream> = Decl
		.Forms
		.iter()
		.map(|Class| {
			let Const = Ident::new(
				&format!("FORMS_{}", Class.Class.to_string().to_uppercase()),
				proc_macro2::Span::call_site(),
			);

			let Rows_Tokens:Vec<proc_macro2::TokenStream> = Class
				.Rows
				.iter()
				.map(|(Name, Help)| quote!((#Name, #Help)))
				.collect();

			quote! {
				pub const #Const:&[(&str, &str)] = &[#(#Rows_Tokens),*];
			}
		})
		.collect();

	let Form_Help:Vec<proc_macro2::TokenStream> = Decl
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
			let mut Out = Hosted::Text::Builder::New();

			Out.Line("commands:");

			#(#Form_Help)*

			Out.Finish()
		}
	}
	.into()
}

/// One `Template!` declaration: the calling crate's model and renderer paths.
struct TemplateDecl {
	/// The model type the generated `Render` takes by reference.
	Model:syn::Path,

	/// The renderer function each Element module calls.
	Render:syn::Path,
}

impl syn::parse::Parse for TemplateDecl {
	fn parse(Input:syn::parse::ParseStream) -> syn::Result<Self> {
		let Model = TemplatePath(Input, "Model")?;

		Input.parse::<syn::Token![,]>()?;

		let Render = TemplatePath(Input, "Render")?;

		let _ = Input.parse::<Option<syn::Token![,]>>()?;

		if !Input.is_empty() {
			return Err(
				Input.error("unexpected tokens after the Template declaration")
			);
		}

		Ok(Self { Model, Render })
	}
}

/// Read one named path of a `Template!` declaration.
fn TemplatePath(
	Input:syn::parse::ParseStream,

	Wanted:&str,
) -> syn::Result<syn::Path> {
	let Key:syn::Ident = Input.parse()?;

	if Key != Wanted {
		return Err(syn::Error::new(
			Key.span(),
			format!("expected `{Wanted}`"),
		));
	}

	Input.parse::<syn::Token![:]>()?;

	Input.parse()
}

/// Collect every Element's exported template into one compile-time registry.
///
/// The calling crate names its model type and its one renderer:
///
/// ```ignore
/// Grammar::Template! {
///     Model: crate::Template::Model::Struct,
///     Render: crate::Template::Render::Fn,
/// }
/// ```
///
/// The macro scans `../<Element>/Source/Template.rs` relative to the calling
/// crate's manifest directory (the `Element/` directory), falling back to the
/// legacy `../<Element>/Template.rs` while Elements migrate, parses each file
/// with `syn::parse_file` and emits `pub mod <Element> { ... }`, `Names`,
/// `Emoji(Name)` and `Render(Name, Model)`. Each file's bytes are also pulled
/// in with `include_str!`, so Cargo rebuilds when an Element edits its
/// template.
///
/// A malformed declaration, a missing or unreadable template file, or a file
/// that is not valid Rust produces a compile error naming the file
/// (mechanism: `syn::Error::to_compile_error`).
#[proc_macro]
pub fn Template(Input:TokenStream) -> TokenStream {
	let Declaration = match syn::parse::<TemplateDecl>(Input) {
		Ok(Each) => Each,

		Err(Why) => return Why.to_compile_error().into(),
	};

	let Root = match std::env::var("CARGO_MANIFEST_DIR") {
		Ok(Each) => std::path::PathBuf::from(Each),

		Err(Why) => {
			return syn::Error::new(
				proc_macro2::Span::call_site(),
				format!("CARGO_MANIFEST_DIR unavailable: {Why}"),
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

		let Name = match Directory.file_name().and_then(|Each| Each.to_str()) {
			Some(Each) => Each.to_string(),

			None => continue,
		};

		Found.push((Name, File));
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
		let Text = match std::fs::read_to_string(File) {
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
