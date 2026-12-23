//! # Build::Process: the build transaction
//!
//! ## Contract
//!
//! - `Fn(&Argument::Struct) -> Result<(), Enum>`: validates the project
//!   directory and configuration, guards `Cargo.toml` and the Tauri config,
//!   derives the product name and bundle identifier from the flavours, renames
//!   the manifest, reads the version, stages the Node.js sidecar, edits the
//!   Tauri configuration, injects `LSEnvironment` on macOS, runs the command,
//!   cleans the temporary sidecar directories and restores the guarded files.
//! - `MUST` each edited file has exactly one guard and is restored on drop.
//! - `MUST` the first failure propagate and leave the guards to restore.
//! - `MUST` forward `CargoFeatures` to a `pnpm tauri build` command only when
//!   `--features`/`-f` is not already present.
//! - Refuses a missing project directory (`Enum::Missing`), a missing Tauri
//!   configuration (`Enum::Config`), an empty command (`Enum::NoCommand`), an
//!   existing backup (`Guard` -> `Enum::Exists`), a non-zero build
//!   (`Enum::Shell`), an unsupported target (`Enum::Target`) and IO/parse/edit
//!   errors (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not choose the command or the flavour words; the caller states them.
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

use std::{
	env,
	fs,
	path::PathBuf,
	process::{Command as ProcessCommand, Stdio},
};

use Evidential::Word;

use crate::{
	Build::{
		Argument::Struct,
		Edit,
		Environment,
		Environment::Cocoon::Const as CocoonTierDefineEnvironmentVariable,
		Error::Enum,
		Guard::Struct as Guard,
		Manifest,
		Target::Detect,
		Text::{Pascal, Word as TextWord},
	},
	Runtime::Report,
};

/// The manifest a build renames.
const CargoFile:&str = "Cargo.toml";

/// The Tauri configuration file.
const JSONFile:&str = "tauri.conf.json";

/// The comment-carrying Tauri configuration file.
const JSONFiveFile:&str = "tauri.conf.json5";

/// The Apple bundle template.
const PlistFile:&str = "Info.plist";

/// The separator of the bundle identifier.
const IDDelimiter:&str = ".";

/// The separator of the product name.
const NameDelimiter:&str = "_";

/// The bundled Node sidecar path, read from Rest's Tauri config fact
/// (`bundle.externalBin[0]`) with `Binary/node` as the fallback when the fact
/// is absent or unreadable.
fn ExternalBinNode() -> String {
	let Fallback = "Binary/node".to_string();

	let Ok(Root) = crate::Runtime::Root::Fn() else {
		return Fallback;
	};

	let At = Root.join("Element/Rest/Generated/Fact/tauriConfig.json");

	let Ok(Text) = std::fs::read_to_string(&At) else {
		return Fallback;
	};

	let Ok(Rows) =
		serde_json::from_str::<Vec<Common::TauriConfig::Row::Row>>(&Text)
	else {
		return Fallback;
	};

	Rows.iter()
		.find(|Each| {
			Each.Key == "bundle.externalBin[0]" && Each.Kind == "string"
		})
		.map(|Each| Each.Value.clone())
		.unwrap_or(Fallback)
}

/// Prepare the project, run the command, and restore the project.
///
/// # Errors
///
/// Returns `Enum::Missing` for an absent project directory, `Enum::Config` for
/// an absent Tauri configuration, `Enum::NoCommand` for an empty command,
/// `Enum::Target` when the target triple cannot be detected, `Enum::Shell` for
/// a non-zero build status, `Enum::Exists` for an existing backup, and an
/// `Enum` conversion for IO, parse and edit failures.
pub fn Fn(Argument:&Struct) -> Result<(), Enum> {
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
			return Err(Enum::Missing(ProjectDir));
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
			return Err(Enum::Config);
		},
	}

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

	// Include the Node.js version in the product name.
	match &Argument.NodeVersion {
		Some(Version) => {
			match Version.is_empty() {
				true => {},

				false => {
					NamePartsForProductName
						.push(format!("{}NodeVersion", Version).clone());

					NamePartsForID.push("node".to_string());

					NamePartsForID.push(Version.to_string());
				},
			}
		},

		None => {},
	}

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
	let VersionText = fs::read_to_string(&CargoPath)?;

	let AppVersion =
		toml::from_str::<Manifest::Struct>(&VersionText)?.Version().to_string();

	// Stage the Node.js sidecar when one was selected.
	let SidecarPath = match &Argument.NodeVersion {
		Some(Version) => {
			Report::Detail(
				Word::Note,
				&[&format!("Selected Node.js version: {}", Version)],
			);

			let Triple = Detect::Fn().map_err(Enum::Target)?;

			let Executable = if cfg!(target_os = "windows") {
				PathBuf::from(format!(
					"./Element/SideCar/{}/NODE/{}/node.exe",
					Triple, Version
				))
			} else {
				PathBuf::from(format!(
					"./Element/SideCar/{}/NODE/{}/bin/node",
					Triple, Version
				))
			};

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
				use std::os::unix::fs::PermissionsExt;

				let mut Permission =
					fs::metadata(&PathExecutableDestination)?.permissions();

				// rwxr-xr-x
				Permission.set_mode(0o755);

				fs::set_permissions(&PathExecutableDestination, Permission)?;
			}

			Some(ExternalBinNode())
		},

		None => {
			Report::Detail(
				Word::Note,
				&["No Node.js flavour selected for bundling."],
			);

			None
		},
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
			return Err(Enum::NoCommand);
		},

		false => {},
	}

	let mut CommandArguments:Vec<String> = Argument.Command.clone();

	match CommandArguments.len() >= 3
		&& CommandArguments[0] == "pnpm"
		&& CommandArguments[1] == "tauri"
		&& CommandArguments[2] == "build"
	{
		true => {
			match Argument
				.CargoFeatures
				.as_deref()
				.filter(|Value| !Value.is_empty())
			{
				Some(Features) => {
					match CommandArguments
						.iter()
						.any(|Item| Item == "--features" || Item == "-f")
					{
						true => {},

						false => {
							Report::Detail(
								Word::Note,
								&[&format!(
									"Forwarding Cargo features to `tauri \
									 build`: {}",
									Features
								)],
							);

							CommandArguments.push("--features".to_string());

							CommandArguments.push(Features.to_string());
						},
					}
				},

				None => {},
			}
		},

		false => {},
	}

	let mut ShellCommand = if cfg!(target_os = "windows") {
		let mut Command = ProcessCommand::new("cmd");

		Command.arg("/C").args(&CommandArguments);

		Command
	} else {
		let mut Command = ProcessCommand::new(&CommandArguments[0]);

		Command.args(&CommandArguments[1..]);

		Command
	};

	// The package scripts this command starts invoke `sh`; carry the resolved
	// POSIX shell's directory on `PATH` so a plain cmd/PowerShell host does not
	// need Git for Windows prepended by hand.
	if crate::Runtime::Shell::Present() {
		ShellCommand.env("PATH", crate::Runtime::Shell::Path(&[]));
	}

	match Argument.CocoonTierDefine.as_deref().filter(|Value| !Value.is_empty())
	{
		Some(Defines) => {
			ShellCommand.env(CocoonTierDefineEnvironmentVariable, Defines);
		},

		None => {},
	}

	Report::Detail(
		Word::Note,
		&[&format!("Executing final build command: {:?}", ShellCommand)],
	);

	let Status = ShellCommand
		.current_dir(env::current_dir()?)
		.stdout(Stdio::inherit())
		.stderr(Stdio::inherit())
		.status()?;

	// Handle a failed build.
	match Status.success() {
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

			return Err(Enum::Shell(Status));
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
