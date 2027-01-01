//! # Build::Resolution::Route::Parse::RECORD: The Route record table directory, relative to the Land root.

/// The Route record table directory, relative to the Land root. The one
/// authored tables live in `Routes.rs`, `Presets.rs`, `Profiles.rs`, and
/// `Overlays.rs` under Common's `Domain::Route`; Mountain and Vine re-export
/// them.
pub const Const: &str = "Element/Common/Configuration/Source/Domain/Route";

use self::Const as RECORD;
