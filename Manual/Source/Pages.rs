//! # Manual::Pages: the semantic input identity and renderer of each manual output page
//!
//! ## Contract
//!
//! - `List(Catalog, Catalog_JSON) -> Result<Vec<Page>, String>`: one row per
//!   output file under `Documentation/Manual`, with the semantic input digest
//!   of exactly the catalog records, icon labels and authored template text
//!   that page renders from. The digest is independent of unrelated catalog
//!   records, so a change to one profile does not invalidate another profile
//!   page.
//! - `Render_Page(Catalog, Catalog_JSON, Page) -> Result<String, String>`:
//!   render one page through the existing `Manual::Render` owner; the JSON
//!   index returns the already-rendered catalog JSON.
//! - `Input_Digest(Catalog, Catalog_JSON) -> Result<String, String>`: the
//!   whole-manual stage input digest, covering the catalog JSON, the authored
//!   template map and the catalog metadata digest so template or metadata edits
//!   invalidate the tree cache.
//!
//! ## Limits
//!
//! - Owns page identity and dispatch only; rendering, paths and the JSON index
//!   stay in their existing owners.
//! - Semantic digests are computed before rendering; a page whose digest is
//!   unchanged is not rendered on a cache hit.

/// One manual output page, its semantic input digest and how to render it.
#[derive(Clone)]
pub struct Page {

	/// Output path relative to the Land root.
	pub At: String,

	/// Semantic digest of the page inputs.
	pub Digest: String,

	/// Page renderer selector.
	pub Kind: Kind,
}

/// The closed set of manual page renderers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {

	Index,

	Profiles,

	Flavors,

	Shells,

	Presets,

	Reactor,

	JSON,

	Profile(String),

	Flavor(String),

	Shell(String),
}

/// Every manual output page with its semantic input digest.
///
/// # Errors
///
/// Returns an error when a page payload cannot be serialised for its digest.
pub fn List(
	Catalog: &Catalog,

	Catalog_JSON: &str,
) -> Result<Vec<Page>, String> {

	let Version_Owned =
		format!("{}|{}", crate::Run::Generator, Catalog.Metadata_Digest);

	let Version = Version_Owned.as_str();

	let mut Pages: Vec<Page> = Vec::new();

	let All_Icons = Icons_Value(Catalog);

	let Catalog_Value = json!([
		&Catalog.Profiles,

		&Catalog.Flavors,

		&Catalog.Shells,

		&Catalog.Presets,

		&All_Icons
	]);

	Pages.push(Page::New(
		Paths::Readme,

		Kind::Index,

		Version,

		"Index",

		&JSON_Text(&Catalog_Value)?,

		Template_Source(Catalog, "Index"),
	));

	Pages.push(Page::New(
		Paths::Profiles,

		Kind::Profiles,

		Version,

		"Profiles",

		&JSON_Text(&json!([&Catalog.Profiles, &All_Icons]))?,

		Template_Source(Catalog, "Profiles"),
	));

	Pages.push(Page::New(
		Paths::Flavors,

		Kind::Flavors,

		Version,

		"Flavors",

		&JSON_Text(&json!([&Catalog.Flavors, &All_Icons]))?,

		Template_Source(Catalog, "Flavors"),
	));

	Pages.push(Page::New(
		Paths::Shells,

		Kind::Shells,

		Version,

		"Shells",

		&JSON_Text(&json!([&Catalog.Shells, &All_Icons]))?,

		Template_Source(Catalog, "Shells"),
	));

	Pages.push(Page::New(
		Paths::Presets,

		Kind::Presets,

		Version,

		"Presets",

		&JSON_Text(&json!([&Catalog.Presets]))?,

		Template_Source(Catalog, "Presets"),
	));

	let Reactor_Flavor = Catalog
		.Flavors
		.iter()
		.find(|Each| Each.Name == "Reactor")
		.and_then(|Each| Each.Overlay.clone());

	Pages.push(Page::New(
		Paths::Reactor,

		Kind::Reactor,

		Version,

		"Reactor",

		&JSON_Text(&json!([Icon_Value(Catalog, "reactor"), &Reactor_Flavor]))?,

		Template_Source(Catalog, "Reactor"),
	));

	Pages.push(Page::New(
		Paths::JSON,

		Kind::JSON,

		Version,

		"JSON",

		Catalog_JSON,

		"",
	));

	for Profile in &Catalog.Profiles {
		let Key = format!("Profiles/{}", Profile.Name);

		Pages.push(Page::New(
			Paths::Profile_Path(&Profile.Name),

			Kind::Profile(Profile.Name.clone()),

			Version,

			&Key,

			&JSON_Text(&json!([
				Profile,

				Icon_Value(Catalog, &Profile.IconKey)
			]))?,

			Template_Source(Catalog, &Key),
		));
	}

	for Flavor in &Catalog.Flavors {
		let Key = format!("Flavors/{}", Flavor.Name);

		Pages.push(Page::New(
			Paths::Flavor_Path(&Flavor.Name),

			Kind::Flavor(Flavor.Name.clone()),

			Version,

			&Key,

			&JSON_Text(&json!([Flavor, Icon_Value(Catalog, &Flavor.IconKey)]))?,

			Template_Source(Catalog, &Key),
		));
	}

	for Shell in &Catalog.Shells {
		let Key = format!("Shells/{}", Shell.Slug);

		Pages.push(Page::New(
			Paths::Shell_Path(&Shell.Name),

			Kind::Shell(Shell.Name.clone()),

			Version,

			&Key,

			&JSON_Text(&json!([Shell, Icon_Value(Catalog, &Shell.IconKey)]))?,

			Template_Source(Catalog, &Key),
		));
	}

	Ok(Pages)
}

impl Page {

	fn New(
		At: impl Into<String>,

		Kind: Kind,

		Version: &str,

		Key: &str,

		Payload: &str,

		Template: &str,
	) -> Self {
		let At = At.into();

		let Digest = Hosted::Stage::Digest_Parts(&[
			"land.manual-page/1",

			Version,

			Key,

			&At,

			Payload,

			Template,
		]);

		Page { At, Digest, Kind }
	}
}

/// Render one manual output page through the existing renderer owner.
///
/// # Errors
///
/// Returns an error when the page's catalog record is absent or the renderer
/// refuses the page.
pub fn Render_Page(
	Catalog: &Catalog,

	Catalog_JSON: &str,

	Page: &Page,
) -> Result<String, String> {

	match &Page.Kind {
		Kind::Index => Render::Index(Catalog),

		Kind::Profiles => Render::Profiles(Catalog),

		Kind::Flavors => Render::Flavors(Catalog),

		Kind::Shells => Render::Shells(Catalog),

		Kind::Presets => Render::Presets(Catalog),

		Kind::Reactor => Render::Reactor(Catalog),

		Kind::JSON => Ok(Catalog_JSON.to_string()),

		Kind::Profile(Name) => {
			let Profile = Catalog
				.Profiles
				.iter()
				.find(|Each| &Each.Name == Name)
				.ok_or_else(|| {
					format!(
						"manual page {}: profile {Name} is missing",

						Page.At
					)
				})?;

			Render::Profile(Catalog, Profile)
		},

		Kind::Flavor(Name) => {
			let Flavor = Catalog
				.Flavors
				.iter()
				.find(|Each| &Each.Name == Name)
				.ok_or_else(|| {
					format!("manual page {}: flavor {Name} is missing", Page.At)
				})?;

			Render::Flavor(Catalog, Flavor)
		},

		Kind::Shell(Name) => {
			let Shell = Catalog
				.Shells
				.iter()
				.find(|Each| &Each.Name == Name)
				.ok_or_else(|| {
				format!("manual page {}: shell {Name} is missing", Page.At)
			})?;

			Render::Shell(Catalog, Shell)
		},
	}
}

/// Number of rendered manual pages in one catalog: the seven fixed pages plus
/// one profile, flavor and shell page per catalog record.
pub fn Page_Count(Catalog: &Catalog) -> u64 {

	(7 + Catalog.Profiles.len() + Catalog.Flavors.len() + Catalog.Shells.len())

		as u64
}

/// The whole-manual stage input digest: catalog JSON, the authored template
/// map and the metadata digest, so template or metadata edits invalidate the
/// recorded tree.
///
/// # Errors
///
/// Returns an error when the template map cannot be serialised.
pub fn Input_Digest(
	Catalog: &Catalog,

	Catalog_JSON: &str,
) -> Result<String, String> {

	let Templates = JSON_Text(&Catalog.Templates)?;

	Ok(Hosted::Stage::Digest_Parts(&[
		"land.manual-input/1",

		&Hosted::Stage::Digest_Text(Catalog_JSON),

		&Hosted::Stage::Digest_Text(&Templates),

		&Catalog.Metadata_Digest,
	]))
}

fn JSON_Text<T: serde::Serialize>(Value: &T) -> Result<String, String> {

	serde_json::to_string(Value)
		.map_err(|Why| format!("manual page digest: {Why}"))
}

fn Template_Source<'a>(Catalog: &'a Catalog, Key: &str) -> &'a str {

	Catalog
		.Templates
		.get(Key)
		.map(String::as_str)
		.unwrap_or_else(|| Text::Defaults::Fn(Key))
}

fn Icons_Value(Catalog: &Catalog) -> Value {

	Value::Array(Catalog.Icons.iter().map(Icon_Record).collect())
}

fn Icon_Value(Catalog: &Catalog, Key: &str) -> Value {

	Catalog
		.Icons
		.iter()
		.find(|Each| Each.Key == Key)
		.map(Icon_Record)
		.unwrap_or(Value::Null)
}

fn Icon_Record(Icon: &IconEntry) -> Value {

	json!([Icon.Key, Icon.Label, Icon.Accent, Icon.Source])
}

/// Validates one Page row: At is required.
pub fn Validate_Page(Body: &Page) -> Result<(), String> {

	if Body.At.trim().is_empty() {
		return Err(String::from("ManualPage: At is required"));
	}

	Ok(())
}

// Canonical ManualPage Container kind (`Body = Page`).
Carrier::Define_Container_Kind!(
	PageKind,

	"ManualPage",

	Page,

	Columns = ["At", "Digest", "Kind"],

	Validate = Validate_Page
);

/// Canonical Container row for one Page.
pub type PageContainer = Carrier::Row<PageKind>;

impl Page {

	/// Wraps this Page row as one canonical Container row.
	pub fn As_Container(&self) -> PageContainer {
		PageContainer::From_Body(
			format!("ManualPage:{}", self.At),

			self.clone(),
		)
	}
}

use serde_json::{Value, json};

use crate::{
	Model::{Catalog, IconEntry},
	Paths,
	Render,
	Text,
};
