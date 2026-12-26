//! # Build::Transaction::Process::ExternalBinNode: The bundled Node sidecar path, read from Rest's Tauri config fact

/// The bundled Node sidecar path, read from Rest's Tauri config fact
/// (`bundle.externalBin[0]`) with `Binary/node` as the fallback when the fact
/// is absent or unreadable.
pub(crate) fn Fn() -> String {

	let Fallback = "Binary/node".to_string();

	let Ok(Root) = crate::Runtime::Root::Fn::Fn() else {
		return Fallback;
	};

	let At = Root.join("Element/Rest/Generated/Fact/tauriConfig.json");

	let Ok(Text) = std::fs::read_to_string(&At) else {
		return Fallback;
	};

	let Ok(Rows) =
		serde_json::from_str::<Vec<Common::TauriConfig::Row::Row>>(&Text)

	else {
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

use crate::{
	Build::{
		Contract::{
			Argument::Struct,
			Environment,
			Environment::Cocoon::Const as CocoonTierDefineEnvironmentVariable,
			Error::Enum,
			Manifest,
			Target::Detect,
		},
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
	},
	Runtime::Report,
};

use self::Fn as ExternalBinNode;
