//! # Console::Dispatch: classify one Console line and route it
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: classifies
//!   `Words[0]` through `Commands::Classify` and routes the form to its leaf
//!   `Fn`, or prints the unknown-command hint and returns `Ok(())`.
//! - `MUST` cover every `Commands::Form` variant with a named arm (mechanism:
//!   exhaustive `match`).
//! - `MUST` pass the watch counter through the `Watch` leaf so the next line
//!   reports only new rows.
//!
//! ## Limits
//!
//! - Each command arm lives in its own leaf module; this file only classifies
//!   and dispatches.
//! - `Help`, `State` and `Machine` stay here: they are one call to a Console
//!   helper each.

pub mod Surface;

pub mod VSCode;

pub mod Schema;

pub mod Model;

pub mod Row;

pub mod Graph;

pub mod Journal;

pub mod Key;

pub mod Reduce;

pub mod Action;

pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	let Form =
		M!(Take_Some_Or(crate::Console::Commands::Classify(Words[0]), Each, {
			println!("unknown command `{}`; type `help`", Words[0]);

			return Ok(());
		}));

	match Form {
		crate::Console::Commands::Form::Quit
		| crate::Console::Commands::Form::Exit => return Ok(()),

		crate::Console::Commands::Form::Help => {
			crate::Console::Support::Help::Fn()
		},

		crate::Console::Commands::Form::Watch => {
			Journal::Watch::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Exits => {
			Surface::Exits::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Terminal => {
			Surface::Terminal::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Errors => {
			Surface::Errors::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::IPC => {
			Surface::IPC::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Position => {
			Surface::Position::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Inventory => {
			Surface::Inventory::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::State => {
			crate::Console::Support::State::Fn(Path)?
		},

		crate::Console::Commands::Form::Capabilities => {
			VSCode::Capabilities::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Propose => {
			Action::Propose::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Claim => {
			Action::Claim::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Ports => {
			Graph::Ports::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Port => {
			Graph::Port::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Review => {
			Action::Review::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Admit
		| crate::Console::Commands::Form::Refuse
		| crate::Console::Commands::Form::Retire => {
			Action::Admit_Refuse_Retire::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Corpus => {
			Key::Corpus::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Replayturns => {
			Key::Replayturns::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Candidates => {
			Row::Candidates::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Candidate => {
			Row::Candidate::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Tools => {
			Row::Tools::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Tool => {
			Row::Tool::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Sessions => {
			Row::Sessions::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Session => {
			Row::Session::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Turns => {
			Row::Turns::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Factkinds => {
			Row::Factkinds::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Mined => {
			Row::Mined::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Trees => {
			Graph::Trees::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Tree => {
			Graph::Tree::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Adapters => {
			Schema::Adapters::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Adapter => {
			Schema::Adapter::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Capability => {
			VSCode::Capability::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Compositions => {
			Model::Compositions::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Route => {
			Graph::Route::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Routes => {
			Graph::Routes::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Manifests => {
			Graph::Manifests::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Commands => {
			VSCode::Commands::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Service => {
			VSCode::Service::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Services => {
			VSCode::Services::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Channel => {
			VSCode::Channel::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Channels => {
			VSCode::Channels::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Conditions => {
			VSCode::Conditions::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Proxy => {
			VSCode::Proxy::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Proxies => {
			VSCode::Proxies::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Schemas => {
			Schema::Schemas::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Rails => {
			Action::Rails::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Subscriptions => {
			Graph::Subscriptions::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Touches => {
			Graph::Touches::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Select => {
			Action::Select::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Emulate => {
			Action::Emulate::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Derived => {
			Model::Derived::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Decisions => {
			Model::Decisions::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Substitutions => {
			Model::Substitutions::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Replay => {
			Key::Replay::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Boundary => {
			Surface::Boundary::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Machines => {
			Action::Machines::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Advance => {
			Action::Advance::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Extensions => {
			Schema::Extensions::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Keybindings => {
			Schema::Keybindings::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Menus => {
			Schema::Menus::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Query => {
			Key::Query::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Eval => {
			Key::Eval::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Keys => {
			Key::Keys::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Key => {
			Key::Key::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Holes => {
			Model::Holes::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Checks => {
			Key::Checks::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Cascade => {
			Reduce::Cascade::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Check => {
			Reduce::Check::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Derive => {
			Reduce::Derive::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Gate => {
			Reduce::Gate::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Rail => {
			Action::Rail::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Diagnostics => {
			Key::Diagnostics::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Reduction => {
			Reduce::Reduction::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Reductions => {
			Reduce::Reductions::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Reducers => {
			Reduce::Reducers::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Feature => {
			Reduce::Feature::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Features => {
			Reduce::Features::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Reduce => {
			Reduce::Reduce::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Manifest => {
			Graph::Manifest::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Diff => {
			Key::Diff::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Requirement => {
			Journal::Requirement::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Receipts => {
			Journal::Receipts::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Selection => {
			Model::Selection::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Uses => {
			Schema::Uses::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Needs => {
			Schema::Needs::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Aliases => {
			Schema::Aliases::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Type => {
			Schema::Type::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Walk => {
			Model::Walk::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Statefamilies => {
			Journal::Statefamilies::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Events => {
			Journal::Events::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Notice => {
			Surface::Notice::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Chain => {
			Surface::Chain::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Env => {
			Surface::Env::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Rounds => {
			Journal::Rounds::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Explore => {
			Journal::Explore::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Dispatch => {
			Journal::Dispatch::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::References => {
			Model::References::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Reference => {
			Row::Reference::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Families => {
			Model::Families::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Family => {
			Model::Family::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Machine => {
			crate::Console::Support::Machine::Fn(Path, Words)?
		},

		crate::Console::Commands::Form::Plans => {
			Journal::Plans::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Changes => {
			Journal::Changes::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Code => {
			Action::Code::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Abilities
		| crate::Console::Commands::Form::Hole
		| crate::Console::Commands::Form::Land
		| crate::Console::Commands::Form::Meaning
		| crate::Console::Commands::Form::Member
		| crate::Console::Commands::Form::Schema
		| crate::Console::Commands::Form::When => {
			Action::Unknown::Fn(Path, Words, Watched)?
		},
	}

	Ok(())
}

use std::path::Path;
