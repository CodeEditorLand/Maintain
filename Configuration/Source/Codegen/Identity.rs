//! # Codegen::Identity: the typed identity a product document yields
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read `product.json`,
//!   render the one TypeScript identity module through the sibling
//!   `ProductIdentity.ts` template compiled by `Compile::Template!`, copy the
//!   document to the five `Destination` paths, and return whether any output
//!   changed.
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

use crate::{
	Codegen::{Emit, Product, Show},
	Runtime::Error::{Enum, Result::Type},
};

/// The provenance producer stamped on every identity file this generator
/// writes.
const Producer:&str = "Maintain Codegen Identity";

/// Tracks the TypeScript template so cargo rebuilds when it changes.
const _Template_Source:&str = include_str!("ProductIdentity.ts");

/// Compiled `ProductIdentity.ts` template (Rest, build time).
const Template:&str =
	Compile::Template!("Configuration/Source/Codegen/ProductIdentity.ts");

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

	let mut Blocks:Vec<String> = Vec::new();

	let mut Push = |Comment:&str, Name:&str, Value:&str| {
		Blocks.push(format!(
			"{}\n\n{}",

			Hosted::TS::Doc::Fn(Comment),

			Hosted::TS::Export::Fn(&Hosted::TS::Const::Fn(
				Name,

				Some("string"),

				&Hosted::TS::Quote::Fn(Value),
			)),
		));
	};

	Push(
		"Short display name (e.g. \"FIDDEE\")",

		"ProductNameShort",

		&Identity.NameShort,
	);

	Push(
		"Long display name (e.g. \"FIDDEE\")",

		"ProductNameLong",

		&Identity.NameLong,
	);

	Push(
		"Filesystem-safe app name (e.g. \"fiddee\")",

		"ProductApplicationName",

		&Identity.ApplicationName,
	);

	Push(
		"User data folder name (e.g. \".fiddee\")",

		"ProductDataFolderName",

		&Identity.DataFolderName,
	);

	Push(
		"Semver version string (e.g. \"1.118.0\")",

		"ProductVersion",

		&Identity.Version,
	);

	Push(
		"Build commit hash (e.g. \"dev\" or a SHA)",

		"ProductCommit",

		&Identity.Commit,
	);

	if let Some(Quality) = &Identity.Quality {
		Push(
			"Release quality (\"stable\" | \"insider\" | \"development\")",

			"ProductQuality",

			Quality,
		);
	}

	Push(
		"URL protocol scheme (e.g. \"fiddee\")",

		"ProductUrlProtocol",

		&Identity.URLProtocol,
	);

	Push(
		"Server application name (e.g. \"fiddee-server\")",

		"ProductServerApplicationName",

		&Identity.ServerApplicationName,
	);

	if let Some(Embedder) = &Identity.EmbedderIdentifier {
		Push(
			"Embedder identifier (e.g. \"fiddee-desktop\")",

			"ProductEmbedderIdentifier",

			Embedder,
		);
	}

	if let Some(Bundle) = &Identity.DarwinBundleIdentifier {
		Push(
			"macOS bundle identifier (e.g. \"fiddee.editor\")",

			"ProductDarwinBundleIdentifier",

			Bundle,
		);
	}

	if let Some(License) = &Identity.LicenseURL {
		Push("License URL", "ProductLicenseUrl", License);
	}

	if let Some(Report) = &Identity.ReportIssueURL {
		Push("Issue reporting URL", "ProductReportIssueUrl", Report);
	}

	if let Some(Server) = &Identity.ServerDataFolderName {
		Push(
			"Server data folder name (e.g. \".land-server\")",

			"ProductServerDataFolderName",

			Server,
		);
	}

	if let Some(Gallery) = &Identity.ExtensionsGallery {
		Blocks.push(format!(
			"{}\n\n{}",

			Hosted::TS::Doc::Fn("Extension gallery configuration"),

			Hosted::TS::Export::Fn(&Hosted::TS::Const::Fn(
				"ProductExtensionsGallery",

				None,

				&Hosted::TS::As::Fn(&Pretty(Gallery)?, "const"),
			)),
		));
	}

	Blocks.push(format!(
		"{}\n\n{}",

		Hosted::TS::Doc::Fn("Complete product configuration object"),

		Hosted::TS::Export::Fn(&Hosted::TS::Const::Fn(
			"ProductConfiguration",

			None,

			&Hosted::TS::As::Fn(&Pretty(&Identity.Configuration)?, "const"),
		)),
	));

	// Every block already ends with `;` (`Hosted::TS::Const::Fn`); the
	// template supplies the terminator for the placeholder (`__CONSTANTS__;`),
	// so trim the last block's `;` to keep one terminator, not `;;`.
	let Constants_Text = Blocks.join("\n\n");

	let Constants_Text = Constants_Text.trim_end_matches(';');

	let Rendered = Hosted::Template::Apply::Fn(
		Template,

		&[("__CONSTANTS__", Constants_Text)],
	);

	super::Table::Validate("Identity", &Rendered)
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
