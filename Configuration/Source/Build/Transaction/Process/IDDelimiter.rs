//! # Build::Transaction::Process::IDDelimiter: The separator of the bundle identifier.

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

use self::Const as IDDelimiter;
use crate::Build::Transaction::Process::CargoFile::Const as CargoFile;
use crate::Build::Transaction::Process::JSONFile::Const as JSONFile;
use crate::Build::Transaction::Process::JSONFiveFile::Const as JSONFiveFile;
use crate::Build::Transaction::Process::PlistFile::Const as PlistFile;
use crate::Build::Transaction::Process::NameDelimiter::Const as NameDelimiter;
use crate::Build::Transaction::Process::ExternalBinNode::Fn as ExternalBinNode;
use crate::Build::Transaction::Process::Fn as Fn;

/// The separator of the bundle identifier.
pub(crate) const Const:&str = ".";
