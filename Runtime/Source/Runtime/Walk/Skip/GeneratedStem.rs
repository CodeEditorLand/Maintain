//! # Runtime::Walk::Skip::GeneratedStem::Fn: whether a file stem names generated code

/// Whether a file stem names generated code.
pub fn Fn(Stem:&str) -> bool {

	Stem.contains("Generated") || Stem == "BridgeShapeGenerated"
}
