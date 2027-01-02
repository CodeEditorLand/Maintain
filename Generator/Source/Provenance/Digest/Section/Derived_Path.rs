//! # Provenance::Digest::Section::Derived_Path: whether a declared path names a derived section

/// Whether a declared path names a `Target/Knowledge.redb#Derived<Kind>`
/// section.
pub fn Fn(Path: &str) -> bool {
	Clean(Path).starts_with("Target/Knowledge.redb#Derived")
}

use crate::Provenance::Digest::Declared::Clean::Fn as Clean;
use std::path::Path;
