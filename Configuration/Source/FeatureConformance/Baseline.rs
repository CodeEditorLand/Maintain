//! # FeatureConformance::Baseline: the behavior-loss ratchet
//!
//! ## Contract
//!
//! - `Build(&Matrix) -> Baseline`: projects one row per feature/capability x
//!   plan x flavor with the baseline availability, strategy and selection,
//!   sorted by (Kind, ID, Plan, Flavor).
//! - `Digest_Of(&Baseline)` / `JSON(&Baseline)`: deterministic digest (compact
//!   JSON with `Digest` cleared) and pretty newline-terminated JSON.
//! - `Read(Root) -> Result<Option<Baseline>, String>`: reads the committed
//!   baseline at `Contract::BaselinePath`; `None` when absent, an error when
//!   malformed, wrong-schema or digest-drifted.
//! - `Write(Root, &Matrix) -> Result<Baseline, String>`: the explicit
//!   `--AcceptBaseline` writer: derives the baseline from the fresh matrix and
//!   writes it atomically through `Hosted::File::WriteAtomic`. `Machine::Emit`
//!   never calls this, so a regression cannot be accepted silently by emitting
//!   artifacts.
//! - `Diff(&Baseline, &Matrix) -> Vec<RegressionRow>`: reports dropped
//!   features/capabilities/cells, lost availability, lost default selection,
//!   degraded availability and strategy changes against the baseline.
//!
//! ## Limits
//!
//! - Reads and writes only the one baseline file; no other path is touched.
//! - New features/capabilities absent from the baseline are additive and are
//!   not regressions.

use std::path::{Path, PathBuf};

use super::{
	Contract,
	Model::{
		Baseline,
		Baseline_Schema,
		BaselineCell,
		CellRow,
		Find_Cell,
		Matrix,
		RegressionRow,
	},
};

/// SHA-256 of the compact baseline JSON with `Digest` cleared.
///
/// # Errors
///
/// Returns a message when the baseline cannot be serialised.
pub fn Digest_Of(Baseline:&Baseline) -> Result<String, String> {

	let mut Copy = Baseline.clone();

	Copy.Digest.clear();

	let Text = serde_json::to_string(&Copy).map_err(|Cause| {
		format!("feature conformance baseline digest: {Cause}")
	})?;

	Ok(Hosted::Digest::Bytes::Fn(Text.as_bytes()))
}

/// Pretty JSON of the baseline, newline-terminated.
///
/// # Errors
///
/// Returns a message when the baseline cannot be serialised.
pub fn JSON(Baseline:&Baseline) -> Result<String, String> {

	let Text = serde_json::to_string_pretty(Baseline).map_err(|Cause| {
		format!("feature conformance baseline json: {Cause}")
	})?;

	Ok(format!("{Text}\n"))
}

/// Project the behavior-loss baseline from one derived matrix.
///
/// # Errors
///
/// Returns a message when the baseline digest cannot be computed.
pub fn Build(Matrix:&Matrix) -> Result<Baseline, String> {

	let mut Cells:Vec<BaselineCell> = Vec::new();

	for Row in &Matrix.Features {
		for Cell in &Row.Cells {
			Cells.push(Cell_Of("Feature", &Row.Key, Cell));
		}
	}

	for Row in &Matrix.Capabilities {
		for Cell in &Row.Cells {
			Cells.push(Cell_Of("Capability", &Row.Key, Cell));
		}
	}

	Cells.sort();

	let mut Baseline = Baseline {
		Schema:Baseline_Schema.to_string(),

		Domain:Contract::DomainID.to_string(),

		Version:Contract::Version.to_string(),

		Cells,

		Digest:String::new(),
	};

	Baseline.Digest = Digest_Of(&Baseline)?;

	Ok(Baseline)
}

fn Cell_Of(Kind:&str, Key:&str, Cell:&CellRow) -> BaselineCell {

	BaselineCell {
		Kind:Kind.to_string(),

		ID:Key.to_string(),

		Plan:Cell.Plan,

		Flavor:Cell.Flavor,

		Availability:Cell.Availability.clone(),

		Strategy:Cell.Strategy.clone(),

		Selection:Cell.Selection.clone(),
	}
}

/// Read and validate the committed baseline at `Contract::BaselinePath`.
///
/// # Errors
///
/// Returns a message naming the baseline path when it cannot be read, parsed,
/// has the wrong schema or its digest does not match its cells.
pub fn Read(Root:&Path) -> Result<Option<Baseline>, String> {

	let At = Contract::Join(Root, Contract::BaselinePath);

	let Text = match std::fs::read_to_string(&At) {
		Ok(Text) => Text,

		Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => {
			return Ok(None);
		},

		Err(Why) => return Err(format!("{}: {Why}", At.display())),
	};

	let Baseline:Baseline = serde_json::from_str(&Text)
		.map_err(|Why| format!("{}: {Why}", At.display()))?;

	if Baseline.Schema != Baseline_Schema {
		return Err(format!(
			"{}: schema `{}` is not `{Baseline_Schema}`; regenerate with `{}`",

			At.display(),

			Baseline.Schema,

			Contract::Accept_Baseline_Regen
		));
	}

	if Baseline.Domain != Contract::DomainID {
		return Err(format!(
			"{}: domain `{}` is not `{}`; regenerate with `{}`",

			At.display(),

			Baseline.Domain,

			Contract::DomainID,

			Contract::Accept_Baseline_Regen
		));
	}

	let Expected = Digest_Of(&Baseline)?;

	if Baseline.Digest != Expected {
		return Err(format!(
			"{}: baseline digest `{}` does not match its cells (`{Expected}`); regenerate with `{}`",

			At.display(),

			Baseline.Digest,

			Contract::Accept_Baseline_Regen
		));
	}

	Ok(Some(Baseline))
}

/// Explicitly accept the fresh matrix as the new behavior-loss baseline.
///
/// # Errors
///
/// Returns a message when the baseline cannot be built or written.
pub fn Write(Root:&Path, Matrix:&Matrix) -> Result<Baseline, String> {

	let Baseline = Build(Matrix)?;

	let Text = JSON(&Baseline)?;

	let At = Contract::Join(Root, Contract::BaselinePath);

	if let Some(Parent) = At.parent() {
		std::fs::create_dir_all(Parent)
			.map_err(|Why| format!("{}: {Why}", Parent.display()))?;
	}

	Hosted::File::WriteAtomic::Fn(&At, &Text)?;

	Ok(Baseline)
}

/// The baseline path under `Root`.
pub fn Path_Of(Root:&Path) -> PathBuf {

	Contract::Join(Root, Contract::BaselinePath)
}

fn Available(Availability:&str) -> bool {

	!matches!(Availability, "Unavailable" | "Unclassified" | "")
}

/// Compare the fresh matrix against the accepted baseline.
pub fn Diff(Baseline:&Baseline, Matrix:&Matrix) -> Vec<RegressionRow> {

	let mut Out:Vec<RegressionRow> = Vec::new();

	for Old in &Baseline.Cells {
		let Current =
			Find_Cell(Matrix, &Old.Kind, &Old.ID, Old.Plan, Old.Flavor);

		let Current = match Current {
			Some(Cell) => Cell,

			None => {
				Out.push(RegressionRow {
					Kind:Old.Kind.clone(),
					ID:Old.ID.clone(),
					Plan:Old.Plan,
					Flavor:Old.Flavor,
					Baseline:Old.Availability.clone(),
					Current:String::from("Missing"),
					Status:String::from(Contract::Regression_Dropped),
					Reason:format!(
						"`{}` {} is absent from the fresh matrix (was {} in {})",

						Old.ID,

						Old.Kind,

						Old.Availability,

						Old.Plan.Label()
					),
				});

				continue;
			},
		};

		let Was_Available = Available(&Old.Availability);

		let Is_Available = Available(&Current.Availability);

		if Was_Available && !Is_Available {
			Out.push(RegressionRow {
				Kind:Old.Kind.clone(),
				ID:Old.ID.clone(),
				Plan:Old.Plan,
				Flavor:Old.Flavor,
				Baseline:Old.Availability.clone(),
				Current:Current.Availability.clone(),
				Status:String::from(Contract::Regression_Lost),
				Reason:format!(
					"`{}` {} was {} in {} / {} and is now {} ({})",

					Old.ID,

					Old.Kind,

					Old.Availability,

					Old.Plan.Label(),

					Old.Flavor.Label(),

					Current.Availability,

					Current.Policy
				),
			});

			continue;
		}

		if Was_Available && Is_Available {
			if Old.Selection == Contract::Selection_Default
				&& Current.Selection != Contract::Selection_Default
			{
				Out.push(RegressionRow {
					Kind:Old.Kind.clone(),
					ID:Old.ID.clone(),
					Plan:Old.Plan,
					Flavor:Old.Flavor,
					Baseline:Old.Availability.clone(),
					Current:Current.Availability.clone(),
					Status:String::from(Contract::Regression_DefaultLost),
					Reason:format!(
						"`{}` {} was on by default in {} / {} and is now {}",

						Old.ID,

						Old.Kind,

						Old.Plan.Label(),

						Old.Flavor.Label(),

						Current.Selection
					),
				});
			}

			if Old.Availability != Contract::Availability_Degraded
				&& Current.Availability == Contract::Availability_Degraded
			{
				Out.push(RegressionRow {
					Kind:Old.Kind.clone(),
					ID:Old.ID.clone(),
					Plan:Old.Plan,
					Flavor:Old.Flavor,
					Baseline:Old.Availability.clone(),
					Current:Current.Availability.clone(),
					Status:String::from(Contract::Regression_Degraded),
					Reason:format!(
						"`{}` {} was {} in {} / {} and is now Degraded",

						Old.ID,

						Old.Kind,

						Old.Availability,

						Old.Plan.Label(),

						Old.Flavor.Label()
					),
				});
			}

			if Old.Strategy != Current.Strategy {
				Out.push(RegressionRow {
					Kind:Old.Kind.clone(),
					ID:Old.ID.clone(),
					Plan:Old.Plan,
					Flavor:Old.Flavor,
					Baseline:Old.Strategy.clone(),
					Current:Current.Strategy.clone(),
					Status:String::from(Contract::Regression_StrategyChanged),
					Reason:format!(
						"`{}` {} strategy in {} / {} changed from {} to {}",

						Old.ID,

						Old.Kind,

						Old.Plan.Label(),

						Old.Flavor.Label(),

						Old.Strategy,

						Current.Strategy
					),
				});
			}
		}
	}

	Out.sort_by(|Left, Right| {
		(
			Left.Kind.as_str(),

			Left.ID.as_str(),

			Left.Plan,

			Left.Flavor,

			Left.Status.as_str(),
		)
			.cmp(&(
				Right.Kind.as_str(),

				Right.ID.as_str(),

				Right.Plan,

				Right.Flavor,

				Right.Status.as_str(),
			))
	});

	Out
}
