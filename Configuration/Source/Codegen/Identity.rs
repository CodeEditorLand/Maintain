//! # Codegen::Identity: the typed identity a product document yields
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read `product.json`,
//!   render the one TypeScript identity module through the TypeScript machine
//!   over the authored `ProductIdentity.ts` head, copy the document to the five
//!   `Destination` paths, and return whether any output changed.
//! - `MUST` read the one `product.json` through `Product::Read` (mechanism:
//!   single reader call).
//! - `MUST` write only when the bytes on disk differ from the produced bytes
//!   (mechanism: `Differs` / `Write_Changed`).
//! - Refuses a missing or non-string required field among the eight
//!   (`applicationName`, `commit`, `dataFolderName`, `nameLong`, `nameShort`,
//!   `serverApplicationName`, `urlProtocol`, `version`) (mechanism:
//!   `Enum::Manifest` from `Required`).
//! - Refuses a write in `DryRun`: the flag prints the comparison and returns
//!   before the write arm (mechanism: `match DryRun`).
//!
//! ## Limits
//!
//! - Does not validate optional fields: a non-string optional value is treated
//!   as absent by `Optional`.
//! - Does not verify the generated TypeScript compiles.
//! - Does not create a missing destination directory beyond what
//!   `Hosted::File::Write_Changed*` does.
//!
//! Implementation detail: `Types`, `Destination`, `Resolve`, `Required`,
//! `Optional`, `Render`, `Constant`, `Pretty`, `Differs`, `Write` and `Copy`
//! are used by `Fn` alone.

use std::{fs, path::Path};

use Syntactic::TypeScript::Model::{Kind, Module, Patch, Section, Value};

use crate::{
	Codegen::{Emit, Product, Show},
	Runtime::Error::{Enum, Result::Type},
};

/// The provenance producer stamped on every identity file this generator
/// writes.
const Producer:&str = "Maintain Codegen Identity";

/// The authored `ProductIdentity.ts` head the TypeScript module starts with.
const Head:&str = include_str!("ProductIdentity.ts");

/// The typed identity constants a product document yields.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The short display name.
	pub NameShort:String,

	/// The long display name.
	pub NameLong:String,

	/// The filesystem-safe application name.
	pub ApplicationName:String,

	/// The user data folder name.
	pub DataFolderName:String,

	/// The semver version string.
	pub Version:String,

	/// The build commit hash.
	pub Commit:String,

	/// The release quality, when the document names one.
	pub Quality:Option<String>,

	/// The URL protocol scheme.
	pub URLProtocol:String,

	/// The server application name.
	pub ServerApplicationName:String,

	/// The embedder identifier, when the document names one.
	pub EmbedderIdentifier:Option<String>,

	/// The macOS bundle identifier, when the document names one.
	pub DarwinBundleIdentifier:Option<String>,

	/// The licence URL, when the document names one.
	pub LicenseURL:Option<String>,

	/// The issue-reporting URL, when the document names one.
	pub ReportIssueURL:Option<String>,

	/// The server data folder name, when the document names one.
	pub ServerDataFolderName:Option<String>,

	/// The extension gallery configuration, when the document names one.
	pub ExtensionsGallery:Option<serde_json::Value>,

	/// The complete product configuration object.
	pub Configuration:serde_json::Value,
}

/// The one generated TypeScript module.
const Types:&str = "Element/Sky/Source/Function/Generated/ProductIdentity.ts";

/// The five files every Element reads at run time.
const Destination:[&str; 5] = [
	"Element/Mountain/Target/release/product.json",
	"Element/Mountain/Target/debug/product.json",
	"Element/Sky/Target/product.json",
	"Target/release/product.json",
	"Target/debug/product.json",
];

/// Emit the typed identity and fan the product document out.
///
/// # Errors
///
/// Returns `Enum::IO` on a read or write failure and `Enum::Manifest` when
/// `product.json` is not an object or a required field is missing.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let Document = Product::Read::Fn(LandRoot)?;

	let Resolved = Resolve(&Document.Data)?;

	let Content = Render(&Resolved)?;

	let At = LandRoot.join(Types);

	let Bytes = fs::read(&Document.Path)?;

	let TypesEmit = Emit::Struct {
		Changed:Differs(&At, Content.as_bytes())?,

		Path:At.clone(),
	};

	let mut Copies:Vec<Emit::Struct> = Vec::new();

	for Each in Destination {
		let To = LandRoot.join(Each);

		Copies.push(Emit::Struct {
			Changed:Differs(&To, &Bytes)?,
			Path:To.clone(),
		});
	}

	match DryRun {
		true => {},

		false => {
			Write(&At, &Content)?;

			for Each in &Copies {
				Copy(&Document.Path, &Each.Path)?;
			}
		},
	}

	Ok(Show::Fn("identity-types", &[TypesEmit])
		|| Show::Fn("identity-copy", &Copies))
}

/// Resolve the typed identity from one product document.
fn Resolve(Data:&serde_json::Value) -> Type<Struct> {
	let Object = M!(Take_Some_Or(Data.as_object(), Object, {
		return Err(Enum::Manifest(
			"product.json is not an object".to_string(),
		));
	}));

	Ok(Struct {
		ApplicationName:Required(Object, "applicationName")?,
		Commit:Required(Object, "commit")?,
		Configuration:Data.clone(),
		DarwinBundleIdentifier:Optional(Object, "darwinBundleIdentifier"),
		DataFolderName:Required(Object, "dataFolderName")?,
		EmbedderIdentifier:Optional(Object, "embedderIdentifier"),
		ExtensionsGallery:M!(Object |> Key("extensionsGallery") |> Clone),
		LicenseURL:Optional(Object, "licenseUrl"),
		NameLong:Required(Object, "nameLong")?,
		NameShort:Required(Object, "nameShort")?,
		Quality:Optional(Object, "quality"),
		ReportIssueURL:Optional(Object, "reportIssueUrl"),
		ServerApplicationName:Required(Object, "serverApplicationName")?,
		ServerDataFolderName:Optional(Object, "serverDataFolderName"),
		URLProtocol:Required(Object, "urlProtocol")?,
		Version:Required(Object, "version")?,
	})
}

/// One required string field.
fn Required(
	Object:&serde_json::Map<String, serde_json::Value>,

	Key:&str,
) -> Type<String> {
	match Object.get(Key) {
		Some(serde_json::Value::String(Value)) => Ok(Value.clone()),

		_ => {
			Err(Enum::Manifest(format!(
				"product.json: `{}` is missing or not a string",
				Key
			)))
		},
	}
}

/// One optional string field.
fn Optional(
	Object:&serde_json::Map<String, serde_json::Value>,

	Key:&str,
) -> Option<String> {
	match Object.get(Key) {
		Some(serde_json::Value::String(Value)) => Some(Value.clone()),

		_ => None,
	}
}

/// Render the typed constants from one resolved identity.
fn Render(Identity:&Struct) -> Type<String> {
	let mut Sections:Vec<Section> = vec![Section::Text(Head.to_string())];

	Sections.push(Constant(
		"Short display name (e.g. \"FIDDEE\")",
		"ProductNameShort",
		Some("string"),
		Value::String(Identity.NameShort.clone()),
	));

	Sections.push(Constant(
		"Long display name (e.g. \"FIDDEE\")",
		"ProductNameLong",
		Some("string"),
		Value::String(Identity.NameLong.clone()),
	));

	Sections.push(Constant(
		"Filesystem-safe app name (e.g. \"fiddee\")",
		"ProductApplicationName",
		Some("string"),
		Value::String(Identity.ApplicationName.clone()),
	));

	Sections.push(Constant(
		"User data folder name (e.g. \".fiddee\")",
		"ProductDataFolderName",
		Some("string"),
		Value::String(Identity.DataFolderName.clone()),
	));

	Sections.push(Constant(
		"Semver version string (e.g. \"1.118.0\")",
		"ProductVersion",
		Some("string"),
		Value::String(Identity.Version.clone()),
	));

	Sections.push(Constant(
		"Build commit hash (e.g. \"dev\" or a SHA)",
		"ProductCommit",
		Some("string"),
		Value::String(Identity.Commit.clone()),
	));

	if let Some(Quality) = &Identity.Quality {
		Sections.push(Constant(
			"Release quality (\"stable\" | \"insider\" | \"development\")",
			"ProductQuality",
			Some("string"),
			Value::String(Quality.clone()),
		));
	}

	Sections.push(Constant(
		"URL protocol scheme (e.g. \"fiddee\")",
		"ProductUrlProtocol",
		Some("string"),
		Value::String(Identity.URLProtocol.clone()),
	));

	Sections.push(Constant(
		"Server application name (e.g. \"fiddee-server\")",
		"ProductServerApplicationName",
		Some("string"),
		Value::String(Identity.ServerApplicationName.clone()),
	));

	if let Some(Embedder) = &Identity.EmbedderIdentifier {
		Sections.push(Constant(
			"Embedder identifier (e.g. \"fiddee-desktop\")",
			"ProductEmbedderIdentifier",
			Some("string"),
			Value::String(Embedder.clone()),
		));
	}

	if let Some(Bundle) = &Identity.DarwinBundleIdentifier {
		Sections.push(Constant(
			"macOS bundle identifier (e.g. \"fiddee.editor\")",
			"ProductDarwinBundleIdentifier",
			Some("string"),
			Value::String(Bundle.clone()),
		));
	}

	if let Some(License) = &Identity.LicenseURL {
		Sections.push(Constant(
			"License URL",
			"ProductLicenseUrl",
			Some("string"),
			Value::String(License.clone()),
		));
	}

	if let Some(Report) = &Identity.ReportIssueURL {
		Sections.push(Constant(
			"Issue reporting URL",
			"ProductReportIssueUrl",
			Some("string"),
			Value::String(Report.clone()),
		));
	}

	if let Some(Server) = &Identity.ServerDataFolderName {
		Sections.push(Constant(
			"Server data folder name (e.g. \".land-server\")",
			"ProductServerDataFolderName",
			Some("string"),
			Value::String(Server.clone()),
		));
	}

	if let Some(Gallery) = &Identity.ExtensionsGallery {
		Sections.push(Constant(
			"Extension gallery configuration",
			"ProductExtensionsGallery",
			None,
			Value::AsConst(Box::new(Value::Raw(Pretty(Gallery)?))),
		));
	}

	Sections.push(Constant(
		"Complete product configuration object",
		"ProductConfiguration",
		None,
		Value::AsConst(Box::new(Value::Raw(Pretty(&Identity.Configuration)?))),
	));

	Sections.push(Section::Text("\n".to_string()));

	let Rendered = Syntactic::TypeScript::Machine::Module(&Module { Sections })
		.map_err(Enum::Manifest)?;

	super::Table::Validate("Identity", &Rendered)
}

/// One documented `export const` declaration section.
fn Constant(
	Comment:&str,

	Name:&str,

	Type:Option<&str>,

	Value:Value,
) -> Section {
	Section::Declaration(Patch {
		Name:Name.to_string(),
		Value,
		Kind:Kind::Const,
		Export:true,
		Doc:Some(format!("/** {Comment} */")),
		Type:Type.map(|Each| Each.to_string()),
		Members:Vec::new(),
	})
}

/// One JSON value in the crate's two-space form.
fn Pretty(Value:&serde_json::Value) -> Type<String> {
	serde_json::to_string_pretty(Value)
		.map_err(|Cause| Enum::Manifest(Cause.to_string()))
}

/// Whether the bytes on disk differ from the bytes a run would write.
fn Differs(At:&Path, Bytes:&[u8]) -> Type<bool> {
	super::Table::Differs(At, Bytes, Producer)
}

/// Write one text file, and report whether it changed.
fn Write(At:&Path, Content:&str) -> Type<bool> {
	super::Table::Write(At, Content, Producer)
}

/// Copy one file, and report whether it changed.
fn Copy(From:&Path, To:&Path) -> Type<bool> {
	Hosted::File::WriteChangedBytes::Fn(To, &fs::read(From)?)
		.map_err(|Why| Enum::IO(std::io::Error::other(Why)))
}
