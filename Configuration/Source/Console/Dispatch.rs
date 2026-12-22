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

use std::path::Path;

pub mod Watch;

pub mod Exits;

pub mod Terminal;

pub mod Errors;

pub mod IPC;

pub mod Position;

pub mod Inventory;

pub mod Capabilities;

pub mod Propose;

pub mod Claim;

pub mod Ports;

pub mod Port;

pub mod Review;

pub mod Admit_Refuse_Retire;

pub mod Corpus;

pub mod Replayturns;

pub mod Candidates;

pub mod Candidate;

pub mod Tools;

pub mod Tool;

pub mod Sessions;

pub mod Session;

pub mod Turns;

pub mod Factkinds;

pub mod Mined;

pub mod Trees;

pub mod Tree;

pub mod Adapters;

pub mod Adapter;

pub mod Capability;

pub mod Compositions;

pub mod Route;

pub mod Routes;

pub mod Manifests;

pub mod Commands;

pub mod Service;

pub mod Services;

pub mod Channel;

pub mod Channels;

pub mod Conditions;

pub mod Proxy;

pub mod Proxies;

pub mod Schemas;

pub mod Rails;

pub mod Subscriptions;

pub mod Touches;

pub mod Select;

pub mod Emulate;

pub mod Derived;

pub mod Decisions;

pub mod Substitutions;

pub mod Replay;

pub mod Boundary;

pub mod Machines;

pub mod Advance;

pub mod Extensions;

pub mod Keybindings;

pub mod Menus;

pub mod Query;

pub mod Eval;

pub mod Keys;

pub mod Key;

pub mod Holes;

pub mod Checks;

pub mod Cascade;

pub mod Check;

pub mod Derive;

pub mod Gate;

pub mod Rail;

pub mod Diagnostics;

pub mod Reduction;

pub mod Reductions;

pub mod Reducers;

pub mod Feature;

pub mod Features;

pub mod Reduce;

pub mod Manifest;

pub mod Diff;

pub mod Requirement;

pub mod Receipts;

pub mod Selection;

pub mod Uses;

pub mod Needs;

pub mod Aliases;

pub mod Type;

pub mod Walk;

pub mod Statefamilies;

pub mod Events;

pub mod Notice;

pub mod Chain;

pub mod Env;

pub mod Rounds;

pub mod Explore;

pub mod Dispatch;

pub mod References;

pub mod Reference;

pub mod Families;

pub mod Family;

pub mod Plans;

pub mod Changes;

pub mod Code;

pub mod Unknown;

pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Form =
		M!(Take_Some_Or(crate::Console::Commands::Classify(Words[0]), Each, {
			println!("unknown command `{}`; type `help`", Words[0]);

			return Ok(());
		}));

	match Form {
		crate::Console::Commands::Form::Quit
		| crate::Console::Commands::Form::Exit => return Ok(()),

		crate::Console::Commands::Form::Help => super::Help(),

		crate::Console::Commands::Form::Watch => {
			Watch::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Exits => {
			Exits::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Terminal => {
			Terminal::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Errors => {
			Errors::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::IPC => IPC::Fn(Path, Words, Watched)?,

		crate::Console::Commands::Form::Position => {
			Position::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Inventory => {
			Inventory::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::State => super::State(Path)?,

		crate::Console::Commands::Form::Capabilities => {
			Capabilities::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Propose => {
			Propose::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Claim => {
			Claim::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Ports => {
			Ports::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Port => Port::Fn(Path, Words, Watched)?,

		crate::Console::Commands::Form::Review => {
			Review::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Admit
		| crate::Console::Commands::Form::Refuse
		| crate::Console::Commands::Form::Retire => {
			Admit_Refuse_Retire::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Corpus => {
			Corpus::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Replayturns => {
			Replayturns::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Candidates => {
			Candidates::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Candidate => {
			Candidate::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Tools => {
			Tools::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Tool => Tool::Fn(Path, Words, Watched)?,

		crate::Console::Commands::Form::Sessions => {
			Sessions::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Session => {
			Session::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Turns => {
			Turns::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Factkinds => {
			Factkinds::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Mined => {
			Mined::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Trees => {
			Trees::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Tree => Tree::Fn(Path, Words, Watched)?,

		crate::Console::Commands::Form::Adapters => {
			Adapters::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Adapter => {
			Adapter::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Capability => {
			Capability::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Compositions => {
			Compositions::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Route => {
			Route::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Routes => {
			Routes::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Manifests => {
			Manifests::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Commands => {
			Commands::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Service => {
			Service::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Services => {
			Services::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Channel => {
			Channel::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Channels => {
			Channels::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Conditions => {
			Conditions::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Proxy => {
			Proxy::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Proxies => {
			Proxies::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Schemas => {
			Schemas::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Rails => {
			Rails::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Subscriptions => {
			Subscriptions::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Touches => {
			Touches::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Select => {
			Select::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Emulate => {
			Emulate::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Derived => {
			Derived::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Decisions => {
			Decisions::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Substitutions => {
			Substitutions::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Replay => {
			Replay::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Boundary => {
			Boundary::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Machines => {
			Machines::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Advance => {
			Advance::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Extensions => {
			Extensions::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Keybindings => {
			Keybindings::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Menus => {
			Menus::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Query => {
			Query::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Eval => Eval::Fn(Path, Words, Watched)?,

		crate::Console::Commands::Form::Keys => Keys::Fn(Path, Words, Watched)?,

		crate::Console::Commands::Form::Key => Key::Fn(Path, Words, Watched)?,

		crate::Console::Commands::Form::Holes => {
			Holes::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Checks => {
			Checks::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Cascade => {
			Cascade::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Check => {
			Check::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Derive => {
			Derive::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Gate => Gate::Fn(Path, Words, Watched)?,

		crate::Console::Commands::Form::Rail => Rail::Fn(Path, Words, Watched)?,

		crate::Console::Commands::Form::Diagnostics => {
			Diagnostics::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Reduction => {
			Reduction::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Reductions => {
			Reductions::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Reducers => {
			Reducers::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Feature => {
			Feature::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Features => {
			Features::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Reduce => {
			Reduce::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Manifest => {
			Manifest::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Diff => Diff::Fn(Path, Words, Watched)?,

		crate::Console::Commands::Form::Requirement => {
			Requirement::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Receipts => {
			Receipts::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Selection => {
			Selection::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Uses => Uses::Fn(Path, Words, Watched)?,

		crate::Console::Commands::Form::Needs => {
			Needs::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Aliases => {
			Aliases::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Type => Type::Fn(Path, Words, Watched)?,

		crate::Console::Commands::Form::Walk => Walk::Fn(Path, Words, Watched)?,

		crate::Console::Commands::Form::Statefamilies => {
			Statefamilies::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Events => {
			Events::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Notice => {
			Notice::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Chain => {
			Chain::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Env => Env::Fn(Path, Words, Watched)?,

		crate::Console::Commands::Form::Rounds => {
			Rounds::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Explore => {
			Explore::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Dispatch => {
			Dispatch::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::References => {
			References::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Reference => {
			Reference::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Families => {
			Families::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Family => {
			Family::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Machine => super::Machine(Path, Words)?,

		crate::Console::Commands::Form::Plans => {
			Plans::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Changes => {
			Changes::Fn(Path, Words, Watched)?
		},

		crate::Console::Commands::Form::Code => Code::Fn(Path, Words, Watched)?,

		crate::Console::Commands::Form::Abilities
		| crate::Console::Commands::Form::Hole
		| crate::Console::Commands::Form::Land
		| crate::Console::Commands::Form::Meaning
		| crate::Console::Commands::Form::Member
		| crate::Console::Commands::Form::Schema
		| crate::Console::Commands::Form::When => Unknown::Fn(Path, Words, Watched)?,
	}

	Ok(())
}
