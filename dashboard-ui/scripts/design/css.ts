/**
 * CSS transforms for the Claude Design bundle.
 *
 * Ported from `~/ws/shared/aster/scripts/build-design-cards.ts` so the PM
 * bundle's stylesheet is byte-comparable with the one the Aster Design System
 * project ships. Keep them in step: if aster's transform changes, this is a
 * copy that will not notice.
 */

/** Unwraps `@layer name { … }` and drops `@layer a, b;` statements. */
export function flattenLayers(css: string): string {
  let out = css.replace(/@layer\s+[\w.\-,\s]+;/g, "");
  for (;;) {
    const start = /@layer\s+[\w.\-]+\s*\{/.exec(out);
    if (!start) break;
    let depth = 0;
    let i = start.index + start[0].length - 1;
    for (; i < out.length; i += 1) {
      if (out[i] === "{") depth += 1;
      else if (out[i] === "}") {
        depth -= 1;
        if (depth === 0) break;
      }
    }
    const inner = out.slice(start.index + start[0].length, i);
    out = out.slice(0, start.index) + inner + out.slice(i + 1);
  }
  return out;
}

function splitArgs(input: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let current = "";
  for (const char of input) {
    if (char === "(") depth += 1;
    if (char === ")") depth -= 1;
    if (char === "," && depth === 0) {
      parts.push(current.trim());
      current = "";
      continue;
    }
    current += char;
  }
  if (current.trim()) parts.push(current.trim());
  return parts;
}

/** Collapses every light-dark() in a value down to one arm. */
function pickArm(value: string, arm: 0 | 1): string {
  let out = value;
  for (;;) {
    const start = out.indexOf("light-dark(");
    if (start === -1) return out;
    let depth = 0;
    let i = start + "light-dark".length;
    for (; i < out.length; i += 1) {
      if (out[i] === "(") depth += 1;
      else if (out[i] === ")") {
        depth -= 1;
        if (depth === 0) break;
      }
    }
    const args = splitArgs(out.slice(start + "light-dark(".length, i));
    out = out.slice(0, start) + (args[arm] ?? args[0] ?? "") + out.slice(i + 1);
  }
}

/**
 * Rewrites the token layer as explicit scopes.
 *
 * The package keeps light-dark() because it follows the OS with no JavaScript.
 * A preview card cannot rely on the host renderer supporting it, and a frame
 * has to pin one theme regardless of the reviewer's OS setting — which needs
 * .as-light and .as-dark to carry full declaration blocks rather than a
 * color-scheme flip.
 */
export function expandThemes(css: string): string {
  const source = css.replace(/\/\*[\s\S]*?\*\//g, "");
  const roots = [...source.matchAll(/:root\s*\{([^}]*)\}/g)];
  const declarations: string[] = [];
  for (const root of roots) {
    for (const decl of root[1].split(";")) {
      const trimmed = decl.trim();
      if (trimmed.startsWith("--")) declarations.push(trimmed);
    }
  }

  const block = (arm: 0 | 1) => declarations.map((d) => pickArm(d, arm)).join(";");
  const light = block(0);
  const dark = block(1);

  let out = source
    .replace(/:root\s*\{[^}]*\}/g, "")
    .replace(/:root\[data-theme="(light|dark)"\]\s*\{[^}]*\}/g, "")
    .replace(/\.as-(light|dark)\s*\{[^}]*\}/g, "");

  out =
    `:where(:root){color-scheme:light dark;${light}}\n` +
    `@media (prefers-color-scheme: dark){:where(:root):not([data-theme="light"]){${dark}}}\n` +
    `:where(:root[data-theme="light"]){color-scheme:light;${light}}\n` +
    `:where(:root[data-theme="dark"]){color-scheme:dark;${dark}}\n` +
    out +
    `\n.as-light{color-scheme:light;${light}}\n.as-dark{color-scheme:dark;${dark}}\n`;

  return out.replace(/[^;{}]*light-dark\([^;]*;/g, (decl) => pickArm(decl, 0));
}

export const escapeHtml = (v: string) =>
  v.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");

/** Strips the markup @dsCard attribute values cannot carry. */
export const escapeAttr = (v: string) => v.replace(/"/g, "'").replace(/--/g, "·");
