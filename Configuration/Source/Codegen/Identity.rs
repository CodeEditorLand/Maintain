//! # Codegen::Identity: the typed identity a product document yields
//!
//! ## What this is
//!
//! The identity pass: resolve the typed constants from one product document,
//! render the one TypeScript module, and copy the document to every target
//! the builds read at run time.
//!
//! ## Why it exists
//!
//! Every TypeScript consumer used to import a generated module instead of
//! hardcoding a product string, and the same document also had to sit beside
//! the Mountain and Sky builds that read it at run time. One pass
//! answers both needs: it renders the typed constants from the document, and
//! it copies the document to every target the builds expect. Keeping the two
//! in one module means the constants and the copies cannot disagree about
//! which document they came from.
//!
//! The write is idempotent. A file is written only when its bytes differ
//! from what the pass would produce, so a run after a run leaves every
//! artefact untouched and the `Emit` list says so. The configuration is
//! re-serialised with the crate's two-space JSON form, which normalises key
//! order.
//!
//! ## What it refuses
//!
//! - A second source: every constant and every copy reads the one
//!   `product.json` the caller resolved.
//! - A missing required field: the six fields every consumer needs are refused
//!   when absent instead of being emitted as `undefined`.
//! - A write in a dry run: the flag turns the write into the comparison it
//!   would have made, and the list is printed instead.
//!
//! Implementation detail: `Resolve`, `Required`, `Optional`, `Render`,
//! `Constant`, `Pretty`, `Differs`, `Write` and `Copy` are used by `Fn`
//! alone.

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
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let Document = Product::Read::Fn(LandRoot)?;

	let Resolved = Resolve(&Document.Data)?;

	let Content = Render(&Resolved)?;

	let At = LandRoot.join(Types);

	let Bytes = fs::read(&Document.Path)?;

	let TypesEmit = Emit::Struct {
		Path:At.clone(),

		Changed:Differs(&At, Content.as_bytes())?,
	};

	let mut Copies:Vec<Emit::Struct> = Vec::new();

	for Each in Destination {
		let To = LandRoot.join(Each);

		Copies.push(Emit::Struct {
			Path:To.clone(),
			Changed:Differs(&To, &Bytes)?,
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
	let Object = match Data.as_object() {
		Some(Object) => Object,

		None => {
			return Err(Enum::Manifest(
				"product.json is not an object".to_string(),
			));
		},
	};

	Ok(Struct {
		NameShort:Required(Object, "nameShort")?,
		NameLong:Required(Object, "nameLong")?,
		ApplicationName:Required(Object, "applicationName")?,
		DataFolderName:Required(Object, "dataFolderName")?,
		Version:Required(Object, "version")?,
		Commit:Required(Object, "commit")?,
		Quality:Optional(Object, "quality"),
		URLProtocol:Required(Object, "urlProtocol")?,
		ServerApplicationName:Required(Object, "serverApplicationName")?,
		EmbedderIdentifier:Optional(Object, "embedderIdentifier"),
		DarwinBundleIdentifier:Optional(Object, "darwinBundleIdentifier"),
		LicenseURL:Optional(Object, "licenseUrl"),
		ReportIssueURL:Optional(Object, "reportIssueUrl"),
		ServerDataFolderName:Optional(Object, "serverDataFolderName"),
		ExtensionsGallery:M!(Object |> Key("extensionsGallery") |> Clone),
		Configuration:Data.clone(),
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
	let Existing = match fs::read(At) {
		Ok(Existing) => Existing,

		Err(Cause) => {
			match Cause.kind() {
				std::io::ErrorKind::NotFound => Vec::new(),

				_ => return Err(Enum::IO(Cause)),
			}
		},
	};

	Ok(Existing != Bytes)
}

/// Write one text file, and report whether it changed.
fn Write(At:&Path, Content:&str) -> Type<bool> {
	let Changed = Differs(At, Content.as_bytes())?;

	if !Changed {
		return Ok(false);
	}

	match At.parent() {
		Some(Parent) => {
			fs::create_dir_all(Parent)?;
		},

		None => {},
	}

	fs::write(At, Content)?;

	Ok(true)
}

/// Copy one file, and report whether it changed.
fn Copy(From:&Path, To:&Path) -> Type<bool> {
	let Bytes = fs::read(From)?;

	let Changed = Differs(To, &Bytes)?;

	if !Changed {
		return Ok(false);
	}

	match To.parent() {
		Some(Parent) => {
			fs::create_dir_all(Parent)?;
		},

		None => {},
	}

	fs::write(To, &Bytes)?;

	Ok(true)
}
