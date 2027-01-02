//! # Test::Oracle::Config::Fixture: a module carrying every declaration kind, one same-file base, two external heritage names, a proxy binding, two imports and two export forms

/// A module carrying every declaration kind, one same-file base, two external
/// heritage names, a proxy binding, two imports and two export forms.
/// Deliberately unindented, so an assertion can name a byte offset.
pub(crate) const Const: &str = "\
import { Uri } from '../../base/common/uri.js';

import type { IDisposable } from '../../base/common/lifecycle.js';

export interface BaseShape {

dispose(): void;
}

export interface HoverShape extends BaseShape {

$provideHover(handle: number, resource: UriComponents, position: IPosition, \
                      context: languages.HoverContext<{ id: number }> | \
                      undefined, token: CancellationToken): \
                      Promise<HoverWithId | undefined>;

optional?: string;
}

export class Client extends BaseClient implements IDisposable {

channel: string;

constructor() {}

static create(): Client { return new Client(); }

stat(resource: string): Promise<number> { return this.channel.length; }
}

export enum FileType {

Unknown = 0,

File = 1,
}

export type Position = { line: number; character: number };

export const MainContext = {

Main: createProxyIdentifier<HoverShape>('Main'),
};

export { Uri };

export default Client;

";

use Oracle;
