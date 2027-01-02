//! # Provenance::Check::Context::Certificate_Context: content digest and section-root projection of one declared certificate

pub(super) fn Fn(
	Root: &Path,

	Session: &::Generator::Provenance::Digest::Session::Struct<'_>,

	Relative: &str,

	Shard_Roots: &[(String, String)],
) -> String {
	if Relative.is_empty() {
		return String::from("-");
	}

	let Scanned =
		Hosted::Scan::File::Parsed::<(
			String,
			Result<Hosted::Derivation::Certificate, String>,
		)>("provenance-certificate", &Root.join(Relative), |Text| {
			(Text.to_string(), Hosted::Certificate::Parse(Text))
		});

	let Ok(Scanned) = Scanned else {
		return String::from("missing");
	};

	let (Text, Certificate) = Scanned.as_ref();

	let Content = Hosted::Digest::Bytes::Fn(Text.as_bytes());

	match Certificate {
		Ok(Cert) => {
			let Inputs = Session.Certificate_Section_Root(Cert, &Cert.Inputs);

			let Outputs = Session.Certificate_Section_Root(Cert, &Cert.Outputs);

			let Shards =
				Shard::Certificate_Shard_Digest(Shard_Roots, Cert);

			format!("{Content}\u{1f}{Inputs}\u{1f}{Outputs}\u{1f}{Shards}")
		},

		Err(_) => format!("{Content}\u{1f}invalid"),
	}
}

use std::path::Path;

use crate::Provenance::Shard;
