//! # StateAuthority::Model::Report::Summary::Measure: measure one Summary row as Containers

impl super::Struct::Struct {
	/// Domain rows measured in Containers (1 domain = 1 C).
	pub fn Measure(&self) -> Common::Notice::ContainerCount {
		Common::Notice::ContainerCount::New(self.Domains as u64)
	}
}
