//! # Build::Transaction::Process::JSONFiveFile: The comment-carrying Tauri configuration file.

/// The comment-carrying Tauri configuration file.
pub(crate) const Const:&str = "tauri.conf.json5";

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
				JSONFile::Const as JSONFile,
				NameDelimiter::Const as NameDelimiter,
				PlistFile::Const as PlistFile,
			},
		},
	},
};
use ::Runtime::Report;
use self::Const as JSONFiveFile;
