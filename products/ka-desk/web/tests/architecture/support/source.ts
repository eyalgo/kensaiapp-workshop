/** What the architecture checks read: every TypeScript file of `web/src/`, as text, keyed by its path under `src/`. */

const raw = import.meta.glob<string>("../../../src/**/*.ts", {
  query: "?raw",
  import: "default",
  eager: true,
});

const manifests = import.meta.glob<string>("../../../package.json", {
  query: "?raw",
  import: "default",
  eager: true,
});

const SRC_PREFIX = "../../../src/";

/** The text of a source file with its comments taken out, so a word in a comment is not a use. */
function withoutComments(text: string): string {
  return text.replace(/\/\*[\s\S]*?\*\//g, "").replace(/(^|[^:"'\w])\/\/.*$/gm, "$1");
}

/** Every file under `web/src/`, path (from `src/`) to its text without comments. */
export const sources: Readonly<Record<string, string>> = Object.fromEntries(
  Object.entries(raw).map(([path, text]) => [path.slice(SRC_PREFIX.length), withoutComments(text)]),
);

/** The paths of the files at or under a folder of `web/src/`, e.g. `view/`. */
export function filesUnder(folder: string): string[] {
  return Object.keys(sources).filter((path) => path.startsWith(folder));
}

/** One import, export-from or dynamic import of a source file. */
export type Import = {
  /** Where it points: a path under `src/` for a relative one, else the package named. */
  target: string;
  /** Written `import type` or `export type`, so it is erased and carries no code. */
  typeOnly: boolean;
};

const IMPORT_FORMS = [
  /\b(import|export)\s+(type\s+)?[^;'"]*?\sfrom\s*["']([^"']+)["']/g,
  /\bimport\s+["']([^"']+)["']/g,
  /\bimport\(\s*["']([^"']+)["']\s*\)/g,
];

/** The path a relative specifier means, from `src/`, with its extension left off. */
function resolveRelative(fromFile: string, specifier: string): string {
  const parts = fromFile.split("/").slice(0, -1);
  for (const part of specifier.split("/")) {
    if (part === "..") parts.pop();
    else if (part !== ".") parts.push(part);
  }
  return parts.join("/").replace(/\.ts$/, "");
}

function targetOf(fromFile: string, specifier: string): string {
  return specifier.startsWith(".") ? resolveRelative(fromFile, specifier) : specifier;
}

/** Every import of one file under `src/`. */
export function importsOf(file: string): Import[] {
  const text = sources[file] ?? "";
  const found: Import[] = [];
  for (const [index, form] of IMPORT_FORMS.entries()) {
    for (const match of text.matchAll(form)) {
      const specifier = (index === 0 ? match[3] : match[1]) ?? "";
      found.push({
        target: targetOf(file, specifier),
        typeOnly: index === 0 && match[2] !== undefined,
      });
    }
  }
  return found;
}

/** `package.json`'s dependency names, runtime and development. */
export function dependencyNames(): string[] {
  const [text] = Object.values(manifests);
  const manifest = JSON.parse(text ?? "{}") as Record<string, Record<string, string> | undefined>;
  return [
    ...Object.keys(manifest.dependencies ?? {}),
    ...Object.keys(manifest.devDependencies ?? {}),
  ];
}
