//! # Test::StageCache::Support::Manual::Manual_Stage: Assert the recorded Manual stage marker fields.

/// Assert the recorded Manual stage marker fields.
pub(crate) fn Fn(Record: &Record) {
	assert_eq!(Record.Stage, "Maintain.Manual");
}

use Hosted::Stage::{Record};
