//! # Build::Transaction::Process::PlistFile: The Apple bundle template.

/// The Apple bundle template.
pub(crate) const Const:&str = "Info.plist";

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
			ExternalBinNode::Fn as ExternalBinNode,
			Fn,
			IDDelimiter::Const as IDDelimiter,
			JSONFile::Const as JSONFile,
			JSONFiveFile::Const as JSONFiveFile,
			NameDelimiter::Const as NameDelimiter,
		},
	},
};
use self::Const as PlistFile;
