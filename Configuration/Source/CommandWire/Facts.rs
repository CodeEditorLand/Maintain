//! # CommandWire::Facts: canonical authored inputs and their parsers
//!
//! ## Contract
//!
//! - `Inputs` lists every direct input in fingerprint order: the five
//!   command table files `Derivation::ReactorDescriptors::Derive_All` reads for
//!   its ReactorCommands/ReactorDomainCommands tables (Common channel table,
//!   priority table, Store vocabulary module tree, both descriptor row tables)
//!   and the two
//!   typed command enum declarations (`CommandRuntime/Command/File.rs` and
//!   `CommandRuntime/Command/Domain.rs`).
//! - `Read_Input` reads one file input relative to the Land root; a missing or
//!   unreadable file is a refusal naming the path.
//! - `Parse_Variants` parses the `pub enum Enum` declaration of one command
//!   enum declaration file with `syn` and returns each variant's name, whether
//!   it carries fields, and the canonical wire documented in the first
//!   backticked token of its doc comment (`/// \`commands:execute\` - ...`). A
//!   variant without a documented wire is a refusal, never a silently skipped
//!   variant.
//!
//! ## Limits
//!
//! - The documented wire is the typed command enum's authored wire fact; the
//!   generator cross-checks it against the derived `Channel::AsStr()` row wire,
//!   so a drifted doc comment fails the derivation instead of emitting bytes.

use std::path::Path;

/// Canonical repository-relative inputs, in fingerprint order.
pub const Inputs: &[&str] = &[
	"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
	"Element/Common/Configuration/Source/Workbench/IPC/Channel/Priority/Priority.rs",
	"Element/Mountain/Configuration/Source/IPC/CommandRuntime/Command/File.rs",
	"Element/Mountain/Configuration/Source/IPC/CommandDescriptor/FileRows.rs",
	"Element/Mountain/Configuration/Source/IPC/CommandRuntime/Command/Domain.rs",
	"Element/Mountain/Configuration/Source/IPC/CommandDescriptor/DomainRows.rs",
	"Substrate/Store/Source/Foundation/Vocabulary",
];

/// One typed command-enum variant parsed from a command enum declaration file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variant {
	/// Rust variant name.
	pub Name: String,

	/// Whether the variant carries named fields (`Self::Variant { .. }`).
	pub Has_Fields: bool,

	/// Canonical wire documented in the variant's doc comment.
	pub Wire: String,
}

/// Read one canonical input relative to the Land root.
///
/// # Errors
///
/// Returns a refusal naming the path when the file cannot be read.
pub fn Read_Input(Root: &Path, Relative: &str) -> Result<String, String> {
	let At = Root.join(Relative);

	Hosted::Scan::File::Text(&At)
		.map(|Text| Text.to_string())
		.map_err(|Why| format!("{}: {Why}", At.display()))
}

/// Parse the `pub enum Enum` declaration of one command enum declaration file.
///
/// # Errors
///
/// Returns a refusal when the source does not parse, declares no `Enum`, has
/// no variants, or has a variant without a documented backticked wire.
pub fn Parse_Variants(
	Source: &str,

	Label: &str,
) -> Result<Vec<Variant>, String> {
	let File =
		syn::parse_file(Source).map_err(|Why| format!("{Label}: {Why}"))?;

	for Item in &File.items {
		let syn::Item::Enum(Declared) = Item else {
			continue;
		};

		if Declared.ident != "Enum" {
			continue;
		}

		let mut Out: Vec<Variant> = Vec::new();

		for Variant in &Declared.variants {
			let Name = Variant.ident.to_string();

			let Has_Fields = !matches!(Variant.fields, syn::Fields::Unit);

			let Wire = Doc_Wire(&Variant.attrs).ok_or_else(|| {
				format!(
					"{Label}: enum Enum variant `{Name}` has no doc comment \
					 starting with a backticked wire"
				)
			})?;

			Out.push(Variant { Name, Has_Fields, Wire });
		}

		if Out.is_empty() {
			return Err(format!("{Label}: enum Enum declares no variants"));
		}

		return Ok(Out);
	}

	Err(format!("{Label}: enum Enum not found"))
}

/// First backticked token of the variant's first doc comment line.
fn Doc_Wire(Attrs: &[syn::Attribute]) -> Option<String> {
	for Attr in Attrs {
		if !Attr.path().is_ident("doc") {
			continue;
		}

		let syn::Meta::NameValue(Pair) = &Attr.meta else {
			continue;
		};

		let syn::Expr::Lit(Literal) = &Pair.value else {
			continue;
		};

		let syn::Lit::Str(Text) = &Literal.lit else {
			continue;
		};

		let Value = Text.value();

		let Rest = Value.trim().strip_prefix('`')?;

		let End = Rest.find('`')?;

		let Wire = &Rest[..End];

		if Wire.is_empty() {
			return None;
		}

		return Some(Wire.to_string());
	}

	None
}
