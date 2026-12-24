//! # Run::Values::Environment::Merge::Resolve::ShellVariables: the shell variables the build owns

/// The shell variables the build system owns, read by every run-side
/// consumer from this one list; the workbench flags come from the workbench
/// registry.
pub const Const:&[&str] = Common::Environment::Keys::Shell::Const;
