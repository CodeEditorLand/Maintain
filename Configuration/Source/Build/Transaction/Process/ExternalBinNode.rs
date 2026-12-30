//! # Build::Transaction::Process::ExternalBinNode: The bundled Node sidecar path, read from Rest's Tauri config fact

/// The bundled Node sidecar path, read from Rest's Tauri config fact
/// (`bundle.externalBin[0]`) with `Binary/node` as the fallback when the fact
/// is absent or unreadable.
pub(crate) fn Fn() -> String {
	let Fallback = "Binary/node".to_string();

	let Ok(Root) = ::Runtime::Root::Fn::Fn() else {
		return Fallback;
	};

	let At = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Ok(Rows) = Store::Upstream::TauriConfig::Read(&At) else {
		return Fallback;
	};

	Rows.iter()
		.find(|Each| {
			Each.Key == "bundle.externalBin[0]" && Each.Kind == "string"
		})
		.map(|Each| Each.Value.clone())
		.unwrap_or(Fallback)
}

use std::{
	env,
	fs,
	path::PathBuf,
	process::{Command as ProcessCommand, Stdio},
};

use Evidential::Record::Word::Enum::Enum as Word;
use ::Runtime::Report;

use ::BuildTarget::Detect;

use ::BuildEnvironment::Cocoon::Const as CocoonTierDefineEnvironmentVariable;

use ::BuildEnvironment as Environment;

use ::BuildError::Enum;

use ::BuildManifest as Manifest;

use ::BuildArgument::Struct;

use crate::Build::{
	Resolution::Text::{Pascal, Word as TextWord},
	Transaction::{
		Edit,
		Guard::Struct as Guard,
		Process::{
			CargoFile::Const as CargoFile,
			IDDelimiter::Const as IDDelimiter,
			JSONFile::Const as JSONFile,
			JSONFiveFile::Const as JSONFiveFile,
			NameDelimiter::Const as NameDelimiter,
			PlistFile::Const as PlistFile,
		},
	},
};
use self::Fn as ExternalBinNode;
