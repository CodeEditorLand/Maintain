//! # Test::StageCache::Support::Common::Assert_Stage: Assert one stage record's cache status, rebuild reason, changed flag and success.

/// Assert one stage record's cache status, rebuild reason, changed flag and success.
pub(crate) fn Fn(
	Record: &Record,
	Cache: Cache_Status,
	Why: Why_Rebuilt,
	Changed: bool,
) {
	assert_eq!(Record.Cache, Cache, "stage {}", Record.Stage);

	assert_eq!(Record.Why_Rebuilt, Why, "stage {}", Record.Stage);

	assert_eq!(Record.Changed, Changed, "stage {}", Record.Stage);

	assert!(Record.Success, "stage {} failed", Record.Stage);
}

use Hosted::Stage::{Cache_Status, Record, Why_Rebuilt};
