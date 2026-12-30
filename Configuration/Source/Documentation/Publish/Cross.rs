//! # Documentation::Publish::Cross: cross-tree publish manifest and aggregate link verification
//!
//! ## Contract
//!
//! - `Outcome`: `Verified` tree count and `Failures` (`Tree`, `Cause`).
//! - `Fn(LandRoot) -> Type<Outcome>`: resolves every covered tree, requires a
//!   recorded publish manifest for each, verifies every manifest against the
//!   current tree (`Publish::Verify::Fn` with the recorded `Expected`), requires
//!   the aggregate tree and proves its recorded manifest links every covered
//!   Element host (`Publish::Host::Fn`) and that each Element manifest's host
//!   mapping is current; reports every failing tree instead of stopping at the
//!   first. When the root carries authored Element and GitHub documentation,
//!   also runs `Template::Docs::Verify::Fn` and records its failure as `docs`.
//! - Emits `Maintain.Documentation.Publish.Cross` stage records for
//!   `Performance::Metrics`: one successful record when every tree verified
//!   (`Publish_Verified`), or one failed record per failure row
//!   (`Publish_Failures`), with the verified/failure digest as output.
//!
//! ## Limits
//!
//! - Never writes a documentation tree and handles one Land root at a time;
//!   never merges per-Element trees or shares cargo target directories.

/// Source owner path recorded on each cross verification stage record.
pub const Owner:&str =
	"Element/Maintain/Configuration/Source/Documentation/Publish/Cross.rs";

/// One cross-tree publish verification failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
	/// Tree name (`aggregate`, the Element name, or `docs`).
	pub Tree:String,

	/// Verification cause.
	pub Cause:String,
}

/// Result of one cross-tree publish verification.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
	/// Trees whose recorded publish manifest verified.
	pub Verified:usize,

	/// Trees that failed publish verification.
	pub Failures:Vec<Failure>,
}

impl Outcome {
	/// Whether every covered tree verified.
	pub fn Passed(&self) -> bool { self.Failures.is_empty() }
}

/// Verify all trees' publish manifests and aggregate links.
pub fn Fn(LandRoot:&Path) -> Type<Outcome> {
	let (Result, Measured) = Hosted::Stage::Measure(|| -> Type<Outcome> {
		let All = crate::Documentation::Scope::Resolve::Fn(LandRoot, &[])?;

		let mut Out = Outcome::default();

		let mut Aggregate_Seen = false;

		let mut Elements:Vec<&crate::Documentation::Scope::Struct> = Vec::new();

		for Target in &All {
			if Target.Name == crate::Documentation::Render::Aggregate::Const {
				Aggregate_Seen = true;
			} else {
				Elements.push(Target);
			}

			let Expected = super::Cache::Expected(LandRoot, &Target.Name);

			let Some(Expected) = Expected else {
				Out.Failures.push(Failure {
					Tree:Target.Name.clone(),

					Cause:String::from("publish manifest not recorded"),
				});

				continue;
			};

			match super::Verify::Fn(LandRoot, Target, Some(&Expected)) {
				Ok(_) => Out.Verified += 1,

				Err(Cause) => Out
					.Failures
					.push(Failure { Tree:Target.Name.clone(), Cause }),
			}
		}

		if !Aggregate_Seen {
			Out.Failures.push(Failure {
				Tree:String::from(crate::Documentation::Render::Aggregate::Const),

				Cause:String::from("aggregate tree missing"),
			});
		} else if let Some(Aggregate) = All
			.iter()
			.find(|Each| Each.Name == crate::Documentation::Render::Aggregate::Const)
		{
			if let Some(Expected) = super::Cache::Expected(LandRoot, &Aggregate.Name) {
				for Element in &Elements {
					let URL = super::Host::Fn(&Element.Name);

					if !Expected
						.Links
						.iter()
						.any(|Link| Link.Name == Element.Name && Link.URL == URL)
					{
						Out.Failures.push(Failure {
							Tree:Aggregate.Name.clone(),

							Cause:format!("aggregate manifest missing link: {}", Element.Name),
						});
					}
				}
			}
		}

		if LandRoot.join("Element").is_dir()
			&& LandRoot.join("Documentation/GitHub").is_dir()
		{
			if let Err(Cause) = crate::Template::Docs::Verify::Fn(LandRoot) {
				Out.Failures.push(Failure {
					Tree:String::from("docs"),

					Cause,
				});
			}
		}

		Ok(Out)
	});

	if let Ok(Out) = &Result {
		if Out.Passed() {
			let Material = format!("verified={};failures=0", Out.Verified);

			let Digest = Hosted::Digest::Bytes::Fn(Material.as_bytes());

			let mut Detail = Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
			.With_Changed(false)
			.With_Success(true)
			.With_Output(Digest.as_str());

			let _ = ::Generator::Stage::Record(
				"Maintain.Documentation.Publish.Cross",
				Owner,
				Measured,
				Detail,
			);
		} else {
			for Each in &Out.Failures {
				let Material = format!("{}: {}", Each.Tree, Each.Cause);

				let Digest = Hosted::Digest::Bytes::Fn(Material.as_bytes());

				let Detail = Hosted::Stage::Detail::New(
					Hosted::Stage::Cache_Status::Uncached,
					Hosted::Stage::Why_Rebuilt::Always_Run,
				)
				.With_Changed(false)
				.With_Success(false)
				.With_Output(Digest.as_str());

				let _ = ::Generator::Stage::Record(
					"Maintain.Documentation.Publish.Cross",
					Owner,
					Measured,
					Detail,
				);
			}
		}
	}

	Result
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::Type;
