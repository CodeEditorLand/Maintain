//! # Build::Contract::Environment::Plist::LandTraceEnvironmentVariable: The variable carrying the trace switch.

/// The variable carrying the trace switch.
pub(crate) const Const:&str = "Trace";

use std::{env, fs, path::PathBuf};

use bbtree::unsync::BBTreeMap;
use Evidential::Record::Word::Enum::Enum as Word;

use crate::{
	Build::Contract::Environment::Plist::{
		Fn,
		LandDisableEnvironmentVariable::Const as LandDisableEnvironmentVariable,
		LandInspectEnvironmentVariable::Const as LandInspectEnvironmentVariable,
		LandRecordEnvironmentVariable::Const as LandRecordEnvironmentVariable,
	},
};
use ::Runtime::Report;
use self::Const as LandTraceEnvironmentVariable;
