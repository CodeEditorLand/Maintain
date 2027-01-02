//! # Mine::Split: deterministic held-out split by digest
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Units>, <Dir>) -> Result<String, String>`: split sessions
//!   deterministically into `Train.jsonl` and `Eval.jsonl` by the first digest
//!   byte modulo `Units`.
//! - `MUST` split by digest, never by hand (mechanism: the `Digest_Of(&ID)[..2]
//!   % Units` check).
//! - Refuses `Units == 0` and a session export or write failure as `Err`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Ignores a failure to create `Dir`; refuses only `Units == 0`.
//! - An empty exported session is skipped.

/// Deterministic held-out split: a session whose digest's first byte modulo
/// `Units` is zero goes to `Eval.jsonl`, the rest to `Train.jsonl` under
/// `Dir`. The split is by digest, never by hand; the summary carries the
/// split digest.
///
/// # Errors
///
/// Returns an error string when `Units` is zero, when reading sessions fails,
/// or when writing either output file fails.
pub fn Fn(Store: &Path, Units: u32, Dir: &Path) -> Result<String, String> {
	if Units == 0 {
		return Err(String::from("split needs a positive unit count"));
	}

	let Sessions: Vec<String> =
		M!(Store::Knowledge::Session::Read(Store) |> Default)
			.into_iter()
			.map(|Each| Each.ID)
			.collect();

	let _ = Hosted::File::Writes::Ensure::Fn(Dir);

	let mut Train = Hosted::Text::Builder::TextBuilderRow::New();

	let mut Eval = Hosted::Text::Builder::TextBuilderRow::New();

	let mut Train_Count = 0usize;

	let mut Eval_Count = 0usize;

	for ID in Sessions {
		let Text =
			M!(Store::Knowledge::Turn::Export::Fn(Store, &ID) |> Default);

		if Text.is_empty() {
			continue;
		}

		if u32::from_str_radix(&Projective::File::Digest_Of::Fn(&ID)[..2], 16)
			.unwrap_or(0)
			% Units
			== 0
		{
			match Text.ends_with('\n') {
				true => Eval.Text(&Text),

				false => Eval.Line(&Text),
			};

			Eval_Count += 1;
		} else {
			match Text.ends_with('\n') {
				true => Train.Text(&Text),

				false => Train.Line(&Text),
			};

			Train_Count += 1;
		}
	}

	let Train = Train.Finish();

	let Eval = Eval.Finish();

	Hosted::File::Writes::Write::Fn(&Dir.join("Train.jsonl"), &Train)?;

	Hosted::File::Writes::Write::Fn(&Dir.join("Eval.jsonl"), &Eval)?;

	let Split_Digest = Projective::File::Digest_Of::Fn(&format!(
		"{Train_Count}:{Eval_Count}:{}:{}",
		Train.len(),
		Eval.len()
	));

	Ok(format!(
		"split\ttrain={Train_Count} eval={Eval_Count} digest={Split_Digest} \
		 out={}",
		Dir.display()
	))
}

use std::path::Path;
