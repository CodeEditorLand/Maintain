//! # Provenance::Digest::Session::Certificate::Certificate_Row_State: current state, digest and bytes of one certificate row

impl<'a> super::super::Struct<'a> {
	pub(in crate::Provenance::Digest::Session)  fn Certificate_Row_State(
		&self,

		Certificate: &Hosted::Derivation::Certificate,

		Row: &Hosted::Certificate::DigestRow,
	) -> (&'static str, String, u64) {
		if let Some(Custom) = self.Certificate_Row(Certificate, Row) {
			return match Custom {
				Ok((SHA, Bytes)) => ("Current", SHA, Bytes),

				Err(Why) => {
					(
						"Unreadable",
						Hosted::Stage::Digest_Parts(&[
							"land.provenance-certificate-error/1",
							Why.as_str(),
						]),
						0,
					)
				},
			};
		}

		match Row.Kind.as_str() {
			"File" | "Section" => {
				let Full = self.Root.join(Certificate_Row_Path(Row));

				match std::fs::metadata(&Full) {
					Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => {
						("Missing", String::new(), 0)
					},

					_ => {
						match self.File_Digest(&Full) {
							Some((SHA, Bytes)) => ("Current", SHA, Bytes),

							None => {
								let Lossy = Full.to_string_lossy();

								(
									"Unreadable",
									Hosted::Stage::Digest_Parts(&[
										"land.provenance-certificate-error/1",
										Lossy.as_ref(),
									]),
									0,
								)
							},
						}
					},
				}
			},

			"Directory" => {
				let Full = self.Root.join(&Row.Path);

				if !Full.is_dir() {
					return ("Missing", String::new(), 0);
				}

				match self.Directory_Digest(&Full) {
					Some((SHA, Bytes)) => ("Current", SHA, Bytes),

					None => {
						let Lossy = Full.to_string_lossy();

						(
							"Unreadable",
							Hosted::Stage::Digest_Parts(&[
								"land.provenance-certificate-error/1",
								Lossy.as_ref(),
							]),
							0,
						)
					},
				}
			},

			"Glob" => {
				match self.Glob_Digest(&Row.Path) {
					Some((SHA, _)) if SHA.is_empty() => {
						("Empty", String::new(), 0)
					},

					Some((SHA, Bytes)) => ("Current", SHA, Bytes),

					None => {
						(
							"Unreadable",
							Hosted::Stage::Digest_Parts(&[
								"land.provenance-certificate-error/1",
								Row.Path.as_str(),
							]),
							0,
						)
					},
				}
			},

			_ => ("Recorded", Row.SHA256.clone(), Row.Bytes),
		}
	}
}

use crate::Provenance::Digest::Session::Certificate_Row_Path::Fn as Certificate_Row_Path;
