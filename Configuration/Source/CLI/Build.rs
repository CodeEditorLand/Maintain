//! # CLI::Build: the build command's argument set
//!
//! ## Contract
//!
//! - `Argument::BuildArgumentRow`: clap parser for a configuration-driven
//!   build: subcommand, profile, configuration path, global overrides
//!   (`Workbench`, `NodeVersion`, `Environment`, `Dependency`, repeatable
//!   `Env`), `DryRun`, `Verbose`, `MergeEnvironment` and passthrough
//!   `BuildArgs`.
//! - `Verb::Enum`: the six subcommands `Build`, `ListProfiles`, `ShowProfile`,
//!   `ValidateProfile`, `Resolve` and `Plan`.
//! - `MUST` every long flag and command name be written out in PascalCase; no
//!   `rename_all`.
//! - Refuses an invalid `--Profile` when
//!   `ConfigurationCore::Parse::Profile::Fn` returns `Err` (mechanism: clap
//!   `value_parser`).
//!
//! ## Limits
//!
//! - Does not execute a build; `Build::Driver::CLI::Fn` owns dispatch.
//! - Does not validate the `ShowProfile`, `ValidateProfile` or `Resolve`
//!   profile strings at parse time; only the root `--Profile` and `Build
//!   --Profile` use `Profile::Fn`.
//!
//! Cohesive mechanism: `Argument::BuildArgumentRow` and `Verb::Enum` are the
//! parser and its subcommand set; the flags and the subcommands they qualify
//! stay in one module tree.
//!
//! Schema index: declares `Argument` and `Verb`; each leaf owns one type.

pub mod Argument;

pub mod Verb;
