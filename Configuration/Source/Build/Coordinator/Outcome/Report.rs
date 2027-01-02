//! # Build::Coordinator::Outcome::Report: typed result of one completed run

/// The typed result of one completed run: the coordinator lifecycle reporting
/// contract (`Plan_Key`, `Outcome`, per-stage `Stage_View`s, `Duration_Ms`).
/// `Build::Order::Graph` and `Build::Pipeline::Report::Struct` remain the reporting
/// owners for the build-order and semantic stage DAGs; this report adds no
/// second JSON/wire format.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	pub Run: u64,

	pub Generation: u64,

	pub Plan_Key: String,

	pub Outcome: Run_Outcome,

	pub Stages: Vec<Stage_View>,

	pub Duration_Ms: u64,
}

use crate::Build::Coordinator::{
	View::Stage_View::Struct as Stage_View,
	Vocabulary::Run_Outcome::Enum as Run_Outcome,
};
