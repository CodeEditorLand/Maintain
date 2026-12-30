//! # Build::Driver::CLI::Compile::Compile_Wind: Compile Wind (Rest compile + tsc) so its `Target/IPC` tables are current
//!
//! ## Contract
//!
//! - `Fn(Root, Environment, Release) -> Type<()>`: run
//!   `Element/Wind/Source/prepublishOnly.sh` (two Rest Compile passes and `tsc
//!   -p tsconfig.json`) with the resolved `RestBinary` and child `PATH`.
//! - `Input_Digest(Root) -> Result<String, String>`: FNV-1a 64-bit lowercase
//!   hex digest over the sorted repository-relative paths and bytes of every
//!   file under `Element/Wind/Source` (Source/Configuration, Source/**,
//!   generated protocol intake and the script itself),
//!   `Element/Wind/tsconfig.json` and `Element/Wind/package.json`; computed
//!   without running Rest Compile or tsc. Propagates unreadable inputs and
//!   refuses a missing manifest.
//! - `Output_Digest(Root) -> Result<String, String>`: FNV-1a 64-bit lowercase
//!   hex digest over the content-addressed `Hosted::Digest::Tree::Directory`
//!   digests of `Element/Wind/Configuration` and `Element/Wind/Target` plus the
//!   recursive `Wind_IPC_Digest`; refuses missing, unreadable or empty Wind
//!   outputs so the Rest/Tree marker can never accept stale outputs.
//! - `Generator`: semantic generator identity of the Wind compile stage
//!   (`Maintain.Wind.Compile@1`).
//! - `Identity(Root, Environment, Release, Input_Digest, Rewrite_Digest) ->
//!   Result<Identity, String>`: the `Hosted::Stage::Cache` identity over the
//!   Wind input digest, the Rest rewrite digest and the configuration digest
//!   of the stage, release mode and resolved build environment.
//! - `Fingerprint_Of(Root) -> Result<Fingerprint, String>`: the semantic output
//!   fingerprint (directory digests of `Configuration` and `Target`, recursive
//!   `Target/IPC` digest and the combined digest); `Output_Digest` returns the
//!   combined digest.
//! - `Outputs_Current(Root, Outputs, Capture) -> Output_State`: verifies the
//!   recorded `Element/Wind/Configuration` and `Element/Wind/Target` directory
//!   output rows against a fresh fingerprint, refusing missing/unreadable/empty
//!   outputs and capturing the fingerprint for the caller.

/// Compile Wind (Rest compile + tsc) so its `Target/IPC` tables are current
/// before any consumer (Rest tree, polyfill bundle) reads them.
pub(crate) fn Fn(
	Root:&std::path::Path,

	Environment:&BBTreeMap<String, String>,

	Release:bool,
) -> Type<()> {
	let WindDirectory = Root.join("Element/Wind");

	// Same child `PATH` rule as Cocoon: host separator and the resolved shell
	// directory, never a literal `:`.
	let WindPath = ::Runtime::Shell::Environment::Path::Fn(&[WindDirectory
		.join("node_modules")
		.join(".bin")]);

	// The script and the package scripts it starts use `Rest` (through
	// `RestBinary` or `../../Target/debug/Rest`); pass the host-suffixed
	// resolved binary so Windows does not need a bare `Rest` on `PATH`.
	let RestBinary = match Environment.get("RestBinary") {
		Some(Value) => Value.clone(),

		None => {
			Spatial::Path::Slash::Fn(&Constructive::Requirement::Binary::Fn(
				"Rest", Root, Release,
			))
		},
	};

	let mut Extra:Vec<(String, String)> = Environment
		.iter()
		.map(|(Key, Value)| (Key.clone(), Value.clone()))
		.collect();

	Extra.push((String::from("RestBinary"), RestBinary));

	Extra.push((String::from("PATH"), WindPath));

	let Specification =
		Hosted::Process::Specification::New(::Runtime::Shell::Resolve::Program::Fn())
			.With_Arguments(["Source/prepublishOnly.sh"])
			.With_WorkingDirectory(WindDirectory.clone())
			.With_Environment(Extra)
			.With_Stdin(Hosted::Process::Stdin::Inherit)
			.With_Stdout(Hosted::Process::Output::Inherit)
			.With_Stderr(Hosted::Process::Output::Inherit);

	let Cancel = Hosted::Process::Cancellation::New();

	let Outcome = Hosted::Process::Run::Block(&Specification, &Cancel)
		.map_err(|Cause| {
			Enum::Command(format!("wind prepublishOnly: {Cause}"))
		})?;

	if !Outcome.Success {
		return Err(Enum::Refused(format!(
			"wind prepublishOnly failed: exit code {:?}",
			Outcome.ExitCode
		)));
	}

	Ok(())
}

/// Semantic generator identity of the Wind compile stage.
pub const Generator:&str = "Maintain.Wind.Compile@1";

/// Semantic content fingerprint of Wind's compiled outputs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Fingerprint {
	/// `Hosted::Digest::Tree::Directory` digest of `Element/Wind/Configuration`.
	pub(crate) Configuration:String,

	/// `Hosted::Digest::Tree::Directory` digest of `Element/Wind/Target`.
	pub(crate) Target:String,

	/// Recursive `Wind_IPC_Digest` of `Element/Wind/Target/IPC`.
	pub(crate) IPC:String,

	/// Combined semantic output digest over the three digests.
	pub(crate) Combined:String,
}

impl Fingerprint {
	/// Stage-cache output rows for the two directory outputs.
	pub(crate) fn Rows(&self) -> Vec<Hosted::Stage::Cache::Output> {
		vec![
			Hosted::Stage::Cache::Output {
				At:String::from("Element/Wind/Configuration"),

				Digest:self.Configuration.clone(),
			},

			Hosted::Stage::Cache::Output {
				At:String::from("Element/Wind/Target"),

				Digest:self.Target.clone(),
			},
		]
	}
}

/// The `Hosted::Stage::Cache` identity of one Wind compile run.
pub(crate) fn Identity(
	Root:&std::path::Path,

	Environment:&BBTreeMap<String, String>,

	Release:bool,

	Input_Digest:&str,

	Rewrite_Digest:&str,
) -> Result<Hosted::Stage::Cache::Identity, String> {
	let Stage_Root =
		std::fs::canonicalize(Root).unwrap_or_else(|_| Root.to_path_buf());

	let Slot = format!(
		"wind-{}",
		Hosted::Stage::Digest_Text(&Stage_Root.display().to_string())
	);

	let Input = Hosted::Stage::Digest_Parts(&[
		"land.wind-compile-input/1",
		Input_Digest,
		Rewrite_Digest,
	]);

	let Environment_Text = Environment
		.iter()
		.map(|(Key, Value)| format!("{Key}={Value}"))
		.collect::<Vec<String>>()
		.join("\n");

	let Configuration =
		::Generator::Provenance::Digest::Configuration_Digest(&[
			("stage", "maintain-wind-compile"),
			(
				"release",
				match Release {
					true => "release",

					false => "debug",
				},
			),
			("environment", Environment_Text.as_str()),
		]);

	let Identity = Hosted::Stage::Cache::Identity::New(
		"maintain-wind-compile",
		&Slot,
		Generator,
	)
	.With_Input(&Input)
	.With_Configuration(&Configuration);

	if !Identity.Valid() {
		return Err(String::from("invalid wind compile stage identity"));
	}

	Ok(Identity)
}

/// Verify the recorded Wind directory output rows against a fresh fingerprint.
pub(crate) fn Outputs_Current(
	Root:&std::path::Path,

	Outputs:&[Hosted::Stage::Cache::Output],

	Capture:&std::cell::RefCell<Option<Fingerprint>>,
) -> Hosted::Stage::Cache::Output_State {
	if Outputs.is_empty() {
		return Hosted::Stage::Cache::Output_State::Missing;
	}

	if Outputs.len() != 2 {
		return Hosted::Stage::Cache::Output_State::Changed;
	}

	let Configuration = Root.join("Element/Wind/Configuration");

	let Target = Root.join("Element/Wind/Target");

	let IPC = Root.join("Element/Wind/Target/IPC");

	if std::fs::symlink_metadata(&Configuration).is_err()
		|| std::fs::symlink_metadata(&Target).is_err()
		|| std::fs::symlink_metadata(&IPC).is_err()
	{
		return Hosted::Stage::Cache::Output_State::Missing;
	}

	let Current = match Fingerprint_Of(Root) {
		Ok(Current) => Current,

		Err(_) => return Hosted::Stage::Cache::Output_State::Changed,
	};

	let mut State = Hosted::Stage::Cache::Output_State::Current;

	let mut Seen_Configuration = false;

	let mut Seen_Target = false;

	for Each in Outputs {
		match Each.At.as_str() {
			"Element/Wind/Configuration" => {
				Seen_Configuration = true;

				if Each.Digest != Current.Configuration {
					State = Hosted::Stage::Cache::Output_State::Changed;
				}
			},

			"Element/Wind/Target" => {
				Seen_Target = true;

				if Each.Digest != Current.Target {
					State = Hosted::Stage::Cache::Output_State::Changed;
				}
			},

			_ => return Hosted::Stage::Cache::Output_State::Changed,
		}
	}

	if !Seen_Configuration || !Seen_Target {
		return Hosted::Stage::Cache::Output_State::Changed;
	}

	*Capture.borrow_mut() = Some(Current);

	State
}

/// Digest of Wind's compile inputs without running Rest Compile or tsc.
pub(crate) fn Input_Digest(Root:&std::path::Path) -> Result<String, String> {
	let Source = Root.join("Element/Wind/Source");

	let mut Paths:Vec<std::path::PathBuf> = Vec::new();

	super::Collect_Rewrite_Sources::Fn(&Source, &mut Paths)?;

	for Name in ["tsconfig.json", "package.json"] {
		let Path = Root.join("Element/Wind").join(Name);

		if !Path.is_file() {
			return Err(format!(
				"wind input {} is missing: {}",
				Name,
				Path.display()
			));
		}

		Paths.push(Path);
	}

	let mut Entries:Vec<(String, std::path::PathBuf)> = Paths
		.into_iter()
		.map(|Path| (Spatial::Path::Relative_Or::Fn(Root, &Path), Path))
		.collect();

	Entries.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	Entries.dedup_by(|Left, Right| Left.0 == Right.0);

	let mut Stream = Hosted::Digest::Fnv64::Struct::New();

	Stream.Update(b"land.wind-input/1\n");

	for (Relative, Path) in Entries {
		let Length = std::fs::metadata(&Path)
			.map_err(|Why| format!("{}: {Why}", Path.display()))?
			.len();

		Stream.Update(Relative.as_bytes());

		Stream.Update(&[0u8]);

		Stream.Update(&Length.to_be_bytes());

		Hosted::Digest::Fnv64::Read_Into(&Path, &mut Stream)
			.map_err(|Why| format!("{}: {Why}", Path.display()))?;
	}

	Ok(Hosted::Digest::Fnv64::Format(Stream.Finish()))
}

/// Digest of Wind's compiled outputs: `Configuration/`, `Target/` and the
/// recursive `Target/IPC` tables; refuses missing or unreadable outputs.
pub(crate) fn Output_Digest(Root:&std::path::Path) -> Result<String, String> {
	Fingerprint_Of(Root).map(|Each| Each.Combined)
}

/// Semantic fingerprint of Wind's compiled outputs.
pub(crate) fn Fingerprint_Of(
	Root:&std::path::Path,
) -> Result<Fingerprint, String> {
	let Configuration = Root.join("Element/Wind/Configuration");

	let Target = Root.join("Element/Wind/Target");

	let (Configuration_Digest, _) =
		Hosted::Digest::Tree::Directory(&Configuration).map_err(|Why| {
			format!(
				"wind configuration output {}: {Why}",
				Configuration.display()
			)
		})?;

	let (Target_Digest, _) =
		Hosted::Digest::Tree::Directory(&Target).map_err(|Why| {
			format!("wind target output {}: {Why}", Target.display())
		})?;

	let IPC = super::Wind_IPC_Digest::Fn(Root)?;

	let Material = format!(
		"land.wind-output/1\n{Configuration_Digest}\n{Target_Digest}\n{IPC}\n"
	);

	let Combined = Hosted::Digest::Fnv64::Fn(Material.as_bytes());

	Ok(Fingerprint {
		Configuration:Configuration_Digest,

		Target:Target_Digest,

		IPC,

		Combined,
	})
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;
use colored::Colorize;
use ::Generator::Runtime::Error::{Enum, Result::Type};
use ::Runtime::Command::Stream;

use crate::{
	Build::Driver::CLI::{
		Compile::{
			Collect_Rewrite_Sources::Fn as Collect_Rewrite_Sources,
			Compile_Cocoon::Fn as Compile_Cocoon,
			Rest_Rewrite_Digest::Fn as Rest_Rewrite_Digest,
			Wind_IPC_Digest::Fn as Wind_IPC_Digest,
		},
		Environment::{
			Featureless_Defaults::Fn as Featureless_Defaults,
			Prepare_Embedded_Frontend::Fn as Prepare_Embedded_Frontend,
			Publish_Environment::Fn as Publish_Environment,
			Relevant::Fn as Relevant,
			Web::Fn as Web,
		},
		Producer::Rest_Producer::Struct as Rest_Producer,
		Resolve::{
			Build::Fn as Build,
			Dispatch::Fn as Dispatch,
			Route_Profiles::Fn as Route_Profiles,
			Route_Show::Fn as Route_Show,
			VariantBuild::Fn as VariantBuild,
		},
		Size::{Dir_Bytes::Fn as Dir_Bytes, Size::Fn as Size},
		Stage::{
			Execute::Fn as Execute,
			Prepare::Fn as Prepare,
			Server::Fn as Server,
			Stage_Sidecar::Fn as Stage_Sidecar,
			TauriConfigOverride::Fn as TauriConfigOverride,
		},
	},
	CLI::Build::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
};
use self::Fn as Compile_Wind;
