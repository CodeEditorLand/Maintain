//! # Codegen::Generator::Identity::Render::Render: render the typed constants
//!
//! ## Contract
//!
//! - `Fn(Identity:&Struct) -> Type<String>`: render the typed constants from
//!   one resolved identity through the TypeScript machine over the authored
//!   `ProductIdentity.ts` head, then validate through
//!   `Codegen::Engine::Table::Validate`.
//! - Refuses a machine or validation failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not write or compare the module; `Fn::Fn` owns the write decision.

/// Render the typed constants from one resolved identity.
pub fn Fn(Identity:&Struct) -> Type<String> {

	let mut Sections:Vec<Section> =
		vec![Section::Text(super::super::Constants::Head::Const.to_string())];

	Sections.push(super::Constant::Fn(
		"Short display name (e.g. \"FIDDEE\")",

		"ProductNameShort",

		Some("string"),

		Value::String(Identity.NameShort.clone()),
	));

	Sections.push(super::Constant::Fn(
		"Long display name (e.g. \"FIDDEE\")",

		"ProductNameLong",

		Some("string"),

		Value::String(Identity.NameLong.clone()),
	));

	Sections.push(super::Constant::Fn(
		"Filesystem-safe app name (e.g. \"fiddee\")",

		"ProductApplicationName",

		Some("string"),

		Value::String(Identity.ApplicationName.clone()),
	));

	Sections.push(super::Constant::Fn(
		"User data folder name (e.g. \".fiddee\")",

		"ProductDataFolderName",

		Some("string"),

		Value::String(Identity.DataFolderName.clone()),
	));

	Sections.push(super::Constant::Fn(
		"Semver version string (e.g. \"1.118.0\")",

		"ProductVersion",

		Some("string"),

		Value::String(Identity.Version.clone()),
	));

	Sections.push(super::Constant::Fn(
		"Build commit hash (e.g. \"dev\" or a SHA)",

		"ProductCommit",

		Some("string"),

		Value::String(Identity.Commit.clone()),
	));

	if let Some(Quality) = &Identity.Quality {
		Sections.push(super::Constant::Fn(
			"Release quality (\"stable\" | \"insider\" | \"development\")",

			"ProductQuality",

			Some("string"),

			Value::String(Quality.clone()),
		));
	}

	Sections.push(super::Constant::Fn(
		"URL protocol scheme (e.g. \"fiddee\")",

		"ProductUrlProtocol",

		Some("string"),

		Value::String(Identity.URLProtocol.clone()),
	));

	Sections.push(super::Constant::Fn(
		"Server application name (e.g. \"fiddee-server\")",

		"ProductServerApplicationName",

		Some("string"),

		Value::String(Identity.ServerApplicationName.clone()),
	));

	if let Some(Embedder) = &Identity.EmbedderIdentifier {
		Sections.push(super::Constant::Fn(
			"Embedder identifier (e.g. \"fiddee-desktop\")",

			"ProductEmbedderIdentifier",

			Some("string"),

			Value::String(Embedder.clone()),
		));
	}

	if let Some(Bundle) = &Identity.DarwinBundleIdentifier {
		Sections.push(super::Constant::Fn(
			"macOS bundle identifier (e.g. \"fiddee.editor\")",

			"ProductDarwinBundleIdentifier",

			Some("string"),

			Value::String(Bundle.clone()),
		));
	}

	if let Some(License) = &Identity.LicenseURL {
		Sections.push(super::Constant::Fn(
			"License URL",

			"ProductLicenseUrl",

			Some("string"),

			Value::String(License.clone()),
		));
	}

	if let Some(Report) = &Identity.ReportIssueURL {
		Sections.push(super::Constant::Fn(
			"Issue reporting URL",

			"ProductReportIssueUrl",

			Some("string"),

			Value::String(Report.clone()),
		));
	}

	if let Some(Server) = &Identity.ServerDataFolderName {
		Sections.push(super::Constant::Fn(
			"Server data folder name (e.g. \".land-server\")",

			"ProductServerDataFolderName",

			Some("string"),

			Value::String(Server.clone()),
		));
	}

	if let Some(Gallery) = &Identity.ExtensionsGallery {
		Sections.push(super::Constant::Fn(
			"Extension gallery configuration",

			"ProductExtensionsGallery",

			None,

			Value::AsConst(Box::new(Value::Raw(super::Pretty::Fn(Gallery)?))),
		));
	}

	Sections.push(super::Constant::Fn(
		"Complete product configuration object",

		"ProductConfiguration",

		None,

		Value::AsConst(Box::new(Value::Raw(super::Pretty::Fn(
			&Identity.Configuration,
		)?))),
	));

	Sections.push(Section::Text("\n".to_string()));

	let Rendered =
		Syntactic::TypeScript::Machine::Entry::Module::Fn(&Module { Sections })
			.map_err(Enum::Manifest)?;

	crate::Codegen::Engine::Table::Validate::Fn("Identity", &Rendered)
}

use Syntactic::TypeScript::Model::{
	Module::{Section::Enum as Section, Struct as Module},
	Value::Enum as Value,
};

use crate::Runtime::Error::{Enum, Result::Type};

use super::super::Typed::Struct;
