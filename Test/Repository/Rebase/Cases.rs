//! # Test::Repository::Rebase::Cases: Cases cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `carries_the_work_tree_when_the_branch_is_standing`,
//!   `fast_forwards_a_branch_with_nothing_to_replay`,
//!   `leaves_the_branch_alone_when_the_replay_conflicts`,
//!   `replays_the_patch_onto_the_moved_mirror`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Cases/carries_the_work_tree_when_the_branch_is_standing.rs"]
pub mod carries_the_work_tree_when_the_branch_is_standing;

#[path = "Cases/fast_forwards_a_branch_with_nothing_to_replay.rs"]
pub mod fast_forwards_a_branch_with_nothing_to_replay;

#[path = "Cases/leaves_the_branch_alone_when_the_replay_conflicts.rs"]
pub mod leaves_the_branch_alone_when_the_replay_conflicts;

#[path = "Cases/replays_the_patch_onto_the_moved_mirror.rs"]
pub mod replays_the_patch_onto_the_moved_mirror;
