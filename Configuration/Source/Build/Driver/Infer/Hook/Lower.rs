//! # Build::Driver::Infer::Hook::Lower: The `lower` hook: derive the `Editor` plan from the pinned source

use std::path::PathBuf;
use crate::Build::Driver::Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome};

use self::Fn as Lower;
use crate::Build::Driver::Infer::Contract::Context::Struct as Context;
use crate::Build::Driver::Infer::Hook::Scan::Fn as Scan;
use crate::Build::Driver::Infer::Support::Run_Rest::Fn as Run_Rest;
use crate::Build::Driver::Infer::Hook::Parse::Fn as Parse;
use crate::Build::Driver::Infer::Hook::Extract::Fn as Extract;
use crate::Build::Driver::Infer::Support::Upstream_Revision::Fn as Upstream_Revision;
use crate::Build::Driver::Infer::Hook::Project::Fn as Project;
use crate::Build::Driver::Infer::Hook::Verify::Fn as Verify;
use crate::Build::Driver::Infer::Hook::Settle::Fn as Settle;
use crate::Build::Driver::Infer::Pipeline::Handler_For::Fn as Handler_For;
use crate::Build::Driver::Infer::Pipeline::Run::Fn as Run;
use crate::Build::Driver::Infer::Fn as CLI;

/// The `lower` hook: derive the `Editor` plan from the pinned source
/// (`vs/editor/common/core/position.ts` -> `Position`) with `Derive::Run::Entry::Fn::Fn`
/// into a plan file, ingest it as the `Editor` row (`Store::Build::Plan::Ingest`)
/// and digest it.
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
