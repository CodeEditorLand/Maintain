//! # Build::Transaction::Process::CargoFile: The manifest a build renames.

/// The manifest a build renames.
pub(crate) const Const:&str = "Cargo.toml";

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
				ExternalBinNode::Fn as ExternalBinNode,
				Fn,
				IDDelimiter::Const as IDDelimiter,
				JSONFile::Const as JSONFile,
				JSONFiveFile::Const as JSONFiveFile,
				NameDelimiter::Const as NameDelimiter,
				PlistFile::Const as PlistFile,
			},
		},
	},
};
use ::Runtime::Report;
use self::Const as CargoFile;
