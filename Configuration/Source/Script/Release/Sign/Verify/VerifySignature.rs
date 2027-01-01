//! # Script::Release::Sign::Verify::VerifySignature: Verify the signature `Sign` just produced with `codesign --verify`.

/// Verify the signature `Sign` just produced with `codesign --verify`.
///
/// `--deep` covers nested code and the copied Air binary; `--strict` rejects
/// resources that are not sealed by the signature. A non-zero exit is
/// returned as `Enum::Command` by `Run`.
pub(crate) fn Fn(LandRoot:&Path, App:&Path, DryRun:bool) -> ErrorResultType<()> {

	crate::Script::Release::Sign::Support::Command::Run::Fn(
		LandRoot,

		"codesign",

		&[
			"--verify".to_string(),

			"--deep".to_string(),

			"--strict".to_string(),

			"--verbose".to_string(),

			"2".to_string(),

			App.display().to_string(),
		],

		DryRun,
	)
}

use std::path::Path;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

use ::Runtime::Command;
