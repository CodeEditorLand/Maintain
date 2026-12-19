//! # Codegen::Identity: the typed identity a product document yields
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read `product.json`,
//!   render the one TypeScript identity module, copy the document to the five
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
//!   `Projective::File::Write_Changed*` does.
//!
//! Implementation detail: `Types`, `Destination`, `Resolve`, `Required`,
//! `Optional`, `Render`, `Constant`, `Pretty`, `Differs`, `Write` and `Copy`
//! are used by `Fn` alone.

use std::{fs, path::Path};

use crate::{
	Codegen::{Emit, Product, Show},
	Runtime::Error::{Enum, Result::Type},
};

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

	let TypesChanged = Show::Fn("identity-types", &[TypesEmit]);

	let CopyChanged = Show::Fn("identity-copy", &Copies);

	Ok(TypesChanged || CopyChanged)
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
	let mut Out = String::new();

	Out.push_str(concat!(
		"// AUTOGENERATED by Maintain Codegen Identity -- DO NOT EDIT.\n",
		"// Single source of truth: Element/Sky/Public/product.json\n",
		"//\n",
		"// Every TypeScript consumer imports these constants instead of\n",
		"// hardcoding identity strings. Build-time consumer:\n",
		"//   - Wind's ResolveConfiguration.ts (runtime fetch from ",
		"/product.json)\n",
		"//   - Output plugins that need to reference product identity\n",
		"//   - Cocoon's extension host init data\n",
		"//\n\n",
	));

	Out.push_str(&Constant(
		"Short display name (e.g. \"FIDDEE\")",
		"ProductNameShort",
		&Identity.NameShort,
	)?);

	Out.push_str(&Constant(
		"Long display name (e.g. \"FIDDEE\")",
		"ProductNameLong",
		&Identity.NameLong,
	)?);

	Out.push_str(&Constant(
		"Filesystem-safe app name (e.g. \"fiddee\")",
		"ProductApplicationName",
		&Identity.ApplicationName,
	)?);

	Out.push_str(&Constant(
		"User data folder name (e.g. \".fiddee\")",
		"ProductDataFolderName",
		&Identity.DataFolderName,
	)?);

	Out.push_str(&Constant(
		"Semver version string (e.g. \"1.118.0\")",
		"ProductVersion",
		&Identity.Version,
	)?);

	Out.push_str(&Constant(
		"Build commit hash (e.g. \"dev\" or a SHA)",
		"ProductCommit",
		&Identity.Commit,
	)?);

	match &Identity.Quality {
		Some(Quality) => {
			Out.push_str(&Constant(
				"Release quality (\"stable\" | \"insider\" | \"development\")",
				"ProductQuality",
				Quality,
			)?);
		},

		None => {},
	}

	Out.push_str(&Constant(
		"URL protocol scheme (e.g. \"fiddee\")",
		"ProductUrlProtocol",
		&Identity.URLProtocol,
	)?);

	Out.push_str(&Constant(
		"Server application name (e.g. \"fiddee-server\")",
		"ProductServerApplicationName",
		&Identity.ServerApplicationName,
	)?);

	match &Identity.EmbedderIdentifier {
		Some(Embedder) => {
			Out.push_str(&Constant(
				"Embedder identifier (e.g. \"fiddee-desktop\")",
				"ProductEmbedderIdentifier",
				Embedder,
			)?);
		},

		None => {},
	}

	match &Identity.DarwinBundleIdentifier {
		Some(Bundle) => {
			Out.push_str(&Constant(
				"macOS bundle identifier (e.g. \"fiddee.editor\")",
				"ProductDarwinBundleIdentifier",
				Bundle,
			)?);
		},

		None => {},
	}

	match &Identity.LicenseURL {
		Some(License) => {
			Out.push_str(&Constant(
				"License URL",
				"ProductLicenseUrl",
				License,
			)?);
		},

		None => {},
	}

	match &Identity.ReportIssueURL {
		Some(Report) => {
			Out.push_str(&Constant(
				"Issue reporting URL",
				"ProductReportIssueUrl",
				Report,
			)?);
		},

		None => {},
	}

	match &Identity.ServerDataFolderName {
		Some(Server) => {
			Out.push_str(&Constant(
				"Server data folder name (e.g. \".land-server\")",
				"ProductServerDataFolderName",
				Server,
			)?);
		},

		None => {},
	}

	match &Identity.ExtensionsGallery {
		Some(Gallery) => {
			Out.push_str("/** Extension gallery configuration */\n\n");

			Out.push_str(&format!(
				"export const ProductExtensionsGallery = {} as const;\n\n",
				Pretty(Gallery)?
			));
		},

		None => {},
	}

	Out.push_str("/** Complete product configuration object */\n\n");

	Out.push_str(&format!(
		"export const ProductConfiguration = {} as const;\n\n",
		Pretty(&Identity.Configuration)?
	));

	Ok(Out)
}

/// One typed string constant, with its comment and its blank lines.
fn Constant(Comment:&str, Name:&str, Value:&str) -> Type<String> {
	let Quoted = serde_json::to_string(Value)
		.map_err(|Cause| Enum::Manifest(Cause.to_string()))?;

	Ok(format!(
		"/** {} */\n\nexport const {}: string = {};\n\n",
		Comment, Name, Quoted
	))
}

/// One JSON value in the crate's two-space form.
fn Pretty(Value:&serde_json::Value) -> Type<String> {
	serde_json::to_string_pretty(Value)
		.map_err(|Cause| Enum::Manifest(Cause.to_string()))
}

/// Whether the bytes on disk differ from the bytes a run would write.
fn Differs(At:&Path, Bytes:&[u8]) -> Type<bool> {
	let Existing = M!(Take_Ok(fs::read(At), Existing, Cause, {
		match Cause.kind() {
			std::io::ErrorKind::NotFound => Vec::new(),

			_ => return Err(Enum::IO(Cause)),
		}
	}));

	Ok(Existing != Bytes)
}

/// Write one text file, and report whether it changed.
fn Write(At:&Path, Content:&str) -> Type<bool> {
	Projective::File::Write_Changed(At, Content)
		.map_err(|Why| Enum::IO(std::io::Error::other(Why)))
}

/// Copy one file, and report whether it changed.
fn Copy(From:&Path, To:&Path) -> Type<bool> {
	let Bytes = fs::read(From)?;

	Projective::File::Write_Changed_Bytes(To, &Bytes)
		.map_err(|Why| Enum::IO(std::io::Error::other(Why)))
}
