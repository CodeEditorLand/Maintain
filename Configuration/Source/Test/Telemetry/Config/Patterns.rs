//! # Test::Telemetry::Config::Patterns: The forbidden names, and whether the match folds case.

/// The forbidden names, and whether the match folds case.
pub(crate) const Const:[(&str, bool); 6] = [
	("posthog", true),
	("phc_", false),
	("i.posthog.com", false),
	("/v1/traces", false),
	("/capture/", false),
	("land:", false),
];

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Walk::Entry::Struct as Entry;
