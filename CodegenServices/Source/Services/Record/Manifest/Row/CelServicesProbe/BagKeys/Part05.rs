//! # CodegenServices::Services::Record::Manifest::Row::CelServicesProbe::BagKeys::Part05: authored `CelServicesProbe` bag keys 69-85 of 136
//!
//! ## Contract
//!
//! - `Fn() -> Vec<BagKey>`: these authored `Services.d.ts` bag keys verbatim in
//!   authored order; `All::Fn` concatenates the parts in order.
//!
//! ## Limits
//!
//! - Data only; `Bag::Fn` owns the row and `Check::Validate::Fn` resolves the
//!   fact references.

pub(crate) fn Fn() -> Vec<BagKey> {
	vec![
			BagKey {
				Name:"TextFileService".to_string(),

				TS:"\t/** `ITextFileService` canonical key; Sky's save/saveAs handlers look it up first. */\n\tTextFileService?: CelTextFileServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"textFileService".to_string(),
					Symbol:"ITextFileService".to_string(),
					Module:"vs/workbench/services/textfile/common/textfiles.ts".to_string(),
					Line:Some(23),
					SourceSHA256:"9c23fbd414a2666f742ee0c6706627eae46145065bce197e973646bd967fd0fc".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"textFileService".to_string(),

				TS:"\t/** Lowercase alias of `TextFileService`. */\n\ttextFileService?: CelTextFileServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"textFileService".to_string(),
					Symbol:"ITextFileService".to_string(),
					Module:"vs/workbench/services/textfile/common/textfiles.ts".to_string(),
					Line:Some(23),
					SourceSHA256:"9c23fbd414a2666f742ee0c6706627eae46145065bce197e973646bd967fd0fc".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"CodeEditor".to_string(),

				TS:"\tCodeEditor?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"codeEditorService".to_string(),
					Symbol:"ICodeEditorService".to_string(),
					Module:"vs/editor/browser/services/codeEditorService.ts".to_string(),
					Line:Some(15),
					SourceSHA256:"083b1f50817962fbe2ed5323a13365513ebec0709ae002dafefaa044bbf5ba0a".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"CodeEditorService".to_string(),

				TS:"\tCodeEditorService?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"codeEditorService".to_string(),
					Symbol:"ICodeEditorService".to_string(),
					Module:"vs/editor/browser/services/codeEditorService.ts".to_string(),
					Line:Some(15),
					SourceSHA256:"083b1f50817962fbe2ed5323a13365513ebec0709ae002dafefaa044bbf5ba0a".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Tasks".to_string(),

				TS:"\tTasks?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"taskService".to_string(),
					Symbol:"ITaskService".to_string(),
					Module:"vs/workbench/contrib/tasks/common/taskService.ts".to_string(),
					Line:Some(28),
					SourceSHA256:"04ae32d0ae5dfa61cffbfa88cac3a677706f50e0775dfd8ace7d130c000d16da".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"TaskService".to_string(),

				TS:"\tTaskService?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"taskService".to_string(),
					Symbol:"ITaskService".to_string(),
					Module:"vs/workbench/contrib/tasks/common/taskService.ts".to_string(),
					Line:Some(28),
					SourceSHA256:"04ae32d0ae5dfa61cffbfa88cac3a677706f50e0775dfd8ace7d130c000d16da".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Debug".to_string(),

				TS:"\tDebug?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"debugService".to_string(),
					Symbol:"IDebugService".to_string(),
					Module:"vs/workbench/contrib/debug/common/debug.ts".to_string(),
					Line:Some(1170),
					SourceSHA256:"bcf3cd267e71709056b84366cd3b6920398180ff540a1451d46b67220fa6acf2".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"CustomEditor".to_string(),

				TS:"\tCustomEditor?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"customEditorService".to_string(),
					Symbol:"ICustomEditorService".to_string(),
					Module:"vs/workbench/contrib/customEditor/common/customEditor.ts".to_string(),
					Line:Some(19),
					SourceSHA256:"4027d43194b222e4b42b3bddfca61acb5390c8fb4f913903f6a3f9efcd3f83af".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"WebviewPanels".to_string(),

				TS:"\tWebviewPanels?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"webviewEditorService".to_string(),
					Symbol:"IWebviewWorkbenchService".to_string(),
					Module:"vs/workbench/contrib/webviewPanel/browser/webviewWorkbenchService.ts".to_string(),
					Line:Some(29),
					SourceSHA256:"83a46fc766d214d3c928102546d09909de93c9c434fe843aec218cd77063410c".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"WebviewViews".to_string(),

				TS:"\tWebviewViews?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"webviewViewService".to_string(),
					Symbol:"IWebviewViewService".to_string(),
					Module:"vs/workbench/contrib/webviewView/browser/webviewViewService.ts".to_string(),
					Line:Some(72),
					SourceSHA256:"764515c2174a9896214b0f7501ce70b186ab3dda9e07a2c59148ee65bb99d782".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Webview".to_string(),

				TS:"\t/** `IWebviewService`: creates the webview elements Sky mounts in editor inset view zones. */\n\tWebview?: CelWebviewServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"webviewService".to_string(),
					Symbol:"IWebviewService".to_string(),
					Module:"vs/workbench/contrib/webview/browser/webview.ts".to_string(),
					Line:Some(38),
					SourceSHA256:"d79f1f374c066e72df1689464506868e3ea7c1485cabf77d344cf89f7e16ea23".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"WebviewService".to_string(),

				TS:"\tWebviewService?: CelWebviewServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"webviewService".to_string(),
					Symbol:"IWebviewService".to_string(),
					Module:"vs/workbench/contrib/webview/browser/webview.ts".to_string(),
					Line:Some(38),
					SourceSHA256:"d79f1f374c066e72df1689464506868e3ea7c1485cabf77d344cf89f7e16ea23".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Comment".to_string(),

				TS:"\t/** `ICommentService`: registers bridge controllers and paints mirrored threads in the Comments viewlet. */\n\tComment?: CelCommentServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"commentService".to_string(),
					Symbol:"ICommentService".to_string(),
					Module:"vs/workbench/contrib/comments/browser/commentService.ts".to_string(),
					Line:Some(28),
					SourceSHA256:"29ad7c0ed2027f8c0b7d6941f015c6d30819e03f8102fa7ae10cbcc4dc610323".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"CommentService".to_string(),

				TS:"\tCommentService?: CelCommentServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"commentService".to_string(),
					Symbol:"ICommentService".to_string(),
					Module:"vs/workbench/contrib/comments/browser/commentService.ts".to_string(),
					Line:Some(28),
					SourceSHA256:"29ad7c0ed2027f8c0b7d6941f015c6d30819e03f8102fa7ae10cbcc4dc610323".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"ChatAgent".to_string(),

				TS:"\tChatAgent?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"chatAgentService".to_string(),
					Symbol:"IChatAgentService".to_string(),
					Module:"vs/workbench/contrib/chat/common/participants/chatAgents.ts".to_string(),
					Line:Some(228),
					SourceSHA256:"001683d139455b29a84c842399bf621422e053247071074e590734f9fd9b2726".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"ChatAgentService".to_string(),

				TS:"\tChatAgentService?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"chatAgentService".to_string(),
					Symbol:"IChatAgentService".to_string(),
					Module:"vs/workbench/contrib/chat/common/participants/chatAgents.ts".to_string(),
					Line:Some(228),
					SourceSHA256:"001683d139455b29a84c842399bf621422e053247071074e590734f9fd9b2726".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Chat".to_string(),

				TS:"\tChat?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"IChatService".to_string(),
					Symbol:"IChatService".to_string(),
					Module:"vs/workbench/contrib/chat/common/chatService/chatService.ts".to_string(),
					Line:Some(2292),
					SourceSHA256:"5fb385bea8655cfb94e002818a84f607f23e001da264a787138e453af0b75e70".to_string(),
				}),

				FactMember:None,
			},
	]
}

use crate::Services::Record::{
	BagKey::RecordBagKey as BagKey,
	FactRef::RecordFactRef as FactRef,
};
