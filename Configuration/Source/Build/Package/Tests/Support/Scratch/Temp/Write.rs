//! # Build::Package::Tests::Support::Scratch::Temp::Write: write one fixture file under the scratch directory

impl Struct {
	/// Write one fixture file under the scratch directory through the shared
	/// `TestSupport::Scratch::Write_Bytes` owner.
	pub(crate) fn Write(&self, Relative: &str, Bytes: &[u8]) {
		TestSupport::Scratch::Write_Bytes::Fn(&self.Path, Relative, Bytes);
	}
}

use super::Struct;
