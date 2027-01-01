//! # Ownership::Size::Check: relative size budget evaluation and gate adapter
//!
//! ## Contract
//!
//! - `Evaluate(Baseline, Seeds, Allowances, Today) -> (Entries, Findings)`:
//!   pure comparison of measured entries against baseline rows through
//!   `Hosted::Stage::Budget::Evaluate` with each category's relative tolerance;
//!   regressions above tolerance need a matching usable `Allowance` row whose
//!   relative maximum covers the measured growth. Missing rows are additive;
//!   shrinkage below tolerance is an improvement hint; allowance rows are
//!   validated even when unused.
//! - `Failures(&Report) -> Result<(), String>`: fails on a missing baseline or
//!   every finding, naming the explicit accept command and the remediation.
//! - `Fn(Root) -> Result<(), String>` and `Fn_From_Map(Root, &Map)`: gate entry
//!   points; the ownership gate calls the map-reusing form.
//! - `Append_Validation(&mut ValidateModel::Report, &SizeReport)`: adapter for the
//!   `ownership` validator: errors for missing baseline/findings, info for
//!   shrunk entries, a pass summary when within ratchets.
//! - `MUST` fail on unexplained regressions; never write (mechanism: pure
//!   evaluation plus read-only `Collect`).
//!
//! ## Limits
//!
//! - Only rows present in the baseline are compared; new build outputs are
//!   additive until the explicit baseline accept records them.
//! - Evaluations use single-value relative ratios; no absolute byte ceiling or
//!   host-specific threshold exists.

/// Compare measured entries against the baseline and authored allowances.
pub fn Evaluate(
	Baseline:&super::Model::Baseline,

	Seeds:&[super::Model::Entry],

	Allowances:&[super::Allowance::Allowance],

	Today:&str,
) -> (Vec<super::Model::Entry>, Vec<super::Model::Finding>) {

	let mut Findings:Vec<super::Model::Finding> =
		super::Allowance::Validate(Allowances, Today);

	let mut Out:Vec<super::Model::Entry> = Vec::new();

	for Seed in Seeds {
		let mut Entry = Seed.clone();

		Entry.Evaluation = None;

		Entry.Explained = false;

		Entry.Detail.clear();

		let Some(Row) = Baseline.Entries.iter().find(|Each| {
			Each.Category == Entry.Category && Each.ID == Entry.ID
		}) else {
			Entry.Detail = String::from(
				"new entry (additive; accept the baseline to ratchet it)",
			);

			Out.push(Entry);

			continue;
		};

		let Evaluation = Hosted::Stage::Budget::Evaluate(
			Row.Bytes,

			Entry.Bytes,

			Entry.Category.Tolerance_Basis_Points(),
		);

		Entry.Evaluation = Some(Evaluation.clone());

		if Evaluation.Verdict == Hosted::Stage::Budget::Verdict::Regressed {
			let mut Handled = false;

			if let Some(Allowance) =
				super::Allowance::Find(Allowances, Entry.Category, &Entry.ID)

			{
				if super::Allowance::Is_Usable(Allowance, Today) {
					let Within = Hosted::Stage::Budget::Evaluate(
						Row.Bytes,

						Entry.Bytes,

						Allowance.Maximum_Basis_Points,
					);

					if Within.Verdict
						!= Hosted::Stage::Budget::Verdict::Regressed
					{
						Entry.Explained = true;

						Entry.Detail = format!(
							"explained by allowance (expires {}): {}",

							Allowance.Expires, Allowance.Reason
						);

						Handled = true;
					} else {
						Findings.push(super::Model::Finding::New(
							"SizeRegressionExceedsAllowance",

							Entry.Category,

							&Entry.ID,

							format!(
								"{} `{}` grew from {} to {} bytes (delta {} bp) beyond the explained allowance maximum {} bp; update the allowance reason/ceiling or reduce the artifact",

								Entry.Category.Label(),

								Entry.ID,

								Row.Bytes,

								Entry.Bytes,

								Evaluation.Delta_Basis_Points.unwrap_or(0),

								Allowance.Maximum_Basis_Points
							),
						));

						Handled = true;
					}
				} else {
					Findings.push(super::Model::Finding::New(
						"SizeRegressionUnexplained",

						Entry.Category,

						&Entry.ID,

						format!(
							"{} `{}` grew from {} to {} bytes (delta {} bp, tolerance {} bp) and its matching allowance row is invalid or expired; renew with an explicit Reason and future Expires or reduce the artifact",

							Entry.Category.Label(),

							Entry.ID,

							Row.Bytes,

							Entry.Bytes,

							Evaluation.Delta_Basis_Points.unwrap_or(0),

							Evaluation.Tolerance_Basis_Points
						),
					));

					Handled = true;
				}
			}

			if !Handled {
				Findings.push(super::Model::Finding::New(
					"SizeRegressionUnexplained",

					Entry.Category,

					&Entry.ID,

					format!(
						"{} `{}` grew from {} to {} bytes (delta {} bp, tolerance {} bp); explain with an `Ownership::Size::Allowance::Allowances` row (Reason, future Expires, Maximum_Basis_Points), reduce/compact the artifact, or explicitly accept the baseline with `{}`",

						Entry.Category.Label(),

						Entry.ID,

						Row.Bytes,

						Entry.Bytes,

						Evaluation.Delta_Basis_Points.unwrap_or(0),

						Evaluation.Tolerance_Basis_Points,

						super::Contract::Accept_Command
					),
				));
			}
		} else if Evaluation.Verdict == Hosted::Stage::Budget::Verdict::Improved
		{
			Entry.Detail = format!(
				"shrank below the accepted baseline ({} -> {} bytes); lower the baseline with `{}`",

				Row.Bytes,

				Entry.Bytes,

				super::Contract::Accept_Command
			);
		} else if Evaluation.Verdict
			== Hosted::Stage::Budget::Verdict::Incomparable
		{
			Entry.Detail = format!(
				"incomparable relative evaluation (baseline {} bytes, measured {} bytes)",

				Row.Bytes, Entry.Bytes
			);
		}

		Out.push(Entry);
	}

	(Out, Findings)
}

/// Fail with every missing-baseline or regression finding.
pub fn Failures(Report:&super::Model::Report) -> Result<(), String> {

	let mut Lines:Vec<String> = Vec::new();

	if !Report.Baseline_Present {
		Lines.push(format!(
			"size budget baseline is missing at {}; accept it explicitly with `{}`",

			super::Contract::Baseline_Relative,

			super::Contract::Accept_Command
		));
	}

	for Finding in &Report.Findings {
		Lines.push(format!(
			"[{}] {} `{}`: {}",

			Finding.Kind,

			Finding.Category.Label(),

			Finding.ID,

			Finding.Detail
		));
	}

	if Lines.is_empty() { Ok(()) } else { Err(Lines.join("\n")) }
}

/// Gate entry point measuring the root through the ownership map.
pub fn Fn(Root:&Path) -> Result<(), String> {

	let Report = super::Collect::Report(Root)?;

	Failures(&Report)
}

/// Gate entry point reusing an already derived ownership map.
pub fn Fn_From_Map(
	Root:&Path,

	Map:&super::super::Model::Map,
) -> Result<(), String> {

	let Report = super::Collect::Report_From_Map(Root, Map)?;

	Failures(&Report)
}

/// Append size budget rows to the `ownership` validator report.
pub fn Append_Validation(
	Report:&mut ::ValidateModel::Report::Report,

	Size:&super::Model::Report,
) {

	let Total:u64 = Size.Entries.iter().map(|Each| Each.Bytes).sum();

	if !Size.Baseline_Present {
		Report.Error(
			"size budget baseline",

			&format!(
				"size budget baseline is missing at {}; accept it explicitly with `{}`",

				super::Contract::Baseline_Relative,

				super::Contract::Accept_Command
			),
		);

		Report.Info(
			"size budget inventory",

			&format!(
				"{} entries ({} bytes) across {} categories measured; run `{}` to accept the ratchet baseline",

				Size.Entries.len(),

				Total,

				Size.Totals().len(),

				super::Contract::Accept_Command
			),
		);
	}

	for Finding in &Size.Findings {
		Report.Error(
			"size budget",

			&format!(
				"[{}] {} `{}`: {}",

				Finding.Kind,

				Finding.Category.Label(),

				Finding.ID,

				Finding.Detail
			),
		);
	}

	let mut Improved:usize = 0;

	let mut Additive:usize = 0;

	for Entry in &Size.Entries {
		match &Entry.Evaluation {
			Some(Evaluation)

				if Evaluation.Verdict
					== Hosted::Stage::Budget::Verdict::Improved =>
			{
				Improved += 1;

				Report.Info(
					"size budget shrink",

					&format!(
						"{} `{}` is below its accepted baseline; lower the baseline with `{}`",

						Entry.Category.Label(),

						Entry.ID,

						super::Contract::Accept_Command
					),
				);
			},

			None => {
				if Entry.Bytes > 0 {
					Additive += 1;
				}
			},

			_ => {},
		}
	}

	if Size.Baseline_Present && Size.Findings.is_empty() {
		Report.Pass(
			"size budget",

			&format!(
				"{} entries ({} bytes) across {} categories within relative ratchets; shrunk={} additive-not-yet-baselined={}",

				Size.Entries.len(),

				Total,

				Size.Totals().len(),

				Improved,

				Additive
			),
		);
	}
}

use std::path::Path;
