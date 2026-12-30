//! # Run::Lifecycle::Process::Orchestrate::Setup::Tauri_Dev: Whether the resolved command starts Tauri's development runner.

/// Whether the resolved command starts Tauri's development runner.
pub(crate) fn Fn(Command:&[String]) -> bool {
	crate::Build::Driver::CLI::Stage::Tauri_Command::Is(Command, "dev")
}

use std::process::Stdio;

use Evidential::Record::Word::Enum::Enum as Word;
use ::Runtime::Report;

use ::RunError::{Enum, Result::Type};

use ::RunMerge::Validate;

use ::RunProfileModel::Entry::Struct as Profile;

use ::RunLog::{Line::{Complete, Start}, Status::{HotReload, Watch}};

use ::RunConfig::Struct as RunConfig;

