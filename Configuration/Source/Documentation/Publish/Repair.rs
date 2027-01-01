//! # Documentation::Publish::Repair: automatic tamper repair and manifest refresh
//!
//! ## Contract
//!
//! - `Outcome`: `Repaired`, `Recorded`, `Success`, `Reason`, `Manifest`.
//! - `Fn(LandRoot, Target, Build_Tree) -> ErrorResultType<Outcome>`: verifies the tree
//!   against its recorded publish manifest. A current tree is returned
//!   unchanged (recording the manifest when none was recorded yet). On a
//!   mismatch:
//!   - when the only difference is extra files absent from the recorded
//!     manifest, the extra files are removed (bounded, one tree only) and the
//!     tree is re-verified against the recorded manifest without rebuilding;
//!   - when a recorded file is changed or missing, or the tree layout/headers/
//!     hashes are invalid, `Build_Tree` re-renders the tree, the manifest is
//!     verified and recorded again.
//! - Emits one `Maintain.Documentation.Publish.<tree>` stage record with
//!   `Cache::Repair` (repaired), `Cache::Miss` (manifest recorded or repair
//!   failed) or `Cache::Hit` (current) for `Performance::Metrics`; a current
//!   tree emits no duplicate record when called from a render pass.
//!
//! ## Limits
//!
//! - One tree per call; never shares cargo target directories or merges
//!   per-Element trees; the builder owns cleaning and rendering.

/// Result of one publish repair pass.
#[derive(Clone, Debug)]
pub struct Outcome {
	/// Whether files were removed or the tree was re-rendered.
	pub Repaired:bool,

	/// Whether the publish manifest was (re)recorded.
	pub Recorded:bool,

	/// Whether the tree is publishable after the pass.
	pub Success:bool,

	/// Human-readable repair reason.
	pub Reason:String,

	/// The verified manifest after the pass, when publishable.
	pub Manifest:Option<super::Manifest::Struct>,
}

/// Repair one tree's publish tamper or refresh its recorded manifest.
pub fn Fn<F>(
	LandRoot:&Path,
	Target:&DocumentationScope,
	Build_Tree:F,
) -> ErrorResultType<Outcome>
where
	F: Fn(
		&Path,
		&DocumentationScope,
	) -> ErrorResultType<crate::Documentation::Render::Outcome::Struct>, {
	let Stage = format!("Maintain.Documentation.Publish.{}", Target.Name);

	let Owner =
		"Element/Maintain/Configuration/Source/Documentation/Publish/Repair.rs";

	let ((Result, Cache, Why, Changed), Measured) = Hosted::Stage::Measure(
		|| -> (ErrorResultType<Outcome>, Hosted::Stage::Cache_Status, Hosted::Stage::Why_Rebuilt, bool) {
			let Expected = super::Cache::Expected(LandRoot, &Target.Name);

			let Shared_Incomplete = Target.Name != crate::Documentation::Render::Aggregate::Const
				&& Target
					.Directory
					.strip_prefix(LandRoot)
					.ok()
					.and_then(|Relative| Relative.components().next())
					.is_some_and(|First| {
						First.as_os_str() == std::ffi::OsStr::new("Element")
					})
				&& crate::Documentation::Render::Crate::Targets(&Target.Directory)
					.map(|Each| !Each.is_empty())
					.unwrap_or(false)
				&& !crate::Documentation::Render::Crate::Shared_Complete(Target);

			if Shared_Incomplete {
				match Build_Tree(LandRoot, Target) {
					Ok(Built) if Built.Code == 0 => {
						match super::Verify::Fn(LandRoot, Target, None) {
							Ok(Manifest) => {
								let _ = super::Cache::Record(LandRoot, &Manifest);

								return (
									Ok(Outcome {
										Repaired:true,

										Recorded:true,

										Success:true,

										Reason:String::from("rebuilt incomplete shared metadata"),

										Manifest:Some(Manifest),
									}),
									Hosted::Stage::Cache_Status::Repair,
									Hosted::Stage::Why_Rebuilt::Output_Changed,
									true,
								);
							},

							Err(Why) => {
								return (
									Err(RuntimeErrorEnum::Refused(Why)),
									Hosted::Stage::Cache_Status::Miss,
									Hosted::Stage::Why_Rebuilt::Output_Changed,
									false,
								);
							},
						}
					},

					Ok(Built) => {
						return (
							Ok(Outcome {
								Repaired:false,

								Recorded:false,

								Success:false,

								Reason:format!("shared metadata rebuild exited {}", Built.Code),

								Manifest:None,
							}),
							Hosted::Stage::Cache_Status::Miss,
							Hosted::Stage::Why_Rebuilt::Output_Changed,
							false,
						);
					},

					Err(Cause) => {
						return (
							Err(Cause),
							Hosted::Stage::Cache_Status::Miss,
							Hosted::Stage::Why_Rebuilt::Output_Changed,
							false,
						);
					},
				}
			}

			match super::Verify::Fn(LandRoot, Target, Expected.as_ref()) {
				Ok(Manifest) => {
					let Recorded = match Expected.is_none() {
						true => {
							let _ = super::Cache::Record(LandRoot, &Manifest);

							true
						},

						false => false,
					};

					let (Cache, Why, Changed) = match Recorded {
						true => (
							Hosted::Stage::Cache_Status::Miss,
							Hosted::Stage::Why_Rebuilt::Cold,
							true,
						),

						false => (
							Hosted::Stage::Cache_Status::Hit,
							Hosted::Stage::Why_Rebuilt::Current,
							false,
						),
					};

					(
						Ok(Outcome {
							Repaired:false,

							Recorded,

							Success:true,

							Reason:String::from("current"),

							Manifest:Some(Manifest),
						}),
						Cache,
						Why,
						Changed,
					)
				},

				Err(Cause) => {
					let Doc = Target
						.Directory
						.join(::DocumentationCore::Tree::Path)
						.join("doc");

					if let Some(Expected) = &Expected {
						if let Ok(Actual) = super::Manifest::Fn(LandRoot, Target) {
							let Extra:Vec<&super::Manifest::File_Row> = Actual
								.Files
								.iter()
								.filter(|Row| {
									!Expected
										.Files
										.iter()
										.any(|Known| Known.Path == Row.Path)
								})
								.collect();

							let Changed_Or_Missing = Actual.Files.iter().any(|Row| {
								Expected.Files.iter().any(|Known| {
									Known.Path == Row.Path
										&& (Known.SHA256 != Row.SHA256
											|| Known.Bytes != Row.Bytes)
								})
							}) || Expected.Files.iter().any(|Known| {
								!Actual.Files.iter().any(|Row| Row.Path == Known.Path)
							});

							if !Changed_Or_Missing && !Extra.is_empty() {
								let mut Removed = 0usize;

								for Row in &Extra {
									let At = Doc.join(&Row.Path);

									if At.is_file() && std::fs::remove_file(&At).is_ok() {
										Removed += 1;
									}
								}

								if Removed > 0 {
									if let Ok(Manifest) = super::Verify::Fn(
										LandRoot,
										Target,
										Some(Expected),
									) {
										return (
											Ok(Outcome {
												Repaired:true,

												Recorded:false,

												Success:true,

												Reason:format!(
													"removed {Removed} extra file(s)"
												),

												Manifest:Some(Manifest),
											}),
											Hosted::Stage::Cache_Status::Repair,
											Hosted::Stage::Why_Rebuilt::Output_Changed,
											true,
										);
									}
								}
							}
						}
					}

					match Build_Tree(LandRoot, Target) {
						Ok(Built) if Built.Code == 0 => {
							match super::Verify::Fn(LandRoot, Target, None) {
								Ok(Manifest) => {
									let _ = super::Cache::Record(LandRoot, &Manifest);

									(
										Ok(Outcome {
											Repaired:true,

											Recorded:true,

											Success:true,

											Reason:format!("re-rendered: {Cause}"),

											Manifest:Some(Manifest),
										}),
										Hosted::Stage::Cache_Status::Repair,
										Hosted::Stage::Why_Rebuilt::Output_Changed,
										true,
									)
								},

								Err(Why) => (
									Err(RuntimeErrorEnum::Refused(Why)),
									Hosted::Stage::Cache_Status::Miss,
									Hosted::Stage::Why_Rebuilt::Output_Changed,
									false,
								),
							}
						},

						Ok(Built) => (
							Ok(Outcome {
								Repaired:false,

								Recorded:false,

								Success:false,

								Reason:format!("build exited {}", Built.Code),

								Manifest:None,
							}),
							Hosted::Stage::Cache_Status::Miss,
							Hosted::Stage::Why_Rebuilt::Output_Changed,
							false,
						),

						Err(Cause) => (
							Err(Cause),
							Hosted::Stage::Cache_Status::Miss,
							Hosted::Stage::Why_Rebuilt::Output_Changed,
							false,
						),
					}
				},
			}
		},
	);

	if Cache != Hosted::Stage::Cache_Status::Hit {
		let Success = Result
			.as_ref()
			.map(|Each| Each.Success)
			.unwrap_or(false);

		let mut Detail = Hosted::Stage::Detail::New(Cache, Why)
			.With_Changed(Changed)
			.With_Success(Success);

		if let Ok(Each) = &Result {
			if let Some(Manifest) = &Each.Manifest {
				Detail = Detail.With_Output(Manifest.Cache_Key.as_str());
			}
		}

		let _ = ::Generator::Stage::Record(&Stage, Owner, Measured, Detail);
	}

	Result
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use ::DocumentationCore::Scope::DocumentationScope;
