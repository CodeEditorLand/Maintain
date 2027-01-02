//! # Regenerate::Tests: static invariants for the ordered post-hold pipeline

#[test]
fn Pipeline_Order_Is_Fixed() {
	let All = Stage::All();

	assert!(!All.is_empty(), "regenerate stages are declared");

	let mut Labels = bbtree::unsync::BBTreeSet::new();

	for (Index, Each) in All.iter().enumerate() {
		assert_eq!(
			Each.Order() as usize,
			Index + 1,
			"stage order is contiguous"
		);

		assert!(
			Labels.insert(Each.Label()),
			"duplicate stage label {}",
			Each.Label()
		);
	}
}

#[test]
fn Every_Stage_Declares_Exact_Commands_And_Expected_States() {
	let mut Commands = bbtree::unsync::BBTreeSet::new();

	for Each in Stage::All() {
		assert!(!Each.Owner().is_empty());

		assert!(!Each.Command().is_empty());

		assert!(!Each.Green().is_empty());

		assert!(!Each.Red().is_empty());

		assert!(
			Commands.insert(Each.Command()),
			"duplicate regenerate command {}",
			Each.Command()
		);
	}
}

#[test]
fn Pre_Gate_Settle_Compacts_The_Knowledge_Store_Between_Derivations_And_Gate() {
	let Ordered = crate::Build::Pipeline::Graph::Plan::Fn(
		std::path::Path::new("."),
		crate::Build::Pipeline::Selection::Enum::Regenerate,
	)
	.expect("regenerate plan");

	let At = |Node: crate::Build::Pipeline::Stage::Enum| {
		Ordered.iter().position(|Each| *Each == Node).expect("stage selected")
	};

	assert!(
		At(Stage::MaintainDerivations.Pipeline_Stage())
			< At(crate::Build::Pipeline::Stage::Enum::StoreCompact)
	);

	assert!(
		At(crate::Build::Pipeline::Stage::Enum::StoreCompact)
			< At(Stage::MaintainGate.Pipeline_Stage())
	);
}

#[test]
fn Regenerate_Stages_Project_The_Shared_Dag_Metadata() {
	for Each in Stage::All() {
		assert_eq!(Each.Label(), Each.Pipeline_Stage().Label());

		assert_eq!(Each.Owner(), Each.Pipeline_Stage().Owner());

		assert_eq!(Each.Command(), Each.Pipeline_Stage().Command());

		assert_eq!(Each.Green(), Each.Pipeline_Stage().Green());

		assert_eq!(Each.Red(), Each.Pipeline_Stage().Red());

		assert!(!Each.Stages().is_empty());

		for Node in Each.Stages() {
			assert_eq!(Stage::For_Pipeline_Stage(*Node), Some(Each));
		}
	}
}

#[test]
fn Regenerate_Stage_Table_Has_No_Unassigned_Dag_Node() {
	assert_eq!(Stage::All().len(), 5);

	assert_eq!(
		Stage::For_Pipeline_Stage(
			crate::Build::Pipeline::Stage::Enum::RegistryProjectionPublish,
		),
		None,
		"the build-only registry projection stage is not a regenerate CLI group"
	);

	for (Index, Each) in Stage::All().iter().enumerate() {
		assert_eq!(Each.Order() as usize, Index + 1);

		assert!(
			Each.Stages().contains(&Each.Pipeline_Stage()),
			"{:?} lists its representative DAG stage",
			Each
		);

		for Node in Each.Stages() {
			assert_eq!(
				Stage::For_Pipeline_Stage(*Node),
				Some(*Each),
				"{:?} maps back from {}",
				Each,
				Node.ID()
			);
		}
	}
}

use super::Stage::RegenerateStageEnum as Stage;
