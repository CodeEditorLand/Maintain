//! # Build::Contract::Environment::Plist::LandRecordEnvironmentVariable: The variable carrying the record switch.

/// The variable carrying the record switch.
pub(crate) const Const:&str = "Record";

use std::{env, fs, path::PathBuf};

use bbtree::unsync::BBTreeMap;
use Evidential::Record::Word::Enum::Enum as Word;
use ::Runtime::Report;

use crate::Build::Contract::Environment::Plist::{
	Fn,
	LandDisableEnvironmentVariable::Const as LandDisableEnvironmentVariable,
	LandInspectEnvironmentVariable::Const as LandInspectEnvironmentVariable,
	LandTraceEnvironmentVariable::Const as LandTraceEnvironmentVariable,
};
use self::Const as LandRecordEnvironmentVariable;
