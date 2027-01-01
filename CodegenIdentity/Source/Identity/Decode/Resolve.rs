//! # CodegenIdentity::Identity::Decode::Resolve: resolve the typed identity
//!
//! ## Contract
//!
//! - `Fn(Data:&serde_json::Value) -> Type<Struct>`: resolve the typed identity
//!   from one product document.
//! - Refuses a document that is not an object or a required field that is
//!   missing or non-string as `Enum::Manifest` (mechanism: `Required`).
//! - `MUST` treat a non-string optional value as absent (mechanism:
//!   `Optional`).

/// Resolve the typed identity from one product document.
pub fn Fn(Data: &serde_json::Value) -> ErrorResultType<IdentityTyped> {
	let Object = M!(Take_Some_Or(Data.as_object(), Object, {
		return Err(RuntimeErrorEnum::Manifest(
			"product.json is not an object".to_string(),
		));
	}));

	Ok(IdentityTyped {
		ApplicationName: super::Required::Fn(Object, "applicationName")?,
		Commit: super::Required::Fn(Object, "commit")?,
		Configuration: Data.clone(),
		DarwinBundleIdentifier: super::Optional::Fn(
			Object,
			"darwinBundleIdentifier",
		),
		DataFolderName: super::Required::Fn(Object, "dataFolderName")?,
		EmbedderIdentifier: super::Optional::Fn(Object, "embedderIdentifier"),
		ExtensionsGallery: M!(Object |> Key("extensionsGallery") |> Clone),
		LicenseURL: super::Optional::Fn(Object, "licenseUrl"),
		NameLong: super::Required::Fn(Object, "nameLong")?,
		NameShort: super::Required::Fn(Object, "nameShort")?,
		Quality: super::Optional::Fn(Object, "quality"),
		ReportIssueURL: super::Optional::Fn(Object, "reportIssueUrl"),
		ServerApplicationName: super::Required::Fn(
			Object,
			"serverApplicationName",
		)?,
		ServerDataFolderName: super::Optional::Fn(
			Object,
			"serverDataFolderName",
		),
		URLProtocol: super::Required::Fn(Object, "urlProtocol")?,
		Version: super::Required::Fn(Object, "version")?,
	})
}

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use super::super::Typed::IdentityTyped;
