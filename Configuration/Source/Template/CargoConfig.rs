//! # Template::CargoConfig: the one Topcoat view for every `.cargo/config.toml`
//!
//! ## Contract
//!
//! - `MUST` read the shared source from `CargoConfig/Head.toml` and
//!   `CargoConfig/Tail.toml` through `include_str!`; this module only parses,
//!   merges and renders (mechanism: `include_str!` + `toml_edit::DocumentMut`).
//! - `Template(<Text>) -> impl View + use<>`: renders the composed Cargo config
//!   through `view!`.
//! - `Text(<Hot>) -> Result<String, String>`: parses the shared source files
//!   and `Hot` with `toml_edit`, merges the per-Element hot-crate tables into
//!   `[profile.dev.package]`, appends the shared tail tables and renders the
//!   document.
//! - `Write(<LandRoot>, <DryRun>) -> Result<bool, String>`: projects the
//!   composed document onto `<LandRoot>/.cargo/config.toml` and every existing
//!   `<LandRoot>/Element/<Name>/.cargo/config.toml`, preserving each Element's
//!   hot-crate tables.
//! - `MUST NOT` embed TOML text in this file: the source lives in the sibling
//!   `.toml` files (mechanism: `include_str!` only).
//!
//! ## Limits
//!
//! - Preserves only `[profile.dev.package.<hot>]` tables from an existing
//!   Element config; other per-Element divergence is normalized to the shared
//!   source.
//! - Does not create `.cargo/config.toml` for Elements that do not already have
//!   one.

use std::path::Path;

use toml_edit::{DocumentMut, Item, Table, TableLike};
use topcoat::{
	context::Cx,
	view::{Unescaped, View, view},
};

/// The shared head source, before the per-Element hot-crate tables.
const Head:&str = include_str!("CargoConfig/Head.toml");

/// The shared tail source, from `[profile.release]` to the end.
const Tail:&str = include_str!("CargoConfig/Tail.toml");

/// Parse a TOML source with `toml_edit`, preserving comments and ordering.
fn Parse(Source:&str, Label:&str) -> Result<DocumentMut, String> {
	Source.parse::<DocumentMut>().map_err(|Cause| format!("{Label}: {Cause}"))
}

/// Compose the parsed head, `Hot` tables and parsed tail as TOML text.
fn Compose(Hot:&str) -> Result<String, String> {
	let HeadDocument = Parse(Head, "CargoConfig/Head.toml")?;

	let TailDocument = Parse(Tail, "CargoConfig/Tail.toml")?;

	let mut Rendered = HeadDocument.to_string();

	if !Hot.trim().is_empty() {
		let HotDocument = Parse(Hot, "hot crates")?;

		let HotText = HotDocument.to_string();

		let HotText = HotText.trim_start_matches('\n');

		Rendered.push_str(HotText);

		if !HotText.ends_with("\n\n") {
			Rendered.push('\n');
		}
	}

	Rendered.push_str(&TailDocument.to_string());

	Ok(Rendered)
}

/// Render the composed Cargo config through Topcoat.
pub fn Template(Text:String) -> impl View + use<> {
	let cx = Cx::new();

	view! {
		(Unescaped::new_unchecked(Text))
	}
}

/// Compose the shared head, `Hot` tables and shared tail into one TOML text.
///
/// # Errors
///
/// Returns an error when a TOML source cannot be parsed.
pub fn Text(Hot:&str) -> Result<String, String> { Compose(Hot) }

/// Extract `[profile.dev.package.<hot>]` tables from an existing config.
fn HotOf(Existing:&str) -> Result<Option<String>, String> {
	let ExistingDocument = Parse(Existing, "existing .cargo/config.toml")?;

	let Some(Packages) = ExistingDocument
		.get("profile")
		.and_then(Item::as_table)
		.and_then(|Profile| Profile.get("dev"))
		.and_then(Item::as_table)
		.and_then(|Dev| Dev.get("package"))
		.and_then(Item::as_table)
	else {
		return Ok(None);
	};

	let mut Hot = DocumentMut::new();

	let mut Profile = Table::new();

	let mut Dev = Table::new();

	let mut Package = Table::new();

	Profile.set_implicit(true);

	Dev.set_implicit(true);

	Package.set_implicit(true);

	for (Key, Item) in Packages.iter() {
		if Key == "*" {
			continue;
		}

		Package.insert(Key, Item.clone());
	}

	if Package.is_empty() {
		return Ok(None);
	}

	Dev.insert("package", Item::Table(Package));

	Profile.insert("dev", Item::Table(Dev));

	Hot.insert("profile", Item::Table(Profile));

	Ok(Some(Hot.to_string()))
}

/// Project the shared Cargo config onto the root and existing Element configs.
///
/// # Errors
///
/// Returns an error when a source cannot be parsed, an existing file cannot be
/// read, or a write fails.
pub fn Write(LandRoot:&Path, DryRun:bool) -> Result<bool, String> {
	let mut Targets:Vec<std::path::PathBuf> =
		vec![LandRoot.join(".cargo/config.toml")];

	let ElementRoot = LandRoot.join("Element");

	for Entry in Hosted::Walk::Entries(&ElementRoot) {
		let Name = Entry.file_name().and_then(|Each| Each.to_str());

		if !Entry.is_dir() || Name.unwrap_or("").starts_with('.') {
			continue;
		}

		let Config = Entry.join(".cargo/config.toml");

		if Config.is_file() {
			Targets.push(Config);
		}
	}

	let mut Changed = false;

	for Target in Targets {
		let Existing = match std::fs::read_to_string(&Target) {
			Ok(Each) => Some(Each),

			Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => None,

			Err(Cause) => {
				return Err(format!("{}: {Cause}", Target.display()));
			},
		};

		let Hot = match Existing.as_deref() {
			Some(Text) => HotOf(Text)?,

			None => None,
		};

		let Text = Text(Hot.as_deref().unwrap_or(""))?;

		if Existing.as_deref() == Some(Text.as_str()) {
			continue;
		}

		Changed = true;

		if DryRun {
			continue;
		}

		Hosted::File::Write_Changed(&Target, &Text)
			.map_err(|Each| format!("{}: {Each}", Target.display()))?;
	}

	Ok(Changed)
}
