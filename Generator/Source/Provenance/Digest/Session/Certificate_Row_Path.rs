//! # Provenance::Digest::Session::Certificate_Row_Path: the path part of one certificate row

pub(in crate::Provenance::Digest::Session) fn Fn(Row: &Hosted::Certificate::DigestRow) -> &str {
	if Row.Kind == "Section" {
		Row.Path
			.split_once('#')
			.map(|(Path, _)| Path)
			.unwrap_or(Row.Path.as_str())
	} else {
		Row.Path.as_str()
	}
}
