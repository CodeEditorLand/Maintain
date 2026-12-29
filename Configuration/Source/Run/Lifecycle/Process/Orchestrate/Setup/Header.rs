//! # Run::Lifecycle::Process::Orchestrate::Setup::Header: Print the header of one run.

/// Print the header of one run.
pub(crate) fn Fn(Config:&RunConfig) {
	Report::Line(Word::Section, &["========================================"]);

	Report::Line(
		Word::Section,
		&[&format!("Land Run: {}", Config.ProfileName)],
	);

	Report::Line(Word::Section, &["========================================"]);

	match Config.Selected() {
		Some(Workbench) => {
			Report::Detail(Word::Note, &[&format!("Workbench: {}", Workbench)]);
		},

		None => {},
	}

	let HotReloadText = match Config.HotReload {
		true => "enabled",

		false => "disabled",
	};

	let WatchText = match Config.Watch {
		true => "enabled",

		false => "disabled",
	};

	Report::Detail(Word::Note, &[&format!("Hot-reload: {}", HotReloadText)]);

	Report::Detail(Word::Note, &[&format!("Watch mode: {}", WatchText)]);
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
