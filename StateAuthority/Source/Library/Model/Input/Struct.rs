//! # StateAuthority::Model::Input::Struct: the Input row

/// Input of the state-authority derivation: the Land root.
#[derive(Clone, Debug, Default)]
pub struct Struct {
	pub Root: std::path::PathBuf,
}
