//! # CodegenOutput::Output::Batch: per-file skip probe, bounded parallel render and ordered write-if-changed
//!
//! ## Contract
//!
//! - `Job` / `Bytes(LandRoot, DryRun, Jobs) -> Type<bool>`: for every job in
//!   order probe the shared `Hosted::Stage::Cache` through `Emit::Skip::Begin`
//!   before rendering; render only the misses on the bounded ordered
//!   `Runtime::Pool::Ordered::Fn::Fn` pool, preserving job order and the first
//!   render error in that order; then write each miss through the one
//!   `Emit::Write::Bytes::Fn` stage, record its pre-render marker through
//!   `Ticket::Record`, and return whether any file changed. Hits render nothing
//!   and write nothing. `Bytes_Emits` is the same pipeline returning one
//!   `Emit::Struct` per job in job order for verbs that print every artifact.
//! - `Verbatim_Job` / `Verbatim(LandRoot, DryRun, Jobs) -> Type<bool>`: the
//!   same probe/parallel-render/ordered-write pipeline for an unstamped
//!   verbatim artifact written through `Hosted::File::Writes::WriteChanged::Fn`; a dry
//!   run compares without writing and never records.
//! - `MUST` preserve per-file incrementality and output order: probes run in
//!   job order, only misses render, renders run in parallel and fold in job
//!   order, and writes run sequentially in job order so error precedence and
//!   bytes match the sequential `Emit::Skip::Fn`/`Skip::Verbatim` calls.
//! - `MUST NOT` add a cache, namespace or pool: it composes the existing
//!   `Emit::Skip`, `Emit::Write`, `Hosted::File::Writes::WriteChanged` and
//!   `Runtime::Pool::Ordered` owners.
//!
//! ## Limits
//!
//! - A render closure must be `Sync`; it renders one artifact's bytes and must
//!   not write files or cache markers (the batch owns the ordered write and
//!   record phase).
//! - Does not change dry-run, marker or byte-comparison semantics of the
//!   underlying `Emit::Skip` calls.
//!
//! Because: multi-output Codegen verbs keep per-file skip markers and
//! write-if-changed while rendering independent missed artifacts concurrently
//! without changing bytes, digests, marker keys or output order.

/// One stamped output artifact rendered only on a pre-render cache miss.
pub struct Job<'a> {
	/// Output path (inside `LandRoot`).
	pub At: PathBuf,

	/// Provenance producer.
	pub Producer: &'a str,

	/// Renderer identity and version.
	pub Renderer: &'a str,

	/// Canonical derived-input material digest.
	pub Material: String,

	/// Pure render closure returning the bytes for a cache miss.
	pub Render: Box<dyn Fn() -> ErrorResultType<Vec<u8>> + Sync + 'a>,
}

/// One verbatim output artifact rendered only on a pre-render cache miss.
pub struct Verbatim_Job<'a> {
	/// Output path (inside `LandRoot`).
	pub At: PathBuf,

	/// Provenance producer.
	pub Producer: &'a str,

	/// Renderer identity and version.
	pub Renderer: &'a str,

	/// Canonical derived-input material digest.
	pub Material: String,

	/// Error prefix for a write failure.
	pub Label: &'a str,

	/// Pure render closure returning the text for a cache miss.
	pub Render: Box<dyn Fn() -> String + Sync + 'a>,
}

/// Probe, render misses in parallel and write stamped artifacts in order.
///
/// Returns whether any file changed.
///
/// # Errors
///
/// Returns the first render or write refusal in job order.
pub fn Bytes<'a>(
	LandRoot: &Path,

	DryRun: bool,

	Jobs: Vec<Job<'a>>,
) -> ErrorResultType<bool> {
	Ok(Bytes_Emits(LandRoot, DryRun, Jobs)?.iter().any(|Each| Each.Changed))
}

/// Probe, render misses in parallel and write stamped artifacts in order,
/// returning one `Emit::Struct` per job in job order.
///
/// # Errors
///
/// Returns the first render or write refusal in job order.
pub fn Bytes_Emits<'a>(
	LandRoot: &Path,

	DryRun: bool,

	Jobs: Vec<Job<'a>>,
) -> ErrorResultType<Vec<::Generator::Codegen::Engine::Emit::Struct::EngineEmit>>
{
	let mut Tickets: Vec<
		Option<::Generator::Codegen::Engine::Emit::Skip::Ticket>,
	> = Vec::with_capacity(Jobs.len());

	let mut Misses: Vec<usize> = Vec::new();

	for (Index, Each) in Jobs.iter().enumerate() {
		match ::Generator::Codegen::Engine::Emit::Skip::Begin(
			LandRoot,
			&Each.At,
			Each.Producer,
			Each.Renderer,
			&Each.Material,
		) {
			::Generator::Codegen::Engine::Emit::Skip::Decision::Hit => {
				Tickets.push(None);
			},

			::Generator::Codegen::Engine::Emit::Skip::Decision::Miss(
				Ticket,
			) => {
				Tickets.push(Some(Ticket));

				Misses.push(Index);
			},
		}
	}

	let Rendered: Vec<Vec<u8>> =
		::Runtime::Pool::Ordered::Fn::Fn(&Misses, |Index| {
			let Render: &(dyn Fn() -> ErrorResultType<Vec<u8>> + Sync) =
				&*Jobs[*Index].Render;

			Render()
		})?;

	let mut Rendered = Rendered.into_iter();

	let mut Emits: Vec<::Generator::Codegen::Engine::Emit::Struct::EngineEmit> =
		Vec::with_capacity(Jobs.len());

	for (Index, Each) in Jobs.iter().enumerate() {
		let Some(Ticket) = Tickets[Index].as_ref() else {
			Emits.push(
				::Generator::Codegen::Engine::Emit::Struct::EngineEmit {
					Path: Each.At.clone(),
					Changed: false,
				},
			);

			continue;
		};

		let Some(Bytes) = Rendered.next() else {
			return Err(RuntimeErrorEnum::Manifest(String::from(
				"codegen batch: rendered output count mismatch",
			)));
		};

		let Emitted = ::Generator::Codegen::Engine::Emit::Write::Bytes::Fn(
			&Each.At,
			Bytes,
			Each.Producer,
			DryRun,
			None,
		)?;

		Ticket.Record(DryRun);

		Emits.push(Emitted);
	}

	Ok(Emits)
}

/// Probe, render misses in parallel and write verbatim artifacts in order.
///
/// # Errors
///
/// Returns the first render or write refusal in job order, with the job label
/// prefixed on a write failure.
pub fn Verbatim<'a>(
	LandRoot: &Path,

	DryRun: bool,

	Jobs: Vec<Verbatim_Job<'a>>,
) -> ErrorResultType<bool> {
	let mut Tickets: Vec<
		Option<::Generator::Codegen::Engine::Emit::Skip::Ticket>,
	> = Vec::with_capacity(Jobs.len());

	let mut Misses: Vec<usize> = Vec::new();

	for (Index, Each) in Jobs.iter().enumerate() {
		match ::Generator::Codegen::Engine::Emit::Skip::Begin(
			LandRoot,
			&Each.At,
			Each.Producer,
			Each.Renderer,
			&Each.Material,
		) {
			::Generator::Codegen::Engine::Emit::Skip::Decision::Hit => {
				Tickets.push(None);
			},

			::Generator::Codegen::Engine::Emit::Skip::Decision::Miss(
				Ticket,
			) => {
				Tickets.push(Some(Ticket));

				Misses.push(Index);
			},
		}
	}

	let Rendered: Vec<String> =
		::Runtime::Pool::Ordered::Fn::Fn(&Misses, |Index| {
			let Render: &(dyn Fn() -> String + Sync) = &*Jobs[*Index].Render;

			Ok(Render())
		})?;

	let mut Rendered = Rendered.into_iter();

	let mut Changed = false;

	for (Index, Each) in Jobs.iter().enumerate() {
		let Some(Ticket) = Tickets[Index].as_ref() else {
			continue;
		};

		let Some(Text) = Rendered.next() else {
			return Err(RuntimeErrorEnum::Manifest(String::from(
				"codegen batch: rendered output count mismatch",
			)));
		};

		if DryRun {
			Changed |=
				!Hosted::File::Writes::Same::Text(&Each.At, &Text).unwrap_or(false);

			continue;
		}

		let Wrote =
			Hosted::File::Writes::WriteChanged::Fn(&Each.At, &Text).map_err(|Why| {
				RuntimeErrorEnum::Manifest(format!("{}: {Why}", Each.Label))
			})?;

		Ticket.Record(false);

		Changed |= Wrote;
	}

	Ok(Changed)
}

#[cfg(test)]
mod Test {
	use std::sync::atomic::{AtomicUsize, Ordering};

	use ::Generator::Runtime::Error::RuntimeErrorEnum;

	use super::{Bytes, Job, Verbatim, Verbatim_Job};

	fn Scratch(Label: &str) -> std::path::PathBuf {
		static NEXT: AtomicUsize = AtomicUsize::new(0);

		TestSupport::Scratch::Dir::Fn(
			"land-codegen-batch",
			&format!("{Label}-{}", NEXT.fetch_add(1, Ordering::Relaxed)),
		)
	}

	#[test]
	fn BytesWritesMissesInOrderAndReportsFirstRenderErrorInJobOrder() {
		let Root = Scratch("order");

		let Written = Bytes(
			&Root,
			false,
			vec![
				Job {
					At: Root.join("One.txt"),
					Producer: "Test Producer",
					Renderer: "Test::Batch::One/1",
					Material: String::from("material-one"),
					Render: Box::new(|| Ok(b"one".to_vec())),
				},
				Job {
					At: Root.join("Two.txt"),
					Producer: "Test Producer",
					Renderer: "Test::Batch::Two/1",
					Material: String::from("material-two"),
					Render: Box::new(|| Ok(b"two".to_vec())),
				},
			],
		)
		.expect("ordered batch write");

		assert!(Written, "cold batch writes changed files");

		assert_eq!(
			std::fs::read(Root.join("One.txt")).expect("one"),
			b"one".to_vec()
		);

		assert_eq!(
			std::fs::read(Root.join("Two.txt")).expect("two"),
			b"two".to_vec()
		);

		assert!(
			!Bytes(
				&Root,
				false,
				vec![Job {
					At: Root.join("One.txt"),
					Producer: "Test Producer",
					Renderer: "Test::Batch::One/1",
					Material: String::from("material-one"),
					Render: Box::new(|| Ok(b"one".to_vec())),
				}],
			)
			.expect("unchanged batch"),
			"an unchanged batch reports no change"
		);

		let Failed = Bytes(
			&Root,
			false,
			vec![
				Job {
					At: Root.join("Good.txt"),
					Producer: "Test Producer",
					Renderer: "Test::Batch::Good/1",
					Material: String::from("material-good"),
					Render: Box::new(|| Ok(b"good".to_vec())),
				},
				Job {
					At: Root.join("Bad.txt"),
					Producer: "Test Producer",
					Renderer: "Test::Batch::Bad/1",
					Material: String::from("material-bad"),
					Render: Box::new(|| {
						Err(RuntimeErrorEnum::Refused(String::from(
							"first render error",
						)))
					}),
				},
				Job {
					At: Root.join("Later.txt"),
					Producer: "Test Producer",
					Renderer: "Test::Batch::Later/1",
					Material: String::from("material-later"),
					Render: Box::new(|| {
						Err(RuntimeErrorEnum::Refused(String::from(
							"later render error",
						)))
					}),
				},
			],
		)
		.expect_err("render failure");

		assert!(
			Failed.to_string().contains("first render error"),
			"first failing job in order is reported: {Failed}"
		);

		assert!(
			!Root.join("Good.txt").exists(),
			"no write happens when the ordered render phase fails"
		);

		TestSupport::Scratch::Clean::Fn(&Root);
	}

	#[test]
	fn VerbatimDryRunComparesWithoutWritingAndRealRunWritesInOrder() {
		let Root = Scratch("verbatim");

		let Job = |Name: &str, Text: &'static str| {
			Verbatim_Job {
				At: Root.join(Name),

				Producer: "Test Producer",

				Renderer: "Test::Batch::Verbatim/1",

				Material: String::from("verbatim-material"),

				Label: "test verbatim",

				Render: Box::new(move || String::from(Text)),
			}
		};

		assert!(
			Verbatim(
				&Root,
				true,
				vec![Job("One.txt", "one"), Job("Two.txt", "two")],
			)
			.expect("dry verbatim"),
			"dry run reports missing outputs"
		);

		assert!(!Root.join("One.txt").exists());

		assert!(!Root.join("Two.txt").exists());

		assert!(
			Verbatim(
				&Root,
				false,
				vec![Job("One.txt", "one"), Job("Two.txt", "two")],
			)
			.expect("real verbatim"),
			"real run writes missing outputs"
		);

		assert_eq!(
			std::fs::read_to_string(Root.join("One.txt")).expect("one"),
			"one"
		);

		assert_eq!(
			std::fs::read_to_string(Root.join("Two.txt")).expect("two"),
			"two"
		);

		assert!(
			!Verbatim(
				&Root,
				true,
				vec![Job("One.txt", "one"), Job("Two.txt", "two")],
			)
			.expect("dry verbatim current"),
			"dry run compares current outputs"
		);

		TestSupport::Scratch::Clean::Fn(&Root);
	}
}

use std::path::{Path, PathBuf};

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
