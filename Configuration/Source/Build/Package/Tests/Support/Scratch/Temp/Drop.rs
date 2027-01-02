//! # Build::Package::Tests::Support::Scratch::Temp::Drop: remove the scratch directory when dropped

impl Drop for Struct {
	fn drop(&mut self) { TestSupport::Scratch::Clean::Fn(&self.Path); }
}

use super::Struct;
