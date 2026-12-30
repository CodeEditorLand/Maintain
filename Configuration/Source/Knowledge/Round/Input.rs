//! # Knowledge::Round::Input: the digest of the input a round would consume

/// The digest of the input a round would consume.
pub(in crate::Knowledge::Cycle::Round) fn Fn(
	Facts:Option<&Path>,
) -> Result<String, String> {
	match Facts {
		None => Ok(String::new()),

		Some(At) => {
			let (Digest_Text, _) = Hosted::Digest::Stream::Read(At)
				.map_err(|Each| format!("{}: {Each}", At.display()))?;

			Ok(Digest_Text)
		},
	}
}

#[cfg(test)]
mod Tests {
	use super::Fn;

	#[test]
	fn streams_large_facts_digest_and_reports_missing_path() {
		let Root = std::env::temp_dir().join(format!(
			"land-knowledge-round-input-{}",
			std::process::id()
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("temp root");

		let Facts = Root.join("services.json");

		let Bytes:Vec<u8> = (0..200_000usize)
			.map(|Index| ((Index * 17) % 251) as u8)
			.collect();

		std::fs::write(&Facts, &Bytes).expect("facts write");

		assert_eq!(
			Fn(Some(&Facts)).expect("digest"),
			Hosted::Digest::Bytes::Fn(&Bytes)
		);

		assert_eq!(Fn(None).expect("none"), String::new());

		let Missing = Root.join("missing.json");

		let Error = Fn(Some(&Missing)).expect_err("missing refused");

		assert!(
			Error.contains("missing.json"),
			"error names the missing path: {Error}"
		);

		let _ = std::fs::remove_dir_all(&Root);
	}
}

use std::path::Path;
