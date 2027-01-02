//! # CLIEliminate::Process::Propagate: workspace-wide async caller propagation for promoted exports
//!
//! ## Contract
//!
//! - `Fn(Files:&[PathBuf], Options:&CLIEliminateCLIEliminate) -> Result::Type<Outcome>`:
//!   plan every selected file in memory through `File::Plan::Fn`, diff each
//!   file's newly promoted exported async functions through
//!   `Stage::TypeScript::Promotion::Fn`, and when any promotion exists read the
//!   workspace module snapshot and alias rules, run
//!   `Stage::TypeScript::Propagate::Plan::Fn`, and return the selected and
//!   caller module texts with concrete refused-promotion messages.
//! - `MUST` refuse a blocked promotion by adding its origin export to the
//!   per-module denied list and re-planning the selected files, repeating until
//!   every remaining promotion propagates or all are refused; return an error
//!   when a blocker repeats or the 64-round bound is reached.
//! - `MUST NOT` write or print anything; `Run` owns output and writes.
//! - Refuses a transform or manifest parse failure as the runtime `Refused`
//!   error (mechanism: `?`/mapping).
//!
//! ## Limits
//!
//! - Does not write partial caller edits on a blocked outcome: the origin
//!   promotion is refused and the file re-planned with that export denied.
//! - Reads every non-declaration script module under `Runtime::Root` only when
//!   a promotion exists.

/// One resulting file text, selected or caller-discovered.
pub(in crate::Process) struct PlannedFile {
	/// The file path to write or preview.
	pub FilePath: std::path::PathBuf,

	/// Whether the file is one of the CLI-selected files.
	pub Selected: bool,

	/// The final text after transform, denial and caller propagation.
	pub Text: String,

	/// Bindings inlined in the selected file's own transform.
	pub Bindings: usize,

	/// Whether the final text differs from the original or was transformed.
	pub Modified: bool,
}

/// The result of one planned Eliminate pass.
pub(in crate::Process) struct Outcome {
	/// Number of selected files processed.
	pub FilesProcessed: usize,

	/// Selected files in discovery order, then modified caller files.
	pub Files: Vec<PlannedFile>,

	/// Concrete refused-promotion messages.
	pub Refused: Vec<String>,
}

/// Plan the selected files and propagate every promoted export to its callers.
///
/// # Errors
///
/// Returns the runtime error when a file cannot be read/transformed or a
/// promotion cannot be resolved and repeats.
pub(in crate::Process) fn Fn(
	Files: &[std::path::PathBuf],

	Options: &crate::CLIEliminateCLIEliminate,
) -> ::Generator::Runtime::Error::Result::ErrorResultType<Outcome> {
	let mut Denied: Vec<(String, Vec<String>)> = Vec::new();

	let mut Refused: Vec<String> = Vec::new();

	for _Attempt in 0..64usize {
		let Snapshot = Denied.clone();

		let Plans = ::Runtime::Pool::Ordered::Each::Fn(
			Files,
			|FilePath: &std::path::PathBuf| {
				let Key = super::Workspace::Path::Encode(FilePath);

				let DenyList = match Snapshot
					.iter()
					.find(|(Each, _)| Each == &Key)
				{
					Some((_, List)) => List.clone(),

					None => Vec::new(),
				};

				super::File::Plan::Fn(FilePath, Options, &DenyList)
			},
		)?;

		let mut Promotions: Vec<
			Eliminate::Stage::TypeScript::Propagate::Plan::PromotionRow,
		> = Vec::new();

		for Plan in &Plans {
			let Exports = Eliminate::Stage::TypeScript::Promotion::Fn(
				&Plan.Original,
				&Plan.Text,
				&Plan.FilePath.display().to_string(),
			)
			.map_err(|Cause| {
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
					Cause.to_string(),
				)
			})?;

			for Export in Exports {
				Promotions.push(
					Eliminate::Stage::TypeScript::Propagate::Plan::PromotionRow {
						Module: Plan.Key.clone(),

						Export,
					},
				);
			}
		}

		match Promotions.is_empty() {
			true => {
				return Ok(Finish(
					Files.len(),
					Plans,
					Vec::new(),
					Vec::new(),
					Refused,
				));
			},

			false => {},
		}

		let Root = match ::Runtime::Root::Fn::Fn() {
			Ok(Root) => Root,

			Err(_) => {
				let Blockers: Vec<
					Eliminate::Stage::TypeScript::Propagate::Plan::BlockerRow,
				> = Promotions
					.iter()
					.map(|Each| {
						Eliminate::Stage::TypeScript::Propagate::Plan::BlockerRow {
							Origin: Each.clone(),

							Module: Each.Module.clone(),

							Reason: "workspace root could not be resolved; exported promotion needs workspace-wide caller propagation".to_string(),
						}
					})
					.collect();

				match AddBlockers(&mut Denied, &mut Refused, Blockers) {
					true => continue,

					false => {
						return Err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
							"promoted exports remain blocked".to_string(),
						));
					},
				}
			},
		};

		let Rows = super::Workspace::Modules::Fn(&Root)?;

		let Aliases = super::Workspace::Aliases::Fn(&Root);

		let mut Input = Vec::new();

		let mut Originals: Vec<(String, String)> = Vec::new();

		for Row in Rows {
			Originals.push((Row.Path.clone(), Row.Text.clone()));

			Input.push(Row);
		}

		for Plan in &Plans {
			match Input
				.iter_mut()
				.find(|Each| Each.Path.as_str() == Plan.Key.as_str())
			{
				Some(Existing) => Existing.Text = Plan.Text.clone(),

				None => {
					Originals.push((Plan.Key.clone(), Plan.Original.clone()));

					Input.push(
						Eliminate::Stage::TypeScript::Propagate::Module::ModuleRow {
							Path: Plan.Key.clone(),

							Text: Plan.Text.clone(),
						},
					);
				},
			}
		}

		match Eliminate::Stage::TypeScript::Propagate::Plan::Fn(
			&Input,
			&Promotions,
			&Aliases,
		) {
			Eliminate::Stage::TypeScript::Propagate::Plan::Outcome::Blocked(
				Blockers,
			) => {
				match AddBlockers(&mut Denied, &mut Refused, Blockers) {
					true => continue,

					false => {
						return Err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
							"promoted exports remain blocked".to_string(),
						));
					},
				}
			},

			Eliminate::Stage::TypeScript::Propagate::Plan::Outcome::Updated(
				Updated,
			) => {
				return Ok(Finish(
					Files.len(),
					Plans,
					Updated,
					Originals,
					Refused,
				));
			},
		}
	}

	Err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
		"eliminate async propagation did not converge within 64 refusal rounds"
			.to_string(),
	))
}

/// Build the final planned file rows from selected plans and updated modules.
fn Finish(
	SelectedCount: usize,

	Plans: Vec<super::File::Plan::FilePlan>,

	Updated: Vec<
		Eliminate::Stage::TypeScript::Propagate::Module::ModuleRow,
	>,

	Originals: Vec<(String, String)>,

	Refused: Vec<String>,
) -> Outcome {
	let SelectedKeys: Vec<String> =
		Plans.iter().map(|Each| Each.Key.clone()).collect();

	let mut Files: Vec<PlannedFile> = Vec::new();

	for Plan in Plans {
		let Text = match Updated
			.iter()
			.find(|Each| Each.Path.as_str() == Plan.Key.as_str())
		{
			Some(Row) => Row.Text.clone(),

			None => Plan.Text.clone(),
		};

		let Modified = Plan.Stats.FilesModified > 0 || Text != Plan.Original;

		let Bindings = Plan.Stats.BindingsInlined;

		Files.push(PlannedFile {
			FilePath: Plan.FilePath,

			Selected: true,

			Text,

			Bindings,

			Modified,
		});
	}

	for Row in Updated {
		match SelectedKeys
			.iter()
			.any(|Key| Key.as_str() == Row.Path.as_str())
		{
			true => continue,

			false => {},
		}

		let Original = Originals
			.iter()
			.find(|(Key, _)| Key.as_str() == Row.Path.as_str())
			.map(|(_, Text)| Text.as_str())
			.unwrap_or("");

		match Row.Text != Original {
			true => Files.push(PlannedFile {
				FilePath: std::path::PathBuf::from(&Row.Path),

				Selected: false,

				Text: Row.Text,

				Bindings: 0,

				Modified: true,
			}),

			false => {},
		}
	}

	Outcome { FilesProcessed: SelectedCount, Files, Refused }
}

/// Record blockers and deny their origin promotions; true when a new denial was added.
fn AddBlockers(
	Denied: &mut Vec<(String, Vec<String>)>,

	Refused: &mut Vec<String>,

	Blockers: Vec<Eliminate::Stage::TypeScript::Propagate::Plan::BlockerRow>,
) -> bool {
	let mut Added = false;

	for Blocker in Blockers {
		let Message = format!(
			"refused promotion {} export '{}': caller {}: {}",
			Blocker.Origin.Module, Blocker.Origin.Export, Blocker.Module, Blocker.Reason
		);

		match Refused.iter().any(|Each| Each == &Message) {
			true => {},

			false => Refused.push(Message),
		}

		match Deny(Denied, &Blocker.Origin) {
			true => Added = true,

			false => {},
		}
	}

	Added
}

/// Add one origin export to the denied list; true when it was not there yet.
fn Deny(
	Denied: &mut Vec<(String, Vec<String>)>,

	Origin: &Eliminate::Stage::TypeScript::Propagate::Plan::PromotionRow,
) -> bool {
	match Denied
		.iter()
		.position(|(Module, _)| Module.as_str() == Origin.Module.as_str())
	{
		Some(Index) => {
			match Denied[Index]
				.1
				.iter()
				.any(|Each| Each.as_str() == Origin.Export.as_str())
			{
				true => false,

				false => {
					Denied[Index].1.push(Origin.Export.clone());

					true
				},
			}
		},

		None => {
			Denied.push((Origin.Module.clone(), vec![Origin.Export.clone()]));

			true
		},
	}
}