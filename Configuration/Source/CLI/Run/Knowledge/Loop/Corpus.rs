//! # CLI::Run::Knowledge::Loop::Corpus: Export recorded Console sessions as redacted JSONL (one file per session).
//!
//! ## Contract
//!
//! - `Fn(<Session>, <Out>, <Split>, <Store>) -> Type<()>`: the `Corpus` verb:
//!   Export recorded Console sessions as redacted JSONL (one file per session).
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Export recorded Console sessions as redacted JSONL (one file per session).
pub fn Fn(
	Session: Option<String>,

	Out: Option<String>,

	Split: Option<u32>,

	Store: Option<String>,
) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Store = Store.unwrap_or_else(|| {
		LandRoot
			.join(Common::Profile::Layout::Build::StoreFile::Const)
			.display()
			.to_string()
	});

	let Path = std::path::Path::new(&Store);

	let Sessions: Vec<String> = match Session {
		Some(One) => vec![One],

		None => {
			M!(Store::Knowledge::Session::Read(Path) |> Default)
				.into_iter()
				.map(|Each| Each.ID)
				.collect()
		},
	};

	let Dir = match Out {
		Some(Path) => std::path::PathBuf::from(Path),

		None => LandRoot.join("Target").join("Sessions"),
	};

	if let Err(Why) = std::fs::create_dir_all(&Dir) {
		Hosted::BestEffort_Stderr!(
			"session directory {}: {Why}\n",
			Dir.display()
		);
	}

	match Split {
		Some(Units) => {
			let Text = ::Mine::Split::Fn(Path, Units, &Dir).map_err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Knowledge,
			)?;

			println!("{Text}");

			return Ok(());
		},

		None => {},
	}

	let mut Written = 0usize;

	for ID in Sessions {
		let Text = M!(Store::Knowledge::Turn::Export::Fn(Path, &ID) |> Default);

		if Text.is_empty() {
			continue;
		}

		let At = Dir.join(format!("{ID}.jsonl"));

		match Hosted::File::Writes::WriteChanged::Fn(&At, &Text) {
			Ok(_) => {
				let _ = Hosted::Scan::Cache::Invalidate_Any(&At);

				Written += 1;

				println!("corpus {} -> {}", ID, At.display());
			},

			Err(Why) => {
				eprintln!("not written {}: {Why}", At.display())
			},
		}
	}

	println!("corpus: {Written} session(s) exported");

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
