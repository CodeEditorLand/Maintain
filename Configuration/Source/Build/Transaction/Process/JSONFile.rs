//! # Build::Transaction::Process::JSONFile: The Tauri configuration file.

/// The Tauri configuration file.
pub(crate) const Const:&str = "tauri.conf.json";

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
				ExternalBinNode::Fn as ExternalBinNode,
				Fn,
				IDDelimiter::Const as IDDelimiter,
				JSONFiveFile::Const as JSONFiveFile,
				NameDelimiter::Const as NameDelimiter,
				PlistFile::Const as PlistFile,
			},
		},
	},
};
use ::Runtime::Report;
use self::Const as JSONFile;
