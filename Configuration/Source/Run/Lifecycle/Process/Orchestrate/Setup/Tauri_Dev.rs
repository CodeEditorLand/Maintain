//! # Run::Lifecycle::Process::Orchestrate::Setup::Tauri_Dev: Whether the resolved command starts Tauri's development runner.

/// Whether the resolved command starts Tauri's development runner.
pub(crate) fn Fn(Command:&[String]) -> bool {

	Command.first().map(String::as_str) == Some("pnpm")

		&& Command.get(1).map(String::as_str) == Some("tauri")

		&& Command.get(2).map(String::as_str) == Some("dev")
}

use std::{collections::HashMap, process::Stdio};

use Evidential::Record::Word::Enum::Enum as Word;

use crate::{
	Run::{
		Entry::Error::{Enum, Result::Type},
		Lifecycle::Log::{
			Line::{Complete, Start},
			Status::{HotReload, Watch},
		},
		Setup::{
			Argument::Struct as Argument,
			Config::Struct as RunConfig,
			Profile::Model::Entry::Struct as Profile,
		},
		Values::Environment::Merge::{Resolve, Validate},
	},
	Runtime::Report,
};
