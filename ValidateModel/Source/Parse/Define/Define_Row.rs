//! # ValidateModel::Parse::Define::Define_Row: leaf

/// One row of the shared build-time define table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Define spelling (`__DEV__`, `import.meta.env.Capture`, ...).
	pub Define: String,

	/// Environment variable the define reads.
	pub Environment: String,

	/// Default value when the environment variable is absent.
	pub Default: String,

	/// Kind (`Dev`, `Build`, `Env`).
	pub Kind: String,
}
