//! # Run::Lifecycle::Process::Orchestrate::Launch::Watcher: Report the directories a hot-reload watcher would watch; no watcher is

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

/// Report the directories a hot-reload watcher would watch; no watcher is
/// started.
pub(crate) fn Fn(
	WatchDirs:&[String],

	_Callback:impl crate::Run::Lifecycle::Process::Orchestrate::Fn() + Send + 'static,
) -> Type<()> {
	Report::Detail(
		Word::Note,
		&[&format!("Hot-reload watcher would watch: {:?}", WatchDirs)],
	);

	Ok(())
}
