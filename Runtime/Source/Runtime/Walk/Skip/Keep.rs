//! # Runtime::Walk::Skip::Keep::Fn: the CLI walk fence

/// The CLI walk fence: prune build outputs and vendored trees, keep generated
/// trees (their emitters already ran the Eliminate stage).
pub fn Fn(Name:&str) -> bool {

	!super::Build::Fn(Name) && !super::Dependency::Fn(Name)
}
