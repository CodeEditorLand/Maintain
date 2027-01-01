//! # Run::Lifecycle::Process::Orchestrate::Setup::Tauri_Dev: Whether the resolved command starts Tauri's development runner.

/// Whether the resolved command starts Tauri's development runner.
pub(crate) fn Fn(Command:&[String]) -> bool {

	crate::Build::Driver::CLI::Stage::Tauri_Command::Is(Command, "dev")
}

use std::process::Stdio;
