//! # Knowledge::Reconcile::Verify: whether a receipt's artifact still holds the bytes its attempt recorded

/// Whether a receipt's artifact still holds the bytes its attempt recorded.
pub(in crate::Knowledge::Store::Reconcile) fn Fn(
	LandRoot:&Path,

	Bytes:&[u8],
) -> Type<Verdict> {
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
	use super::super::Verdict::Enum as Verdict;

	#[test]
	fn streams_large_artifact_digest_and_reports_match_drift_unreadable() {
		let Root = std::env::temp_dir().join(format!(
			"land-knowledge-reconcile-{}",
			std::process::id()
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("temp root");

		let Artifact = Root.join("artifact.bin");

		let Bytes:Vec<u8> = (0..200_000usize)
			.map(|Index| ((Index * 11) % 251) as u8)
			.collect();

		std::fs::write(&Artifact, &Bytes).expect("artifact write");

		let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

		let Record = serde_json::json!({"Artifact":"artifact.bin","Attempt":Digest});

		let Record_Bytes = serde_json::to_vec(&Record).expect("record encode");

		assert!(matches!(
			Fn(&Root, &Record_Bytes).expect("match"),
			Verdict::Match
		));

		let Drifted = serde_json::json!({"Artifact":"artifact.bin","Attempt":"00"});

		let Drifted_Bytes = serde_json::to_vec(&Drifted).expect("drift encode");

		assert!(matches!(
			Fn(&Root, &Drifted_Bytes).expect("drift"),
			Verdict::Drift
		));

		let Missing = serde_json::json!({"Artifact":"missing.bin","Attempt":"00"});

		let Missing_Bytes = serde_json::to_vec(&Missing).expect("missing encode");

		assert!(matches!(
			Fn(&Root, &Missing_Bytes).expect("missing"),
			Verdict::Unreadable
		));

		let _ = std::fs::remove_dir_all(&Root);
	}
}
use std::path::Path;

use ::Generator::Runtime::Error::Result::Type;

use super::Verdict::Enum as Verdict;
