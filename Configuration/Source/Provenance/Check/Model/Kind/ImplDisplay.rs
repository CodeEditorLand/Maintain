//! # Provenance::Check::Model::Kind::ImplDisplay: display one finding kind

impl std::fmt::Display for super::Kind {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str(self.As_Str())
	}
}
