//! # ServiceGraph::Resolver: resolve a decorator symbol through imports and aliases
//!
//! ## Contract
//!
//! - `Struct::ResolveIn(Module, Symbol) -> Option<Service>`: follow the
//!   module's named imports (relative `.js` -> `.ts` targets), cross-module
//!   `refineServiceDecorator` aliases, local refined aliases, and a unique
//!   global symbol match, returning the matching service fact row or `None`.
//! - `MUST` bound recursive alias following at depth 4.
//!
//! ## Limits
//!
//! - Re-exported or computed decorators are invisible; only relative imports
//!   are followed.

/// A decorator resolver over parsed module maps.
pub struct Struct<'a> {

	pub ByModule: &'a std::collections::BTreeMap<
		String,

		Vec<crate::ServiceGraph::Model::Service>,

	>,

	pub BySymbol: &'a std::collections::BTreeMap<
		String,

		Vec<crate::ServiceGraph::Model::Service>,

	>,

	pub ImportsByModule: &'a std::collections::BTreeMap<
		String,

		std::collections::BTreeMap<
			String,

			crate::ServiceGraph::Model::ImportBinding,

		>,

	>,

	pub RefinedByModule: &'a std::collections::BTreeMap<
		String,

		std::collections::BTreeMap<String, String>,

	>,

	pub VsRoot:&'a str,
}

impl<'a> Struct<'a> {

	/// Resolve `Symbol` as referenced from `Module`.
	pub fn ResolveIn(
		&self,

		Module:&str,

		Symbol:&str,
	) -> Option<crate::ServiceGraph::Model::Service> {
		self.ResolveAt(Module, Symbol, 0)
	}

	fn ResolveAt(
		&self,

		Module:&str,

		Symbol:&str,

		Depth:u8,
	) -> Option<crate::ServiceGraph::Model::Service> {
		if Depth > 4 {
			return None;
		}

		if let Some(Imports) = self.ImportsByModule.get(Module) {
			if let Some(Imported) = Imports.get(Symbol) {
				if Imported.from.starts_with('.') {
					let Target =
						ResolveTarget(self.VsRoot, Module, &Imported.from);

					if let Some(Refined) = self
						.RefinedByModule
						.get(&Target)
						.and_then(|Each| Each.get(&Imported.imported))

					{
						if let Some(Hit) =
							self.ResolveAt(&Target, Refined, Depth + 1)

						{
							return Some(Hit);
						}
					}

					if let Some(Candidates) = self.ByModule.get(&Target) {
						if let Some(Hit) = Candidates
							.iter()
							.find(|Each| Each.Symbol == Imported.imported)
							.or_else(|| Candidates.first())

						{
							return Some(Hit.clone());
						}
					}
				}
			}
		}

		if let Some(Local) =
			self.RefinedByModule.get(Module).and_then(|Each| Each.get(Symbol))

		{
			return self.ResolveAt(Module, Local, Depth + 1);
		}

		if let Some(Candidates) = self.BySymbol.get(Symbol) {
			if Candidates.len() == 1 {
				return Some(Candidates[0].clone());
			}
		}

		None
	}
}

/// Lexically resolve `From` relative to `Module` under `VsRoot`, `.js` ->
/// `.ts`.
fn ResolveTarget(VsRoot:&str, Module:&str, From:&str) -> String {

	let _ = VsRoot;

	let Base = std::path::Path::new(Module)
		.parent()
		.unwrap_or_else(|| std::path::Path::new(""))
		.join(From);

	let mut Parts:Vec<String> = Vec::new();

	for Component in Base.components() {
		match Component {
			std::path::Component::CurDir => {},

			std::path::Component::ParentDir => {
				Parts.pop();
			},

			std::path::Component::Normal(Part) => {
				Parts.push(Part.to_string_lossy().to_string());
			},

			_ => {},
		}
	}

	let mut Normalized = Parts.join("/");

	if Normalized.ends_with(".js") {
		let Length = Normalized.len();

		Normalized.truncate(Length - 3);

		Normalized.push_str(".ts");
	}

	Normalized
}
