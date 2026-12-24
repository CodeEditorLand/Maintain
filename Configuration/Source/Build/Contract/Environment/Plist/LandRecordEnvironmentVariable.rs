//! # Build::Contract::Environment::Plist::LandRecordEnvironmentVariable: The variable carrying the record switch.

use std::{env, fs, path::PathBuf};
use bbtree::unsync::BBTreeMap;
use Evidential::Record::Word::Enum::Enum as Word;
use crate::Runtime::Report;

use self::Const as LandRecordEnvironmentVariable;
use crate::Build::Contract::Environment::Plist::LandTraceEnvironmentVariable::Const as LandTraceEnvironmentVariable;
use crate::Build::Contract::Environment::Plist::LandInspectEnvironmentVariable::Const as LandInspectEnvironmentVariable;
use crate::Build::Contract::Environment::Plist::LandDisableEnvironmentVariable::Const as LandDisableEnvironmentVariable;
use crate::Build::Contract::Environment::Plist::Fn as Fn;

/// The variable carrying the record switch.
pub(crate) const Const:&str = "Record";
