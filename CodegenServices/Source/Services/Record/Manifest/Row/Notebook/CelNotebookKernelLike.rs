//! # CodegenServices::Services::Record::Manifest::Row::Notebook::CelNotebookKernelLike: the authored `CelNotebookKernelLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelNotebookKernelLike` interface row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelNotebookKernelLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelNotebookKernelLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/**\n * Minimal `INotebookKernel` shape: one registered kernel controller. Sky\n * registers it with `INotebookKernelService.registerKernel` from the live\n * notebook kernel state; the workbench calls\n * `executeNotebookCellsRequest`/`cancelNotebookCellExecution` when a cell run\n * or cancellation is requested.\n */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/contrib/notebook/common/notebookKernelService.ts#INotebookKernel".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/contrib/notebook/common/notebookKernelService.ts".to_string(),
			Line:Some(52),
			SourceSHA256:"e00c822f2bae6e9a88c247a47bf889197ec3df3af11c84f1766993e4e0b79846".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\tid: string;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tviewType: string;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\textension?: unknown;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\timplementsInterrupt?: boolean;".to_string(),

				FactMember:Some("implementsInterrupt".to_string()),
			},

			Member {
				TS:"\tlabel: string;".to_string(),

				FactMember:Some("label".to_string()),
			},

			Member {
				TS:"\tdescription?: string;".to_string(),

				FactMember:Some("description".to_string()),
			},

			Member {
				TS:"\tdetail?: string;".to_string(),

				FactMember:Some("detail".to_string()),
			},

			Member {
				TS:"\tsupportedLanguages: string[];".to_string(),

				FactMember:Some("supportedLanguages".to_string()),
			},

			Member {
				TS:"\timplementsExecutionOrder?: boolean;".to_string(),

				FactMember:Some("implementsExecutionOrder".to_string()),
			},

			Member {
				TS:"\thasVariableProvider?: boolean;".to_string(),

				FactMember:Some("hasVariableProvider".to_string()),
			},

			Member {
				TS:"\tlocalResourceRoot?: unknown;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tpreloadUris?: unknown[];".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tpreloadProvides?: string[];".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tonDidChange?: (\n\t\tListener: (Event: Record<string, boolean | undefined>) => void,\n\t) => unknown;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\texecuteNotebookCellsRequest?: (\n\t\tUri: unknown,\n\n\t\tCellHandles: number[],\n\t) => Promise<void>;".to_string(),

				FactMember:Some("executeNotebookCellsRequest".to_string()),
			},

			Member {
				TS:"\tcancelNotebookCellExecution?: (\n\t\tUri: unknown,\n\n\t\tCellHandles: number[],\n\t) => Promise<void>;".to_string(),

				FactMember:Some("cancelNotebookCellExecution".to_string()),
			},

			Member {
				TS:"\tprovideVariables?: (\n\t\tNotebookUri: unknown,\n\n\t\tParentId: unknown,\n\n\t\tKind: string,\n\n\t\tStart: number,\n\n\t\tToken: unknown,\n\t) => unknown;".to_string(),

				FactMember:Some("provideVariables".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
