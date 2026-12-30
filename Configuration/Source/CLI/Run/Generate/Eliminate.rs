//! # CLI::Run::Generate::Eliminate: Inline single-use Rust `let` bindings across a tree.
//!
//! ## Contract
//!
//! - `Fn(<Argument>) -> Type<()>`: the `Eliminate` verb: Inline single-use Rust
//!   `let` bindings across a tree.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Inline single-use Rust `let` bindings across a tree.
pub fn Fn(Argument: ::CLIEliminate::Struct) -> Type<()> {
	::CLIEliminate::Run::Fn(&::CLIEliminate::Struct {
		DryRun:Argument.DryRun,

		Glob:Argument.Glob,

		InlineComments:Argument.InlineComments,

		MaxSize:Argument.MaxSize,

		Path:Argument.Path,

		Reformat:Argument.Reformat,

		Verbose:Argument.Verbose,
	})
}

use ::Generator::Runtime::Error::Result::Type;
