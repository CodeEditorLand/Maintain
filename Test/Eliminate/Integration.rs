#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]
//=============================================================================//
// File Path: Element/Maintain/tests/Eliminate/Integration.rs
//=============================================================================//
// Integration test suite for the Eliminate module.
//
// Each sub-module:
//   (a) asserts the transformed output matches the expected string (same AST
//       comparison as Syntactic), AND
//   (b) compiles the *transformed* snippet with
//           rustc --edition=2024 --crate-type=lib
//       to prove that the output is semantically valid Rust, not just
//       syntactically equivalent to the expected string.
//
// Every test snippet is self-contained: it uses only `std` / primitives and
// inline mock-type definitions so it can be handed directly to `rustc` with no
// external crate dependencies.
//
// Skip the compile step (fast / no-rustc CI):
//   SKIP_COMPILE=1 cargo test --test Integration
//
// Run both pipelines together:
//   cargo test --test Syntactic --test Integration
//   cargo test            # runs both because both are declared in Cargo.toml
//=============================================================================//

use Maintain::Eliminate::{Options, Transform};

// ---------------------------------------------------------------------------
// Sub-module declarations - one file per test or closely related test group
// ---------------------------------------------------------------------------

// When Integration.rs is the test-crate root, Rust resolves plain `mod X;`
// as a sibling file (tests/Eliminate/X.rs).  Use explicit `#[path]` to point
// into the Integration/ subdirectory instead.
#[path = "Integration/BinaryParens.rs"]
mod BinaryParens;

#[path = "Integration/BlockIntoIfLet.rs"]
mod BlockIntoIfLet;

#[path = "Integration/BorrowInline.rs"]
mod BorrowInline;

#[path = "Integration/CastExpr.rs"]
mod CastExpr;

#[path = "Integration/Chain.rs"]
mod Chain;

#[path = "Integration/ClosureCaptureKept.rs"]
mod ClosureCaptureKept;

#[path = "Integration/ClosureLocal.rs"]
mod ClosureLocal;

#[path = "Integration/Idempotent.rs"]
mod Idempotent;

#[path = "Integration/IfGuard.rs"]
mod IfGuard;

#[path = "Integration/LoopURI.rs"]
mod LoopURI;

#[path = "Integration/MatchScrutinee.rs"]
mod MatchScrutinee;

#[path = "Integration/MtimeChain.rs"]
mod MtimeChain;

#[path = "Integration/MultiUseKept.rs"]
mod MultiUseKept;

#[path = "Integration/NegatedBool.rs"]
mod NegatedBool;

#[path = "Integration/NestedScope.rs"]
mod NestedScope;

#[path = "Integration/QuestionMark.rs"]
mod QuestionMark;

#[path = "Integration/Shadow.rs"]
mod Shadow;

#[path = "Integration/Simple.rs"]
mod Simple;

#[path = "Integration/StructLiteral.rs"]
mod StructLiteral;

#[path = "Integration/TypeAnnotation.rs"]
mod TypeAnnotation;

// ---------------------------------------------------------------------------
// Shared helpers (accessed from sub-modules as `super::function_name(...)`)
// ---------------------------------------------------------------------------

/// Run the elimination transform and return the normalised output.
/// Returns the normalised *original* when no transformation was applied.
pub fn transform(Source:&str) -> String {
	transform_with(Source, Options::Struct::Default())
}

pub fn transform_with(Source:&str, ResolvedOptions:Options::Struct) -> String {
	let Out = Transform::Preserve::Fn(Source, &ResolvedOptions)
		.expect("transform failed");

	let Text = match Out {
		Some(Text) => Text,

		None => Source.to_string(),
	};

	norm(&Text)
}

/// Normalise `Source` through prettyplease so whitespace differences are
/// ignored.
pub fn norm(Source:&str) -> String {
	let Program:syn::File = syn::parse_str(Source).unwrap();

	prettyplease::unparse(&Program)
}

/// Assert the transformation output matches `Expected`.
pub fn assert_eliminates(Input:&str, Expected:&str) {
	assert_eq!(transform(Input), norm(Expected));
}

/// Assert the input is not changed by the transform.
pub fn assert_unchanged(Input:&str) {
	let ResolvedOptions = Options::Struct::Default();

	let Result =
		Transform::Preserve::Fn(Input, &ResolvedOptions).expect("transform");

	assert!(
		Result.is_none(),
		"expected no change but got:\n{}",
		Result.unwrap()
	);
}

/// A scratch directory owned by a single `compile` invocation.
///
/// The directory is removed when the guard drops, so the source file and
/// rustc's metadata output live and die together.  Two tests - or two
/// concurrent runs of this test binary - therefore never share a path, which
/// is what made a fixed name in the process-wide temp directory racy.
struct ScratchDir(std::path::PathBuf);

impl ScratchDir {
	fn New(Label:&str) -> Self {
		use std::sync::atomic::{AtomicU64, Ordering};

		static Next:AtomicU64 = AtomicU64::new(0);

		let At = std::env::temp_dir().join(format!(
			"Maintain-eliminate-{}-{}-{}",
			std::process::id(),
			Next.fetch_add(1, Ordering::Relaxed),
			Label
		));

		let _ = std::fs::remove_dir_all(&At);

		std::fs::create_dir_all(&At).unwrap_or_else(|E| {
			panic!("create temp dir {}: {}", At.display(), E)
		});

		Self(At)
	}

	fn At(&self) -> &std::path::Path { &self.0 }
}

impl Drop for ScratchDir {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

/// Write `Code` to a temp file and invoke
/// `rustc --edition=2024 --crate-type=lib` on it.  Panics when rustc exits
/// non-zero.
///
/// `Label` identifies the test (e.g. `"Simple__SimpleInline"`) and is used for
/// the scratch directory and source filename.
///
/// Set `SKIP_COMPILE=1` to bypass the compile step.
pub fn compile(Code:&str, Label:&str) {
	if std::env::var("SKIP_COMPILE").as_deref() == Ok("1") {
		return;
	}

	use std::io::Write;

	let Scratch = ScratchDir::New(Label);

	let SrcPath = Scratch.At().join(format!("eliminate_integ_{}.rs", Label));

	{
		let mut F = std::fs::File::create(&SrcPath).unwrap_or_else(|E| {
			panic!("create temp file {}: {}", SrcPath.display(), E)
		});

		F.write_all(Code.as_bytes()).unwrap_or_else(|E| {
			panic!("write temp file {}: {}", SrcPath.display(), E)
		});
	}

	let Out = std::process::Command::new("rustc")
		.arg("--edition=2024")
		.arg("--crate-type=lib")
		.arg("--emit=metadata")
		.arg("--out-dir")
		.arg(Scratch.At())
		.arg(&SrcPath)
		.output()
		.unwrap_or_else(|E| {
			panic!(
				"failed to launch rustc - ensure rustc is in PATH (or set \
				 SKIP_COMPILE=1): {}",
				E
			)
		});

	if !Out.status.success() {
		// Keep the scratch tree so the exact source rustc saw survives the
		// panic for inspection.
		let Kept = Scratch.At().to_path_buf();

		std::mem::forget(Scratch);

		panic!(
			"transformed code did not compile for {} (scratch kept at \
			 {}):\n\nSOURCE:\n{}\n\nSTDERR:\n{}",
			Label,
			Kept.display(),
			Code,
			String::from_utf8_lossy(&Out.stderr),
		);
	}
}

/// Run the full assertion: (a) transform output matches `Expected`, and
/// (b) the transformed output compiles.
///
/// `Preamble` is prepended to the transformed source before compilation
/// (use it to define mock types/functions referenced by the snippet).
pub fn assert_eliminates_and_compiles(
	Input:&str,

	Expected:&str,

	Preamble:&str,

	Label:&str,
) {
	assert_eliminates(Input, Expected);

	let Transformed = transform(Input);

	let FullCode = format!(
		"#![allow(unused, dead_code, non_snake_case, \
		 non_camel_case_types)]\n{}\n{}",
		Preamble, Transformed
	);

	compile(&FullCode, Label);
}

/// Assert the input is unchanged AND that the (normalised) input compiles.
pub fn assert_unchanged_and_compiles(Input:&str, Preamble:&str, Label:&str) {
	assert_unchanged(Input);

	let FullCode = format!(
		"#![allow(unused, dead_code, non_snake_case, \
		 non_camel_case_types)]\n{}\n{}",
		Preamble,
		norm(Input)
	);

	compile(&FullCode, Label);
}
