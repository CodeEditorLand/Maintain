//! # Test::GenerationEffect::Cases::Pre_Render_Skip_Resolves_Outputs_Through_Stage_Cache: A pre-render marker skips the renderer for an unchanged artifact, re-renders on a changed material or tampered output, and never records on a dry run.

/// A pre-render marker skips the renderer for an unchanged artifact.
#[test]
fn Pre_Render_Skip_Resolves_Outputs_Through_Stage_Cache() {

	use std::sync::atomic::{AtomicUsize, Ordering};

	let Scratch = Scratch::New("pre-render-skip");

	let At = Scratch.At("Out.json");

	let Root = At.parent().expect("scratch root").to_path_buf();

	let Calls = AtomicUsize::new(0);

	let First = Emit::Skip::Fn(
		&Root,

		&At,

		"Test Producer",

		"Test::Renderer/1",

		"material-1",

		false,

		|| {
			Calls.fetch_add(1, Ordering::SeqCst);

			Ok(b"{\"A\":1}".to_vec())
		},
	)
	.expect("first render");

	assert!(First.Changed, "the first real run writes the artifact");

	assert_eq!(Calls.load(Ordering::SeqCst), 1);

	assert_eq!(std::fs::read(&At).expect("read"), b"{\"A\":1}".to_vec());

	let Second = Emit::Skip::Fn(
		&Root,

		&At,

		"Test Producer",

		"Test::Renderer/1",

		"material-1",

		false,

		|| {
			Calls.fetch_add(1, Ordering::SeqCst);

			Ok(b"{\"A\":1}".to_vec())
		},
	)
	.expect("pre-render hit");

	assert!(!Second.Changed, "the recorded marker skips rendering and writing");

	assert_eq!(Calls.load(Ordering::SeqCst), 1, "the renderer was not called");

	let Dry = Emit::Skip::Fn(
		&Root,

		&At,

		"Test Producer",

		"Test::Renderer/1",

		"material-1",

		true,

		|| {
			Calls.fetch_add(1, Ordering::SeqCst);

			Ok(b"{\"A\":1}".to_vec())
		},
	)
	.expect("dry pre-render hit");

	assert!(!Dry.Changed);

	assert_eq!(Calls.load(Ordering::SeqCst), 1);

	std::fs::write(&At, b"{\"A\":2}").expect("tamper");

	let Dry_Tampered = Emit::Skip::Fn(
		&Root,

		&At,

		"Test Producer",

		"Test::Renderer/1",

		"material-1",

		true,

		|| {
			Calls.fetch_add(1, Ordering::SeqCst);

			Ok(b"{\"A\":1}".to_vec())
		},
	)
	.expect("dry tampered");

	assert!(Dry_Tampered.Changed, "an altered output digest is a miss");

	assert_eq!(Calls.load(Ordering::SeqCst), 2);

	assert_eq!(
		std::fs::read(&At).expect("read"),

		b"{\"A\":2}".to_vec(),

		"a dry run never writes"
	);

	let Changed_Material = Emit::Skip::Fn(
		&Root,

		&At,

		"Test Producer",

		"Test::Renderer/1",

		"material-2",

		false,

		|| {
			Calls.fetch_add(1, Ordering::SeqCst);

			Ok(b"{\"A\":1}".to_vec())
		},
	)
	.expect("changed material");

	assert!(
		Changed_Material.Changed,

		"a new material renders and repairs the output"
	);

	assert_eq!(Calls.load(Ordering::SeqCst), 3);

	assert_eq!(std::fs::read(&At).expect("read"), b"{\"A\":1}".to_vec());

	let Reuse = Emit::Skip::Fn(
		&Root,

		&At,

		"Test Producer",

		"Test::Renderer/1",

		"material-2",

		false,

		|| {
			Calls.fetch_add(1, Ordering::SeqCst);

			Ok(b"{\"A\":1}".to_vec())
		},
	)
	.expect("material-2 hit");

	assert!(!Reuse.Changed);

	assert_eq!(Calls.load(Ordering::SeqCst), 3);

	// Two-phase path: Begin records only after the caller writes on a real run.
	let Phase_At = Scratch.At("Phase.json");

	match Emit::Skip::Begin(
		&Root,

		&Phase_At,

		"Test Producer",

		"Test::Renderer::Phase/1",

		"phase-material",
	) {
		Emit::Skip::Decision::Miss(Ticket) => {
			let Emitted = Emit::Write::Bytes::Fn(
				Ticket.Path(),

				b"{\"B\":1}".to_vec(),

				"Test Producer",

				false,

				None,
			)
			.expect("phase write");

			assert!(Emitted.Changed);

			Ticket.Record(false);
		},

		Emit::Skip::Decision::Hit => {
			panic!("the first phase probe must miss")
		},
	}

	assert!(
		matches!(
			Emit::Skip::Begin(
				&Root,

				&Phase_At,

				"Test Producer",

				"Test::Renderer::Phase/1",

				"phase-material",
			),

			Emit::Skip::Decision::Hit
		),

		"the recorded phase marker hits after the caller write"
	);

	// Verbatim path: the unstamped write is skipped and never double-written.
	let Verbatim_At = Scratch.At("Verbatim.ts");

	let Verbatim_Calls = AtomicUsize::new(0);

	let First_Verbatim = Emit::Skip::Verbatim(
		&Root,

		&Verbatim_At,

		"Test Producer",

		"Test::Renderer::Verbatim/1",

		"verbatim-material",

		false,

		"test verbatim",

		|| {
			Verbatim_Calls.fetch_add(1, Ordering::SeqCst);

			String::from("export const A = 1;\n")
		},
	)
	.expect("first verbatim");

	assert!(First_Verbatim);

	assert_eq!(Verbatim_Calls.load(Ordering::SeqCst), 1);

	assert_eq!(
		std::fs::read_to_string(&Verbatim_At).expect("read"),

		"export const A = 1;\n"
	);

	let Second_Verbatim = Emit::Skip::Verbatim(
		&Root,

		&Verbatim_At,

		"Test Producer",

		"Test::Renderer::Verbatim/1",

		"verbatim-material",

		false,

		"test verbatim",

		|| {
			Verbatim_Calls.fetch_add(1, Ordering::SeqCst);

			String::from("export const A = 1;\n")
		},
	)
	.expect("verbatim hit");

	assert!(!Second_Verbatim);

	assert_eq!(Verbatim_Calls.load(Ordering::SeqCst), 1);
}

use ::Generator::Codegen::Engine::Emit;

use crate::Support::Scratch::SupportScratch as Scratch;
