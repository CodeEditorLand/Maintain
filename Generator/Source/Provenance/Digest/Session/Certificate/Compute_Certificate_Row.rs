//! # Provenance::Digest::Session::Certificate::Compute_Certificate_Row: compute one certificate row digest

impl<'a> super::super::Struct<'a> {
	pub(in crate::Provenance::Digest::Session)  fn Compute_Certificate_Row(
		&self,

		DCE: bool,

		Row: &Hosted::Certificate::DigestRow,
	) -> Option<Result<(String, u64), String>> {
		if Row.Kind == "Glob" {
			if DCE {
				return self
					.Knowledge_DCE_Digests()?
					.get(&Row.Path)
					.map(|SHA| Ok((SHA.clone(), 0)));
			}

			return match self.Glob_Digest(&Row.Path) {
				Some((SHA, Bytes)) if !SHA.is_empty() => Some(Ok((SHA, Bytes))),

				_ => None,
			};
		}

		if Row.Kind == "File" || Row.Kind == "Section" {
			if let Some(Value) = self.Section_Digest(&Row.Path) {
				return Some(Value);
			}

			if Row.Kind == "File" {
				let Full = self.Root.join(&Row.Path);

				if Full.is_file() {
					return self.File_Digest(&Full).map(Ok);
				}
			}

			return None;
		}

		if Row.Kind == "Directory" {
			let Full = self.Root.join(&Row.Path);

			if Full.is_dir() {
				return self.Directory_Digest(&Full).map(Ok);
			}

			return None;
		}

		None
	}
}
