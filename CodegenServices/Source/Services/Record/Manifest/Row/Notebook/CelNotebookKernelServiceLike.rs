//! # CodegenServices::Services::Record::Manifest::Row::Notebook::CelNotebookKernelServiceLike: the authored `CelNotebookKernelServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelNotebookKernelServiceLike` interface
//!   row verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelNotebookKernelServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelNotebookKernelServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/**\n * Minimal `INotebookKernelService` shape: kernel registration, matching,\n * selection and affinity. `onDidChangeSelectedNotebooks` fires with\n * `{ notebook, oldKernel, newKernel }` and is forwarded to Cocoon's\n * `ExtHostNotebookKernels$acceptNotebookAssociation`.\n */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/contrib/notebook/common/notebookKernelService.ts#INotebookKernelService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/contrib/notebook/common/notebookKernelService.ts".to_string(),
			Line:Some(113),
			SourceSHA256:"e00c822f2bae6e9a88c247a47bf889197ec3df3af11c84f1766993e4e0b79846".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\tregisterKernel?: (Kernel: CelNotebookKernelLike) => {\n\t\tdispose?: () => void;\n\t};".to_string(),

				FactMember:Some("registerKernel".to_string()),
			},

			Member {
				TS:"\tgetMatchingKernel?: (Notebook: unknown) => {\n\t\tall?: CelNotebookKernelLike[];\n\n\t\tselected?: CelNotebookKernelLike;\n\n\t\tsuggestions?: CelNotebookKernelLike[];\n\n\t\thidden?: CelNotebookKernelLike[];\n\t};".to_string(),

				FactMember:Some("getMatchingKernel".to_string()),
			},

			Member {
				TS:"\tselectKernelForNotebook?: (\n\t\tKernel: CelNotebookKernelLike | undefined,\n\n\t\tNotebook: unknown,\n\t) => void;".to_string(),

				FactMember:Some("selectKernelForNotebook".to_string()),
			},

			Member {
				TS:"\tpreselectKernelForNotebook?: (\n\t\tKernel: CelNotebookKernelLike,\n\n\t\tNotebook: unknown,\n\t) => void;".to_string(),

				FactMember:Some("preselectKernelForNotebook".to_string()),
			},

			Member {
				TS:"\tupdateKernelNotebookAffinity?: (\n\t\tKernel: CelNotebookKernelLike,\n\n\t\tNotebook: unknown,\n\n\t\tPreference: number | undefined,\n\t) => void;".to_string(),

				FactMember:Some("updateKernelNotebookAffinity".to_string()),
			},

			Member {
				TS:"\tonDidChangeSelectedNotebooks?: (\n\t\tListener: (Event: {\n\t\t\tnotebook?: unknown;\n\n\t\t\toldKernel?: string;\n\n\t\t\tnewKernel?: string;\n\t\t}) => void,\n\t) => unknown;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tonDidAddKernel?: (\n\t\tListener: (Kernel: CelNotebookKernelLike) => void,\n\t) => unknown;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tonDidRemoveKernel?: (\n\t\tListener: (Kernel: CelNotebookKernelLike) => void,\n\t) => unknown;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tnotifyVariablesChange?: (NotebookUri: unknown) => void;".to_string(),

				FactMember:Some("notifyVariablesChange".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
