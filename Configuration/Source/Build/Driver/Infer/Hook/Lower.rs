//! # Build::Driver::Infer::Hook::Lower: The `lower` hook: derive the `Editor` plan from the pinned source

/// The `lower` hook: derive the `Editor` plan from the pinned source
/// (`vs/editor/common/core/position.ts` -> `Position`) with
/// `Derive::Run::Entry::Fn::Fn` into a plan file, ingest it as the `Editor` row
/// (`Store::Build::Plan::Ingest`) and digest it.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {

	M!(Guard(
		Context.Knowledge.is_file(),

		format!("store absent: {}", Context.Knowledge.display())
	));

	let Out = "Target/Infer/Editor.json";

	let Revision = Upstream_Revision(&Context.Root);

	crate::Derive::Run::Entry::Fn::Fn(
		&Context.Root,

		"Dependency/Microsoft/Dependency/Editor/src/vs/editor/common/\
	              core/position.ts",
		Out,

		Some(&Revision),

		"Position",

		&[],

		false,
	)
	.map_err(|Cause| format!("derive Editor plan: {Cause}"))?;

	let File = Context.Root.join(Out);

	Store::Build::Plan::Ingest(
		&Context.Knowledge,

		"Editor",

		&File,

		"working-tree",

		"maintain:derive",
	)
	.map_err(|Cause| format!("ingest Editor plan: {Cause}"))?;

	let Plans = Store::Build::Plan::Read(&Context.Knowledge)?;

	let Plan =
		M!(Let_Some(Plans.iter().find(|Each| Each.ID == "Editor"), Plan, {
			return Err(String::from("plan `Editor` is absent after ingest"));
		}));

	Ok(Outcome {
		Command:String::from("Derive::Run + Store::Build::Plan::Ingest"),

		Digest:Plan.Digest.clone(),

		Gate:String::from("plan Editor ingested"),

		Receipt:String::new(),
	})
}

use std::path::PathBuf;

use crate::Build::Driver::{
	Infer::{
		Contract::Context::Struct as Context,
		Fn as CLI,
		Hook::{
			Extract::Fn as Extract,
			Parse::Fn as Parse,
			Project::Fn as Project,
			Scan::Fn as Scan,
			Settle::Fn as Settle,
			Verify::Fn as Verify,
		},
		Pipeline::{Handler_For::Fn as Handler_For, Run::Fn as Run},
		Support::{
			Run_Rest::Fn as Run_Rest,
			Upstream_Revision::Fn as Upstream_Revision,
		},
	},
	Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome},
};

use self::Fn as Lower;
