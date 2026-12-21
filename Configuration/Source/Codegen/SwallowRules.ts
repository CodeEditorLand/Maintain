export type SwallowAction = "SWALLOW" | "PASSTHROUGH" | "DISCARD";

export interface SwallowRule {

	pattern: string;

	action: SwallowAction;

	redirectTo: string;
}

export const Rules = __RULES__;
