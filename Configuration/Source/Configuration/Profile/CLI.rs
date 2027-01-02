//! # Configuration::Profile::CLI: the profile CLI helpers Build and Run share
//!
//! ## Contract
//!
//! - `Alias(Name, Config) -> String`: resolve a profile alias from
//!   `Config.CLI.ProfileAliases`, or return `Name` unchanged.
//! - `Overrides(Environment, Workbench, NodeVersion, EnvironmentName,
//!   Dependency) -> BBTreeMap<String, String>`: apply explicit flag overrides
//!   on top of a resolved environment; a workbench clears the other workbench
//!   flags and `BrowserProxy` before setting the chosen one.
//! - `Dual(Entry, Config, MergeEnvironment, Overrides, Relevant)`: merge the
//!   template, shell, profile and CLI environment layers.
//! - `Header(Verb, Name, Entry)`: print the `Land <Verb>: <Name>` header.
//! - `Print(EnvironmentVariables, Indent)`: print the resolved environment.
//! - `List(Title, Config, Verbose, Indent, Verbose_Indent, Bundlers)`: list the
//!   declared profiles grouped by kind.
//! - `Show(Name, Config, Indent, Workbench_Details, Build_Command)`: show one
//!   profile; `Workbench_Details` prints the workbench feature set and
//!   `Build_Command` prints the build command.
//! - `Validate(Name, Config, Indent, Check_Workbench)`: report profile issues
//!   and warnings; `Check_Workbench` checks the workbench against
//!   `Config.Workbench.Available`.
//! - `Resolve(Name, Config, Indent, Route)`: show one profile's resolved
//!   environment; `Route` prints the Route record row when the profile maps.
//! - `Command(Name, Config) -> String`: the build command a profile kind runs.
//! - `Print_Workbench(Found)`: print one workbench feature set.
//! - `Relevant(Key, Sets) -> bool`: whether `Key` is a workbench flag or a
//!   member of any extra key set.
//! - `Shared_Arguments`: the one `Shared_Argument_Row!` clap macro owner for the
//!   root flags Build and Run share; each parser keeps only its unique fields.
//! - `MUST` each `Indent` parameter keep the caller's exact output spacing.
//!
//! ## Limits
//!
//! - Does not own the `Merge::Relevant::Fn` variable predicate;
//!   `Build::Driver::CLI::Environment::Relevant::Fn` and
//!   `Run::Setup::CLI::Resolve::Relevant::Fn` pass their own.
//! - Does not apply the build-only `Compiler=Rest` default;
//!   `Merge::Prepare::Fn` applies it after `Merge::Dual::Fn`.
//! - Does not validate the workbench name unless `Check_Workbench` is true.
//!
//! Because: the build and run CLIs each carried their own copy of these
//! presentation and resolution helpers; one owner keeps them from drifting.

pub mod Merge;

pub mod Present;

pub mod Inspect;

pub mod Selection;

pub mod Shared_Arguments;
