//! # Build::Driver::Infer::Hook::Lower: The `lower` hook: derive the `Editor` plan from the pinned source

/// The `lower` hook: derive the `Editor` plan from the pinned source
/// (`vs/editor/common/core/position.ts` -> `Position`) with
/// `DeriveRun::Run::Entry::Fn::Fn` into a plan file, ingest it as the `Editor` row
/// (`Store::Build::Plan::Ingest`) and digest it.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {

	M!(Guard(
		Context.Knowledge.is_file(),

		format!("store absent: {}", Context.Knowledge.display())
	));

	let Out = "Target/Infer/Editor.json";

	let Revision = Upstream_Revision(&Context.Root);

	M!((::DeriveRun::Run::Entry::Fn::Fn(
		&Context.Root,

		"Dependency/Microsoft/Dependency/Editor/src/vs/editor/common/\
	              core/position.ts",
		Out,

		Some(&Revision),

		"Position",

		&[],

		false,
	)) |> Context("derive Editor plan"))?;

	let File = Context.Root.join(Out);

	M!((Store::Build::Plan::Ingest(
		&Context.Knowledge,

		"Editor",

		&File,

		"working-tree",

		"maintain:derive",
	)) |> Context("ingest Editor plan"))?;

	let Plans = Store::Build::Plan::Read(&Context.Knowledge)?;

	let Plan =
		M!(Let_Some(Plans.iter().find(|Each| Each.ID == "Editor"), Plan, {
			return Err(String::from("plan `Editor` is absent after ingest"));
		}));

	Ok(Outcome {
		Command:String::from("DeriveRun::Run + Store::Build::Plan::Ingest"),

		Digest:Plan.Digest.clone(),

		Gate:String::from("plan Editor ingested"),

		Receipt:String::new(),
	})
}

use crate::Build::Driver::{
	Infer::{
		Contract::Context::ContractContextRowType as Context,
		Pipeline::{
			Run::Fn as Run,
		},
		Support::{
			Upstream_Revision::Fn as Upstream_Revision,
		},
	},
	Procedure::{
		Outcome::ProcedureOutcomeRow as Outcome,
	},
};

use self::Fn as Lower;
