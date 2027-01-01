//! # Knowledge::Reconcile::Verify: whether a receipt's artifact still holds the bytes its attempt recorded

/// Whether a receipt's artifact still holds the bytes its attempt recorded.
pub(in crate::Reconcile) fn Fn(
	LandRoot:&Path,

	Bytes:&[u8],
) -> ErrorResultType<Verdict> {

	let Artifact = super::Field::Fn(Bytes, "Artifact")?;

	let Attempt = super::Field::Fn(Bytes, "Attempt")?;

	let Path = LandRoot.join(&Artifact);

	match Hosted::Digest::Stream::Read(&Path) {
		Ok((Actual, _)) => {
			match Actual == Attempt {
				true => Ok(Verdict::Match),

				false => Ok(Verdict::Drift),
			}
		},

		Err(_) => Ok(Verdict::Unreadable),
	}
}


#[cfg(test)]
mod Tests {
	use super::Fn;

	use super::super::Verdict::ReconcileVerdictEnum as Verdict;

	#[test]
	fn streams_large_artifact_digest_and_reports_match_drift_unreadable() {
		let Root = TestSupport::Scratch::Dir::Fn("land-knowledge-reconcile", "root");

		let Artifact = Root.join("artifact.bin");

		let Bytes:Vec<u8> = (0..200_000usize)
			.map(|Index| ((Index * 11) % 251) as u8)
			.collect();

		std::fs::write(&Artifact, &Bytes).expect("artifact write");

		let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

		let Record = serde_json::json!({"Artifact":"artifact.bin","Attempt":Digest});

		let Record_Bytes = serde_json::to_vec(&Record).expect("record encode");

		assert!(matches!(
			Fn(&Root, &Record_Bytes),

			Ok(Verdict::Match)
		));

		let Drifted = serde_json::json!({"Artifact":"artifact.bin","Attempt":"00"});

		let Drifted_Bytes = serde_json::to_vec(&Drifted).expect("drift encode");

		assert!(matches!(
			Fn(&Root, &Drifted_Bytes),

			Ok(Verdict::Drift)
		));

		let Missing = serde_json::json!({"Artifact":"missing.bin","Attempt":"00"});

		let Missing_Bytes = serde_json::to_vec(&Missing).expect("missing encode");

		assert!(matches!(
			Fn(&Root, &Missing_Bytes),

			Ok(Verdict::Unreadable)
		));

		TestSupport::Scratch::Clean::Fn(&Root);
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use super::Verdict::ReconcileVerdictEnum as Verdict;
