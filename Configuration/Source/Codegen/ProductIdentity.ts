// Single source of truth: Element/Sky/Public/product.json
//
// Every TypeScript consumer imports these constants instead of
// hardcoding identity strings. Build-time consumer:
//   - Wind's ResolveConfiguration.ts (runtime fetch from /product.json)
//   - Output plugins that need to reference product identity
//   - Cocoon's extension host init data
//

__CONSTANTS__;
