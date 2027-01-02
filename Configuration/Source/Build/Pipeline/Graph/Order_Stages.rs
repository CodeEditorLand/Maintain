//! # Build::Pipeline::Graph::Order_Stages: Deterministic topological order of
//! the selected stages; declaration order is the tie-break and an unselected
//! dependency is ignored. Delegates the ordering primitive to
//! `Build::Order::Topological_Order` (the build-ordering owner); this owner
//! keeps the semantic `Stage` set and declared dependencies.

/// Deterministic topological order of the selected stages; declaration order
/// is the tie-break and an unselected dependency is ignored. Delegates the
/// ordering primitive to `Build::Order::Topological_Order` (the build-ordering
/// owner); this owner keeps the semantic `Stage` set and declared dependencies.
pub fn Fn(Selected: &[Stage]) -> Result<Vec<Stage>, String> {
	let mut Set: Vec<Stage> = Vec::new();

	for Node in Selected {
		if !Set.contains(Node) {
			Set.push(*Node);
		}
	}

	let Position = |Node: Stage| -> usize {
		All_Stages.iter().position(|Each| *Each == Node).unwrap_or(usize::MAX)
	};

	let Priority: Vec<usize> = Set.iter().map(|Each| Position(*Each)).collect();

	let Predecessors: Vec<Vec<usize>> = (0..Set.len())
		.map(|To_Index| {
			Set[To_Index]
				.Dependencies()
				.iter()
				.filter_map(|Dep| Set.iter().position(|Each| Each == Dep))
				.filter(|From_Index| *From_Index != To_Index)
				.collect()
		})
		.collect();

	let (Ordered_Indices, Cyclic_Indices) =
		crate::Build::Order::Topological_Order(&Predecessors, &Priority);

	if !Cyclic_Indices.is_empty() {
		let Cyclic: Vec<String> = Cyclic_Indices
			.iter()
			.map(|Index| Set[*Index].ID().to_string())
			.collect();

		return Err(format!(
			"build pipeline: stage dependency cycle among {}",
			Cyclic.join(", ")
		));
	}

	Ok(Ordered_Indices.into_iter().map(|Index| Set[Index]).collect())
}

use crate::Build::Pipeline::{
	Stage::{
		All_Stages::Const as All_Stages,
		Enum as Stage,
	},
};
