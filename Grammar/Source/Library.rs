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
//! - `ModuleTree!(Module?: <Ident>, Directory: "<dir>", Family?: "<prefix>",
//!   Surfaces?: "<file>") -> TokenStream`: scan `Directory` relative to the
//!   calling crate's manifest and emit the inline module tree with one
//!   `#[path]` leaf per `.rs` file, so no hand-authored module list is needed.
//!   When `Surfaces` names a Water-generated table, every implemented file's
//!   surface id must appear as a `Surface: "..."` row (filtered by `Family`); a
//!   method tile `<Family>/<Shape>/$<method>` is covered by its
//!   `<Family>/<Shape>` shape row. A missing row is a compile error. Emits
//!   `Implemented` and `Missing` surface lists plus `include_str!` watches for
//!   every scanned file and the data table. Rows are deduplicated by Surface,
//!   so a table that repeats `SURFACES` rows in its `NATIVE` handler table
//!   yields one row per distinct Surface.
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
//! - `ModuleTree!` derives only the module tree from the Source files; a tree
//!   whose children carry `cfg`/`macro_use` attributes stays hand-authored. New
//!   files need the build script's directory watch to trigger a rebuild.
//!
//! Crate root: `Grammar` declares the proc-macro entry points (`Closed_Forms`,
//! `Template` and `ModuleTree`) and their parse helpers.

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

/// One `ModuleTree!` declaration: the Source directory to scan and the Water
/// table its implemented files must be declared in.
struct ModuleTreeDecl {
	/// Optional wrapper module emitted around the derived tree.
	Module:Option<Ident>,

	/// Source directory scanned for `.rs` leaves, relative to the crate
	/// manifest.
	Directory:LitStr,

	/// Surface family prefix (`VSCodeAPI`, `ExtHostRPC`, `VSCode`).
	Family:Option<LitStr>,

	/// Optional Water-generated table whose `Surface: "..."` rows are the
	/// authored data the implemented files must appear in.
	Surfaces:Option<LitStr>,
}

impl Parse for ModuleTreeDecl {
	fn parse(Input:ParseStream) -> syn::Result<Self> {
		let mut Module:Option<Ident> = None;

		let mut Directory:Option<LitStr> = None;

		let mut Family:Option<LitStr> = None;

		let mut Surfaces:Option<LitStr> = None;

		while !Input.is_empty() {
			let Key:Ident = Input.parse()?;

			Input.parse::<Token![:]>()?;

			match Key.to_string().as_str() {
				"Module" => Module = Some(Input.parse()?),

				"Directory" => Directory = Some(Input.parse()?),

				"Family" => Family = Some(Input.parse()?),

				"Surfaces" => Surfaces = Some(Input.parse()?),

				Other => {
					return Err(syn::Error::new(
						Key.span(),
						format!("unknown ModuleTree key `{Other}`"),
					));
				},
			}

			if Input.peek(Token![,]) {
				let _Comma:Token![,] = Input.parse()?;
			}
		}

		let Directory = match Directory {
			Some(Each) => Each,

			None => {
				return Err(syn::Error::new(
					proc_macro2::Span::call_site(),
					"ModuleTree requires a `Directory`",
				));
			},
		};

		Ok(Self { Module, Directory, Family, Surfaces })
	}
}

/// One derived directory in a `ModuleTree!` expansion.
struct TreeDirectory {
	/// Child directories, sorted by module name.
	Directories:std::collections::BTreeMap<String, TreeDirectory>,

	/// Leaf files in this directory: `(module name, file name)`.
	Leaves:Vec<(String, String)>,
}

impl TreeDirectory {
	/// An empty directory node.
	fn New() -> Self {
		Self {
			Directories:std::collections::BTreeMap::new(),

			Leaves:Vec::new(),
		}
	}
}

/// Whether `Name` is a plain Rust identifier (not a raw identifier).
fn IsIdentifier(Name:&str) -> bool {
	!Name.is_empty()
		&& !Name.starts_with("r#")
		&& syn::parse_str::<Ident>(Name).is_ok()
}

/// Recursively derive `Node` from the `.rs` files under `Directory`, recording
/// each implemented surface id and each absolute file watch.
fn WalkModuleTree(
	Directory:&std::path::Path,

	Relative:&str,

	Family:&str,

	Node:&mut TreeDirectory,

	Implemented:&mut Vec<String>,

	Watches:&mut Vec<String>,
) -> syn::Result<()> {
	let Entries = match std::fs::read_dir(Directory) {
		Ok(Each) => Each,

		Err(Why) => {
			return Err(syn::Error::new(
				proc_macro2::Span::call_site(),
				format!("cannot read {}: {Why}", Directory.display()),
			));
		},
	};

	let mut Paths:Vec<std::path::PathBuf> =
		Entries.flatten().map(|Each| Each.path()).collect();

	Paths.sort();

	for Path in Paths {
		let Name = match Path.file_name().and_then(|Each| Each.to_str()) {
			Some(Each) => Each.to_string(),

			None => continue,
		};

		if Path.is_dir() {
			let Segment = Name.strip_prefix('$').unwrap_or(&Name);

			if !IsIdentifier(Segment) {
				return Err(syn::Error::new(
					proc_macro2::Span::call_site(),
					format!(
						"ModuleTree: directory `{}` is not a Rust identifier",
						Path.display()
					),
				));
			}

			let Child_Relative = match Relative.is_empty() {
				true => Name.clone(),

				false => format!("{Relative}/{Name}"),
			};

			let mut Child = TreeDirectory::New();

			WalkModuleTree(
				&Path,
				&Child_Relative,
				Family,
				&mut Child,
				Implemented,
				Watches,
			)?;

			if !Child.Directories.is_empty() || !Child.Leaves.is_empty() {
				Node.Directories.insert(Segment.to_string(), Child);
			}

			continue;
		}

		if Path.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		let Stem = match Path.file_stem().and_then(|Each| Each.to_str()) {
			Some(Each) => Each,

			None => continue,
		};

		let Module = Stem.strip_prefix('$').unwrap_or(Stem);

		if !IsIdentifier(Module) {
			return Err(syn::Error::new(
				proc_macro2::Span::call_site(),
				format!(
					"ModuleTree: file `{}` has no valid Rust module name",
					Path.display()
				),
			));
		}

		let Relative_File = match Relative.is_empty() {
			true => Name.clone(),

			false => format!("{Relative}/{Name}"),
		};

		let Surface_Path =
			Relative_File.strip_suffix(".rs").unwrap_or(&Relative_File);

		let Surface = match Family.is_empty() {
			true => Surface_Path.to_string(),

			false => format!("{Family}/{Surface_Path}"),
		};

		Implemented.push(Surface);

		Node.Leaves.push((Module.to_string(), Name));

		Watches.push(Path.to_string_lossy().to_string());
	}

	Ok(())
}

/// Every unique `Surface: "..."` row in a Water-generated table, filtered to
/// `Family` when it is non-empty.
///
/// The table repeats `SURFACES` rows inside its `NATIVE` handler table; one
/// row per distinct Surface is returned so `Implemented`/`Missing` count
/// unique surfaces only.
fn SurfaceRows(File:&std::path::Path, Family:&str) -> syn::Result<Vec<String>> {
	let Text = match std::fs::read_to_string(File) {
		Ok(Each) => Each,

		Err(Why) => {
			return Err(syn::Error::new(
				proc_macro2::Span::call_site(),
				format!("cannot read {}: {Why}", File.display()),
			));
		},
	};

	let mut Rows:Vec<String> = Vec::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		let Rest = match Trimmed.strip_prefix("Surface:") {
			Some(Each) => Each.trim(),

			None => continue,
		};

		let Rest = match Rest.strip_prefix('"') {
			Some(Each) => Each,

			None => continue,
		};

		let End = match Rest.find('"') {
			Some(Each) => Each,

			None => continue,
		};

		let Row = &Rest[..End];

		if Family.is_empty()
			|| Row == Family
			|| Row.starts_with(&format!("{Family}/"))
		{
			Rows.push(Row.to_string());
		}
	}

	Rows.sort();

	Rows.dedup();

	Ok(Rows)
}

/// Whether `Surface` is `Row` itself or a method tile of the shape `Row`
/// (`<Row>/$<method>`).
fn SameSurface(Row:&str, Surface:&str) -> bool {
	Row == Surface
		|| Surface.strip_prefix(Row).is_some_and(|Rest| Rest.starts_with("/$"))
}

/// Render `Node` as nested inline `pub mod` blocks with `#[path]` leaves.
fn EmitModuleTree(Node:&TreeDirectory) -> proc_macro2::TokenStream {
	let mut Out = proc_macro2::TokenStream::new();

	for (Name, Child) in &Node.Directories {
		let Ident = Ident::new(Name, proc_macro2::Span::call_site());

		let Body = EmitModuleTree(Child);

		Out.extend(quote! {
			/// Derived module directory.
			pub mod #Ident {
				#Body
			}
		});
	}

	for (Module, File) in &Node.Leaves {
		let Ident = Ident::new(Module, proc_macro2::Span::call_site());

		let File = LitStr::new(File, proc_macro2::Span::call_site());

		Out.extend(quote! {
			/// Derived module file.
			#[path = #File]
			pub mod #Ident;
		});
	}

	Out
}

/// Expand one `ModuleTree!` declaration.
fn ExpandModuleTree(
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

/// Derive a module tree from the Source files under `Directory`, checked
/// against the Water surface table when `Surfaces` is given.
///
/// ```ignore
/// Grammar::ModuleTree! {
///     Module: VSCodeAPI,
///     Directory: "Configuration/Source/VSCodeAPI",
///     Family: "VSCodeAPI",
///     Surfaces: "Configuration/Generated/Water/Surfaces.rs",
/// }
/// ```
///
/// Every `.rs` file becomes a `#[path]` leaf inside inline directory modules;
/// a file whose surface id is absent from `Surfaces` (filtered to `Family`,
/// with a `<Family>/<Shape>/$<method>` tile covered by its shape row) produces
/// a compile error. The expansion also carries `Implemented` and `Missing`
/// surface lists and `include_str!` watches for every scanned file and the
/// data table.
#[proc_macro]
pub fn ModuleTree(Input:TokenStream) -> TokenStream {
	let Decl = match syn::parse::<ModuleTreeDecl>(Input) {
		Ok(Each) => Each,

		Err(Why) => return Why.to_compile_error().into(),
	};

	match ExpandModuleTree(Decl) {
		Ok(Each) => Each.into(),

		Err(Why) => Why.to_compile_error().into(),
	}
}
