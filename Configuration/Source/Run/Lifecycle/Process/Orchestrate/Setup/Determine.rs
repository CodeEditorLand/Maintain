//! # Run::Lifecycle::Process::Orchestrate::Setup::Determine: The command a run executes: the caller's when non-empty, else `pnpm tauri

/// The command a run executes: the caller's when non-empty, else `pnpm tauri
/// dev` for a debug environment and `pnpm dev` otherwise.
pub(crate) fn Fn(Config:&RunConfig) -> Vec<String> {
	match Config.Command.is_empty() {
		false => Config.Command.clone(),

		true => {
			match Config.IsDebug() {
				true => {
					vec![
						"pnpm".to_string(),
						"tauri".to_string(),
						"dev".to_string(),
					]
				},

				false => vec!["pnpm".to_string(), "dev".to_string()],
			}
		},
	}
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
};
use ::Runtime::Report;
