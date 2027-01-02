//! # Provenance::Digest::Declared::Pathish: whether a declared path looks like a path

pub(in crate::Provenance::Digest) fn Fn(Text: &str) -> bool { Text.contains('/') || Text.contains('.') }
