// Keep this a script file: a top-level import or export would break these declarations.
// Keep the module pattern first: TypeScript picks the first of these two matches.

declare module "*.module.css" {
  const styles: Readonly<Record<string, string>>;
  export default styles;
}

// Side-effect import only.
declare module "*.css" {}
