//! # Build::Contract::Environment::Plist::LandDisableEnvironmentVariable: The variable carrying the disable switch.

/// The variable carrying the disable switch.
pub(crate) const Const:&str = "Disable";

use std::{env, fs, path::PathBuf};

use bbtree::unsync::BBTreeMap;
use Evidential::Record::Word::Enum::Enum as Word;

use crate::{
	Build::Contract::Environment::Plist::{
		Fn,
		LandInspectEnvironmentVariable::Const as LandInspectEnvironmentVariable,
		LandRecordEnvironmentVariable::Const as LandRecordEnvironmentVariable,
		LandTraceEnvironmentVariable::Const as LandTraceEnvironmentVariable,
	},
};
use ::Runtime::Report;
use self::Const as LandDisableEnvironmentVariable;
