//! # Build::Transaction::Process::JSONFiveFile: The comment-carrying Tauri configuration file.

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
		Transaction::{Edit, Guard::Struct as Guard},
	},
	Runtime::Report,
};

use self::Const as JSONFiveFile;
use crate::Build::Transaction::Process::CargoFile::Const as CargoFile;
use crate::Build::Transaction::Process::JSONFile::Const as JSONFile;
use crate::Build::Transaction::Process::PlistFile::Const as PlistFile;
use crate::Build::Transaction::Process::IDDelimiter::Const as IDDelimiter;
use crate::Build::Transaction::Process::NameDelimiter::Const as NameDelimiter;
use crate::Build::Transaction::Process::ExternalBinNode::Fn as ExternalBinNode;
use crate::Build::Transaction::Process::Fn as Fn;

/// The comment-carrying Tauri configuration file.
pub(crate) const Const:&str = "tauri.conf.json5";
