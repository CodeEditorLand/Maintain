//! # Test::Oracle::Git::TheWholePinnedCheckoutIsScanned: runs the whole pinned checkout; ignored by default because it reads thousands of files

/// Runs the whole pinned checkout. Ignored by default: it reads thousands of
/// files, so it is a deliberate act rather than part of the unit gate. Run it
/// with `cargo test -p Maintain --test Oracle -- --ignored --nocapture`.
#[test]
#[ignore = "reads the whole upstream checkout"]
fn TheWholePinnedCheckoutIsScanned() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor");

	match Root.is_dir() {
		true => {},

		false => {
			eprintln!("no checkout at {}", Root.display());

			return;
		},
	}

	// The label is a claim about the working tree, not a verified pin: `Tree`
	// observes whatever the source hands it. A Git-backed source is what turns
	// the revision into a fact.
	let Corpus =
		Oracle::Scan::Tree::Fn(&Oracle::Origin::Working::OriginWorking {
			Label: "ae1b7c7c0623bca7060a32be5702ef7a99716391".to_string(),

			Root: Root.clone(),
		});

	let Parsed: usize = Corpus.Modules.len();

	let Skipped: usize = Corpus.Skipped.len();

	println!(
		"modules={} declarations={} proxies={} skipped={} ignored={}",
		Parsed,
		Corpus.Declarations(),
		Corpus.Proxies(),
		Skipped,
		Corpus.Ignored.values().sum::<usize>()
	);

	for Each in &Corpus.Ignored {
		println!("  ignored .{}: {}", Each.0, Each.1);
	}

	for Each in Corpus.Skipped.iter().take(10) {
		println!("  skipped {}: {}", Each.Path, Each.Reason);
	}

	assert!(Parsed > 1000, "the scan read {} modules", Parsed);

	// The general path must still find the surface the specialised extractor
	// measured: 172 proxy bindings in the protocol module alone.
	let Protocol = Corpus
		.Modules
		.iter()
		.find(|Each| Each.Path.ends_with("extHost.protocol.ts"))
		.expect("the protocol module was not scanned");

	assert_eq!(Protocol.Proxies.len(), 172);
}

use std::path::Path;

use Oracle;
