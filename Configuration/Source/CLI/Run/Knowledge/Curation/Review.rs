//! # CLI::Run::Knowledge::Curation::Review: Print the review worklist: proposed candidates and unclaimed mined motifs.
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Type<()>`: the `Review` verb: Print the review worklist:
//!   proposed candidates and unclaimed mined motifs.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Print the review worklist: proposed candidates and unclaimed mined motifs.
pub fn Fn(Store:Option<String>) -> ErrorResultType<()> {

	let LandRoot = Root::Fn::Fn()?;

	let Store = Store.unwrap_or_else(|| {
		LandRoot
			.join(Common::Profile::Layout::Build::StoreFile::Const)
			.display()
			.to_string()
	});

	let Path = std::path::Path::new(&Store);

	let Candidates = M!(Store::Knowledge::Candidate::Read(Path) |> Default);

	let Proposed:Vec<_> =
		Candidates.iter().filter(|Each| Each.Status == "Proposed").collect();

	println!(
		"review: {} proposed, {} admitted candidate(s)",

		Proposed.len(),

		Candidates.iter().filter(|Each| Each.Status == "Admitted").count()
	);

	for Each in &Proposed {
		println!(
			"  {:<28} kind={:<8} score={} subject={} gate={}",

			Each.ID, Each.Kind, Each.Score, Each.Subject, Each.Gate
		);
	}

	let Mined = M!(Store::Knowledge::Mined::Read(Path) |> Default);

	let mut Open = ::Mine::Unclaimed::Fn(&Mined);

	Open.truncate(10);

	println!("review: {} unclaimed mined motif(s), top:", Open.len());

	for Each in &Open {
		println!(
			"  {:<32} count={} modules={} sample={}",

			Each.Motif, Each.Count, Each.Modules, Each.Sample
		);
	}

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;

use ::Runtime::Root;
