//! # Provenance::Check::Model::Coverage::Measure: container single-unit measurement of ledger coverage

impl super::Coverage {
	/// Container single-unit measurement of ledger coverage: covered rows over
	/// all classified rows.
	pub fn Measure(&self) -> ContainerMeasure {
		let Covered = self.Certificate + self.Gate + self.Directive;

		let Total = Covered + ContainerCount::New(self.Uncovered.len() as u64);

		ContainerMeasure {
			Count: Total,

			Coverage: ContainerRatio::Coverage(Covered, Total),

			Fulfillment: ContainerRatio::Fulfillment(Covered, Total),
			..ContainerMeasure::default()
		}
	}
}

use Common::Notice::{ContainerCount, ContainerMeasure, ContainerRatio};
