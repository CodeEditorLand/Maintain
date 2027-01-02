//! # Build::Transaction::Process: the build transaction
//!
//! ## Contract
//!
//! - `Fn(&Argument::Struct) -> Result<(), Enum>`: validates the project
//!   directory and configuration, guards `Cargo.toml` and the Tauri config,
//!   derives the product name and bundle identifier from the flavours, renames
//!   the manifest, reads the version, resolves and stages the Node.js sidecar
//!   (an explicit version wins; an unspecified one selects the highest
//!   installed SideCar major numerically), edits the Tauri configuration,
//!   injects `LSEnvironment` on macOS, runs the command, cleans the temporary
//!   sidecar directories and restores the guarded files.
//! - `MUST` each edited file has exactly one guard and is restored on drop.
//! - `MUST` the first failure propagate and leave the guards to restore.
//! - `MUST` forward `CargoFeatures` to a `pnpm tauri build` command only when
//!   `--features`/`-f` is not already present.
//! - Runs the final build command through `Hosted::Process::Run::Block` with
//!   inherited stdin/stdout/stderr, the current directory, the resolved shell
//!   `PATH` and `CocoonTierDefine` environment; spawn/wait failures become
//!   `Enum::IO` and a non-zero exit becomes `Enum::Shell(Shell_Exit)`.
//! - Refuses a missing project directory (`Enum::Missing`), a missing Tauri
//!   configuration (`Enum::Config`), an empty command (`Enum::NoCommand`), an
//!   existing backup (`Guard` -> `Enum::Exists`), a non-zero build
//!   (`Enum::Shell`), an unprovisioned Node sidecar (`Enum::Sidecar`), an
//!   unsupported target (`Enum::Target`) and IO/parse/edit errors (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not choose the command or the flavour words; the caller states them.
//! - A child that dies without an exit code is reported as `Shell_Exit::Signal`;
//!   the Unix signal number is not carried.
//! - Does not keep the `Cargo.toml` and Tauri configuration edits after the
//!   build returns; the guards restore them. The macOS `Info.plist` guard is
//!   disarmed so its edit persists.
//! - Removes the staged `Binary/` and `bin/` sidecar directories under the
//!   project directory after the command finishes or fails; an absent directory
//!   is ignored.
//!
//! Implementation detail: `CargoFile`, `JSONFile`, `JSONFiveFile`,
//! `PlistFile`, `IDDelimiter` and `NameDelimiter` are the file names and
//! separators this orchestration alone reads.

/// Prepare the project, run the command, and restore the project.
///
/// # Errors
///
/// Returns `Enum::Missing` for an absent project directory, `Enum::Config` for
/// an absent Tauri configuration, `Enum::NoCommand` for an empty command,
/// `Enum::Target` when the target triple cannot be detected, `Enum::Shell` for
/// a non-zero build status, `Enum::Exists` for an existing backup, and an
/// `Enum` conversion for IO, parse and edit failures.
pub fn Fn(Argument: &BuildArgument) -> Result<(), BuildError> {
	Report::Line(Word::Note, &["Starting build orchestration..."]);

	// Tier fan-out observability.
	match Argument.CargoFeatures.as_deref().filter(|Value| !Value.is_empty()) {
		Some(Features) => {
			Report::Detail(
				Word::Note,
				&[&format!("Cargo features: {}", Features)],
			);
		},

		None => {},
	}

	match Argument.CocoonTierDefine.as_deref().filter(|Value| !Value.is_empty())
	{
		Some(Defines) => {
			Report::Detail(
				Word::Note,
				&[&format!("Cocoon tier defines: {}", Defines)],
			);
		},

		None => {},
	}

	let ProjectDir = PathBuf::from(&Argument.Directory);

	match ProjectDir.is_dir() {
		true => {},

		false => {
			return Err(BuildError::Missing(ProjectDir));
		},
	}

	let CargoPath = ProjectDir.join(CargoFile);

	let ConfigPath = {
		let JSONFive = ProjectDir.join(JSONFiveFile);

		match JSONFive.exists() {
			true => JSONFive,

			false => ProjectDir.join(JSONFile),
		}
	};

	match ConfigPath.exists() {
		true => {},

		false => {
			return Err(BuildError::Config);
		},
	}

	// Resolve the Node sidecar before naming or staging the product: an
	// explicit `--NodeVersion`/`NODE_VERSION` wins when provisioned, an
	// unspecified one selects the highest installed SideCar major numerically.
	let Root = std::env::current_dir()?;

	let Triple = Detect::Fn().map_err(BuildError::Target)?;

	let SelectedNodeVersion = ::BuildTarget::Node::Resolve::Fn(
		&Root,
		&Triple,
		Argument.NodeVersion.as_deref(),
	)
	.map_err(BuildError::Sidecar)?;

	// Create guards for file backup and restoration.
	let CargoGuard = Guard::New(CargoPath.clone(), "Cargo.toml".to_string())?;

	let ConfigGuard =
		Guard::New(ConfigPath.clone(), "Tauri config".to_string())?;

	let mut NamePartsForProductName = Vec::new();

	let mut NamePartsForID = Vec::new();

	// Include the Node.js environment in the product name.
	match &Argument.Environment {
		Some(NodeValue) => {
			match NodeValue.is_empty() {
				true => {},

				false => {
					let PascalEnvironment = Pascal::Fn(NodeValue);

					match PascalEnvironment.is_empty() {
						true => {},

						false => {
							NamePartsForProductName.push(format!(
								"{}NodeEnvironment",
								PascalEnvironment
							));

							NamePartsForID
								.extend(TextWord::Fn(&PascalEnvironment));

							NamePartsForID.push("node".to_string());

							NamePartsForID.push("environment".to_string());
						},
					}
				},
			}
		},

		None => {},
	}

	// Include the dependency information in the product name.
	match &Argument.Dependency {
		Some(DependencyValue) => {
			match DependencyValue.is_empty() {
				true => {},

				false => {
					let (PascalDepBase, IDDepWord) = match DependencyValue
						.eq_ignore_ascii_case("true")
					{
						true => {
							("Generic".to_string(), vec!["generic".to_string()])
						},

						false => {
							match DependencyValue.split_once('/') {
								Some((Org, Repository)) => {
									(
										format!(
											"{}{}",
											Pascal::Fn(Org),
											Pascal::Fn(Repository)
										),
										{
											let mut Collected =
												TextWord::Fn(&Pascal::Fn(Org));

											Collected.extend(TextWord::Fn(
												&Pascal::Fn(Repository),
											));

											Collected
										},
									)
								},

								None => {
									(
										Pascal::Fn(DependencyValue),
										TextWord::Fn(&Pascal::Fn(
											DependencyValue,
										)),
									)
								},
							}
						},
					};

					match PascalDepBase.is_empty() {
						true => {},

						false => {
							NamePartsForProductName
								.push(format!("{}Dependency", PascalDepBase));

							NamePartsForID.extend(IDDepWord);

							NamePartsForID.push("dependency".to_string());
						},
					}
				},
			}
		},

		None => {},
	}

	// Include the resolved Node.js version in the product name.
	NamePartsForProductName.push(format!("{}NodeVersion", SelectedNodeVersion));

	NamePartsForID.push("node".to_string());

	NamePartsForID.push(SelectedNodeVersion.clone());

	// Include the build flags in the product name.
	if Argument.Bundle.as_ref().is_some_and(|Value| Value == "true") {
		NamePartsForProductName.push("Bundle".to_string());

		NamePartsForID.push("bundle".to_string());
	}

	if Argument.Clean.as_ref().is_some_and(|Value| Value == "true") {
		NamePartsForProductName.push("Clean".to_string());

		NamePartsForID.push("clean".to_string());
	}

	if Argument.Browser.as_ref().is_some_and(|Value| Value == "true") {
		NamePartsForProductName.push("Browser".to_string());

		NamePartsForID.push("browser".to_string());
	}

	if Argument.Compile.as_ref().is_some_and(|Value| Value == "true") {
		NamePartsForProductName.push("Compile".to_string());

		NamePartsForID.push("compile".to_string());
	}

	if Argument.Debug.as_ref().is_some_and(|Value| Value == "true")
		|| Argument.Command.iter().any(|Item| Item.contains("--debug"))
	{
		NamePartsForProductName.push("Debug".to_string());

		NamePartsForID.push("debug".to_string());
	}

	if Argument.Mountain.as_ref().is_some_and(|Value| Value == "true") {
		NamePartsForProductName.push("MountainProfile".to_string());

		NamePartsForID.push("mountain".to_string());

		NamePartsForID.push("profile".to_string());
	}

	if Argument.Electron.as_ref().is_some_and(|Value| Value == "true") {
		NamePartsForProductName.push("ElectronProfile".to_string());

		NamePartsForID.push("electron".to_string());

		NamePartsForID.push("profile".to_string());
	}

	match &Argument.Compiler {
		Some(Variant) => {
			match Variant.is_empty() {
				true => {},

				false => {
					let PascalCompiler = Pascal::Fn(Variant);

					match PascalCompiler.is_empty() {
						true => {},

						false => {
							NamePartsForProductName
								.push(format!("{}Compiler", PascalCompiler));

							NamePartsForID
								.extend(TextWord::Fn(&PascalCompiler));

							NamePartsForID.push("compiler".to_string());
						},
					}
				},
			}
		},

		None => {},
	}

	// Generate the final product name.
	let ProductNamePrefix = NamePartsForProductName.join(NameDelimiter);

	let FinalName = match ProductNamePrefix.is_empty() {
		true => Argument.Name.clone(),

		false => {
			format!("{}{}{}", ProductNamePrefix, NameDelimiter, Argument.Name)
		},
	};

	Report::Detail(
		Word::Note,
		&[&format!("Final generated product name: '{}'", FinalName)],
	);

	// Generate the final bundle identifier.
	NamePartsForID.extend(TextWord::Fn(&Argument.Name));

	let IDSuffix = NamePartsForID
		.into_iter()
		.filter(|Segment| !Segment.is_empty())
		.collect::<Vec<String>>()
		.join(IDDelimiter);

	let FinalID = format!("{}{}{}", Argument.Prefix, IDDelimiter, IDSuffix);

	Report::Detail(
		Word::Note,
		&[&format!("Generated bundle identifier: '{}'", FinalID)],
	);

	// Update Cargo.toml when the product name changed.
	match FinalName != Argument.Name {
		true => {
			Edit::TOML::Fn(&CargoPath, &Argument.Name, &FinalName)?;
		},

		false => {},
	}

	// Read the version the renamed manifest states.
	let VersionText = Hosted::Scan::File::Text(&CargoPath)?;

	let AppVersion = toml::from_str::<Manifest::BuildManifest>(&VersionText)?
		.Version()
		.to_string();

	// Stage the resolved Node.js sidecar.
	let SidecarPath = {
		Report::Detail(
			Word::Note,
			&[&format!("Selected Node.js version: {}", SelectedNodeVersion)],
		);

		let Executable = ::BuildTarget::Node::Executable::Fn(
			&Root,
			&Triple,
			&SelectedNodeVersion,
		);

		// A consistent, temporary directory for the staged binary.
		let DirectorySideCarTemporary = ProjectDir.join("Binary");

		fs::create_dir_all(&DirectorySideCarTemporary)?;

		// The name Tauri will bundle the binary under.
		let PathExecutableDestination = if cfg!(target_os = "windows") {
			DirectorySideCarTemporary.join(format!("node-{}.exe", Triple))
		} else {
			DirectorySideCarTemporary.join(format!("node-{}", Triple))
		};

		Report::Detail(
			Word::Note,
			&[&format!(
				"Staging sidecar from {} to {}",
				Executable.display(),
				PathExecutableDestination.display()
			)],
		);

		fs::copy(&Executable, &PathExecutableDestination)?;

		// On a Unix host, make the copied binary executable.
		#[cfg(not(target_os = "windows"))]
		{
			let mut Permission =
				fs::metadata(&PathExecutableDestination)?.permissions();

			// rwxr-xr-x
			Permission.set_mode(0o755);

			fs::set_permissions(&PathExecutableDestination, Permission)?;

			use std::os::unix::fs::PermissionsExt;
		}

		Some(ExternalBinNode())
	};

	// Update the Tauri configuration and bundle the sidecar.
	Edit::JSON::Fn(
		&ConfigPath,
		&FinalName,
		&FinalID,
		&AppVersion,
		SidecarPath.as_deref(),
	)?;

	// On macOS, inject the dev-control variables into Info.plist.
	#[cfg(target_os = "macos")]
	{
		let PlistPath = ProjectDir.join(PlistFile);

		match PlistPath.exists() {
			true => {
				let PlistEnvironmentVariables = Environment::Plist::Fn();

				match PlistEnvironmentVariables.is_empty() {
					true => {},

					false => {
						let mut PlistGuard = Guard::New(
							PlistPath.clone(),
							"Info.plist".to_string(),
						)?;

						let _ = Edit::Plist::Fn(
							&PlistPath,
							&PlistEnvironmentVariables,
						);

						PlistGuard.Disarm();
					},
				}
			},

			false => {},
		}
	}

	// Execute the build command.
	match Argument.Command.is_empty() {
		true => {
			return Err(BuildError::NoCommand);
		},

		false => {},
	}

	let mut CommandArguments: Vec<String> = Argument.Command.clone();

	if let Some(Features) =
		crate::Build::Driver::CLI::Stage::Tauri_Command::Forward_Cargo_Features(
			&mut CommandArguments,
			"build",
			Argument.CargoFeatures.as_deref(),
		) {
		Report::Detail(
			Word::Note,
			&[&format!(
				"Forwarding Cargo features to `tauri build`: {}",
				Features
			)],
		);
	}

	let Program = if cfg!(target_os = "windows") {
		String::from("cmd")
	} else {
		Hosted::Environment::Toolchain::Search::Program(&CommandArguments[0])
	};

	let Arguments: Vec<String> = if cfg!(target_os = "windows") {
		let mut Arguments = vec![String::from("/C")];

		Arguments.extend(CommandArguments.iter().cloned());

		Arguments
	} else {
		CommandArguments[1..].to_vec()
	};

	let mut Extra: Vec<(String, String)> = Vec::new();

	// The package scripts this command starts invoke `sh`; carry the resolved
	// POSIX shell's directory on `PATH` so a plain cmd/PowerShell host does not
	// need Git for Windows prepended by hand.
	if ::Runtime::Shell::Resolve::Present::Fn() {
		Extra.push((
			String::from("PATH"),
			::Runtime::Shell::Environment::Path::Fn(&[]),
		));
	}

	match Argument.CocoonTierDefine.as_deref().filter(|Value| !Value.is_empty())
	{
		Some(Defines) => {
			Extra.push((
				String::from(CocoonTierDefineEnvironmentVariable),
				String::from(Defines),
			));
		},

		None => {},
	}

	let Specification = Hosted::Process::Specification::Specification::New(Program)
		.With_Arguments(Arguments)
		.With_WorkingDirectory(env::current_dir()?)
		.With_Environment(Extra)
		.With_Stdin(Hosted::Process::Stdin::Stdin::Inherit)
		.With_Stdout(Hosted::Process::Output::Output::Inherit)
		.With_Stderr(Hosted::Process::Output::Output::Inherit);

	Report::Detail(
		Word::Note,
		&[&format!("Executing final build command: {:?}", Specification)],
	);

	let Outcome = Hosted::Process::Run::Block(
		&Specification,
		&Hosted::Process::Cancellation::New(),
	)
	.map_err(|Why| {
		let Message = match Why {
			Hosted::Process::Error::Error::Spawn { Message, .. }
			| Hosted::Process::Error::Error::Wait { Message }
			| Hosted::Process::Error::Error::Runtime { Message } => Message,
		};

		BuildError::IO(std::io::Error::other(Message))
	})?;

	// Handle a failed build.
	match Outcome.Success {
		true => {},

		false => {
			let TemporarySidecarDir = ProjectDir.join("bin");

			match TemporarySidecarDir.exists() {
				true => {
					let _ = fs::remove_dir_all(&TemporarySidecarDir);
				},

				false => {},
			}

			// The staged `Binary/` sidecar directory is temporary too; the
			// failed build must not leave it behind for the next run to pick
			// up as if it were current.
			let StagedSidecarDir = ProjectDir.join("Binary");

			match StagedSidecarDir.exists() {
				true => {
					let _ = fs::remove_dir_all(&StagedSidecarDir);
				},

				false => {},
			}

			return Err(BuildError::Shell(match Outcome.ExitCode {
				Some(Code) => Shell_Exit::Code(Code),

				None => Shell_Exit::Signal,
			}));
		},
	}

	// Final cleanup of the temporary sidecar directories.
	let TemporarySidecarDir = ProjectDir.join("bin");

	match TemporarySidecarDir.exists() {
		true => {
			fs::remove_dir_all(&TemporarySidecarDir)?;

			Report::Detail(
				Word::Note,
				&["Cleaned up temporary sidecar directory."],
			);
		},

		false => {},
	}

	let StagedSidecarDir = ProjectDir.join("Binary");

	match StagedSidecarDir.exists() {
		true => {
			fs::remove_dir_all(&StagedSidecarDir)?;

			Report::Detail(
				Word::Note,
				&["Cleaned up staged Binary/ sidecar directory."],
			);
		},

		false => {},
	}

	// The guards drop here, restoring `Cargo.toml` and the Tauri
	// configuration to their original state and deleting the backups.
	drop(CargoGuard);

	drop(ConfigGuard);

	Report::Line(Word::Done, &["Build orchestration completed successfully."]);

	Ok(())
}

pub mod CargoFile;

pub mod JSONFile;

pub mod JSONFiveFile;

pub mod PlistFile;

pub mod IDDelimiter;

pub mod NameDelimiter;

pub mod ExternalBinNode;

use std::{env, fs, path::PathBuf};

use Evidential::Record::Word::Enum::RecordWord as Word;
use ::Runtime::Report;
use ::BuildTarget::Detect;
use ::BuildEnvironment::Cocoon::Const as CocoonTierDefineEnvironmentVariable;
use ::BuildEnvironment as Environment;
use ::BuildError::{BuildError, Shell_Exit};
use ::BuildManifest as Manifest;
use ::BuildArgument::BuildArgument;

use crate::Build::{
	Resolution::Text::{Pascal, Word as TextWord},
	Transaction::{
		Edit,
		Guard::TransactionGuard as Guard,
		Process::{
			CargoFile::Const as CargoFile,
			ExternalBinNode::Fn as ExternalBinNode,
			IDDelimiter::Const as IDDelimiter,
			JSONFile::Const as JSONFile,
			JSONFiveFile::Const as JSONFiveFile,
			NameDelimiter::Const as NameDelimiter,
			PlistFile::Const as PlistFile,
		},
	},
};
