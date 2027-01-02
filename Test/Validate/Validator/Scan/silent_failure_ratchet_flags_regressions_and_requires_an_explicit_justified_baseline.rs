//! # Test::Validate::Validator::Scan::silent_failure_ratchet_flags_regressions_and_requires_an_explicit_justified_baseline: Silent failure ratchet flags regressions and requires an explicit justified baseline.

/// Silent failure ratchet flags regressions and requires an explicit justified baseline.
#[test]
fn silent_failure_ratchet_flags_regressions_and_requires_an_explicit_justified_baseline()

 {

	use Check::Silent_Failure::{Baseline_Relative, Run};

	let Fixture = Scratch("silent-failure");

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Sample.ts",

		"try { Run(); } catch {}\n",
	);

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	assert!(Run(&Options).Counts().Error > 0, "a missing baseline must fail");

	let Update = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),

		Update_Baseline:true,
		..Options::ValidateModelOptionsRow::default()
	};

	let _ = Run(&Update);

	assert!(Fixture.join(Baseline_Relative).is_file());

	let Seeded = Run(&Options);

	assert_eq!(Seeded.Counts().Error, 0, "{:?}", Seeded.Results);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Sample.ts",

		"try { Run(); } catch {}\ntry { Run(); } catch {}\n",
	);

	assert!(Run(&Options).Counts().Error > 0, "new silent debt must fail");

	let _ = std::fs::remove_dir_all(&Fixture);
}

use ::ValidateModel::Options;
use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
