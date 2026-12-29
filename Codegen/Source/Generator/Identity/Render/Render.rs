//! # Codegen::Generator::Identity::Render: render the typed constants
//!
//! ## Contract
//!
//! - `Fn(Identity:&Struct) -> Type<String>`: render the main product identity
//!   module from one resolved identity through the TypeScript machine over the
//!   authored `ProductIdentity.ts` head, re-exporting the compact constants
//!   module and keeping `ProductConfiguration`; validate through
//!   `Codegen::Engine::Table::Validate`.
//! - `Constants(Identity:&Struct) -> Type<String>`: render the compact scalar
//!   constants module (`ProductIdentity/Constants.ts`) from the same resolved
//!   identity; validate through `Codegen::Engine::Table::Validate`.
//! - Refuses a machine or validation failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not write or compare the modules; `Fn::Fn` owns the write decision.

/// Render the main typed identity module from one resolved identity.
pub fn Fn(Identity:&Struct) -> Type<String> {
	let mut Sections:Vec<Section> = vec![Section::Text(
		super::super::Constants::Head::Const.to_string(),
	)];

	Sections.push(Section::Text(
		"\nexport * from \"./ProductIdentity/Constants.js\";\n\n".to_string(),
	));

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

	::Generator::Codegen::Engine::Table::Validate::Fn("Identity", &Rendered)
}

/// Render the compact scalar constants module re-exported by the main module.
pub fn Constants(Identity:&Struct) -> Type<String> {
	let mut Sections:Vec<Section> = vec![Section::Text(
		"/**\n * # ProductIdentity/Constants: generated product identity scalar constants\n *\n * Projected from `Element/Sky/Public/product.json` by `Maintain Codegen Identity`.\n * Do not edit by hand. The main `ProductIdentity.ts` projection re-exports this\n * module so existing consumers keep one import path; constant-only consumers\n * import this compact module directly.\n */\n\n".to_string(),
	)];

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
		"ProductURLProtocol",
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
			"ProductLicenseURL",
			Some("string"),
			Value::String(License.clone()),
		));
	}

	if let Some(Report) = &Identity.ReportIssueURL {
		Sections.push(super::Constant::Fn(
			"Issue reporting URL",
			"ProductReportIssueURL",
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

	Sections.push(Section::Text("\n".to_string()));

	let Rendered =
		Syntactic::TypeScript::Machine::Entry::Module::Fn(&Module { Sections })
			.map_err(Enum::Manifest)?;

	::Generator::Codegen::Engine::Table::Validate::Fn("Identity", &Rendered)
}

use Syntactic::TypeScript::Model::{
	Module::{Section::Enum as Section, Struct as Module},
	Value::Enum as Value,
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use super::super::Typed::Struct;
