//! # Build::Transaction::Process::NameDelimiter: The separator of the product name.

/// The separator of the product name.
pub(crate) const Const:&str = "_";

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
				JSONFiveFile::Const as JSONFiveFile,
				PlistFile::Const as PlistFile,
			},
		},
	},
};
use ::Runtime::Report;
use self::Const as NameDelimiter;
