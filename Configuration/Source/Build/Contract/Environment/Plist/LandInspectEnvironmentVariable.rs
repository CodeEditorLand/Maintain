//! # Build::Contract::Environment::Plist::LandInspectEnvironmentVariable: The variable carrying the inspect switch.

/// The variable carrying the inspect switch.
pub(crate) const Const:&str = "Inspect";

use std::{env, fs, path::PathBuf};

use bbtree::unsync::BBTreeMap;
use Evidential::Record::Word::Enum::Enum as Word;

use crate::{
	Build::Contract::Environment::Plist::{
		Fn,
		LandDisableEnvironmentVariable::Const as LandDisableEnvironmentVariable,
		LandRecordEnvironmentVariable::Const as LandRecordEnvironmentVariable,
		LandTraceEnvironmentVariable::Const as LandTraceEnvironmentVariable,
	},
};
use ::Runtime::Report;
use self::Const as LandInspectEnvironmentVariable;
