/** The part of Markdown the sessions write in, read into blocks. It makes no HTML. */

export type Inline =
  | { readonly kind: "text" | "strong" | "emphasis" | "code"; readonly text: string }
  | { readonly kind: "link"; readonly text: string; readonly address: string };

export type Block =
  | { readonly kind: "paragraph" | "heading" | "quote"; readonly text: string }
  | { readonly kind: "code"; readonly text: string }
  | {
      readonly kind: "list";
      readonly isOrdered: boolean;
      readonly start: number;
      readonly items: readonly string[];
    }
  | { readonly kind: "table"; readonly rows: readonly (readonly string[])[] };

const FENCE = /^\s*(`{3,}|~{3,})/;
const HEADING = /^#{1,6}\s+(.+)$/;
const QUOTE = /^>\s?/;
const ITEM = /^\s*(?:[-*+]|(\d+)[.)])\s+(.*)$/;
const TABLE_RULE = /^\s*\|?\s*:?-+:?\s*(\|\s*:?-+:?\s*)*\|?\s*$/;
const INLINE =
  /`([^`]+)`|\*\*(.+?)\*\*|\[([^\]]+)\]\((https?:\/\/[^\s)]+)\)|(?<![\w*])\*([^\s*](?:[^*]*[^\s*])?)\*(?![\w*])/g;

export function inlinesIn(text: string): readonly Inline[] {
  const found: Inline[] = [];
  let from = 0;
  for (const match of text.matchAll(INLINE)) {
    if (match.index > from) found.push({ kind: "text", text: text.slice(from, match.index) });
    const [whole, code, strong, link, address, emphasis] = match;
    if (code !== undefined) found.push({ kind: "code", text: code });
    else if (strong !== undefined) found.push({ kind: "strong", text: strong });
    else if (link !== undefined && address !== undefined) {
      found.push({ kind: "link", text: link, address });
    } else if (emphasis !== undefined) found.push({ kind: "emphasis", text: emphasis });
    from = match.index + whole.length;
  }
  if (from < text.length) found.push({ kind: "text", text: text.slice(from) });
  return found;
}

/** A row's cells. A bar inside code or after a backslash belongs to its cell. */
function cellsIn(line: string): readonly string[] {
  const inner = line
    .trim()
    .replace(/^\|/, "")
    .replace(/(?<!\\)\|$/, "");
  const cells = inner.match(/(?:\\\||`[^`]*`|[^|])+|(?<=\|)(?=\|)/g) ?? [];
  return cells.map((cell) => cell.replaceAll("\\|", "|").trim());
}

type Read = { readonly block: Block; readonly next: number };

function readCode(lines: readonly string[], from: number, fence: string): Read {
  let end = from + 1;
  while (end < lines.length && !lines[end]?.trim().startsWith(fence)) end += 1;
  return { block: { kind: "code", text: lines.slice(from + 1, end).join("\n") }, next: end + 1 };
}

function readTable(lines: readonly string[], from: number): Read {
  let end = from + 2;
  while (lines[end]?.includes("|")) end += 1;
  const rows = [lines[from] ?? "", ...lines.slice(from + 2, end)].map(cellsIn);
  return { block: { kind: "table", rows }, next: end };
}

function readList(lines: readonly string[], from: number): Read {
  const number = ITEM.exec(lines[from] ?? "")?.[1];
  const items: string[] = [];
  let end = from;
  for (; end < lines.length; end += 1) {
    const line = lines[end] ?? "";
    const item = ITEM.exec(line);
    // A nested item of the other kind stays in this list; one at the margin starts its own.
    if (item && (/^\s/.test(line) || (item[1] === undefined) === (number === undefined))) {
      items.push(item[2] ?? "");
    } else if (!item && /^\s+\S/.test(line) && !FENCE.test(line)) {
      items.push(`${items.pop() ?? ""} ${line.trim()}`);
    } else break;
  }
  const isOrdered = number !== undefined;
  return { block: { kind: "list", isOrdered, start: Number(number ?? 1), items }, next: end };
}

function startsBlock(lines: readonly string[], at: number): boolean {
  const line = lines[at] ?? "";
  if (!line.trim()) return true;
  return (
    FENCE.test(line) ||
    HEADING.test(line) ||
    QUOTE.test(line) ||
    ITEM.test(line) ||
    isTable(lines, at)
  );
}

function isTable(lines: readonly string[], at: number): boolean {
  return (
    (lines[at]?.includes("|") ?? false) &&
    (lines[at + 1]?.includes("|") ?? false) &&
    TABLE_RULE.test(lines[at + 1] ?? "")
  );
}

function readText(lines: readonly string[], from: number): Read {
  const heading = HEADING.exec(lines[from] ?? "")?.[1];
  if (heading !== undefined) return { block: { kind: "heading", text: heading }, next: from + 1 };
  const isQuote = QUOTE.test(lines[from] ?? "");
  let end = from + 1;
  while (end < lines.length && (isQuote ? QUOTE.test(lines[end] ?? "") : !startsBlock(lines, end)))
    end += 1;
  const text = lines
    .slice(from, end)
    .map((line) => (isQuote ? line.replace(QUOTE, "") : line))
    .join("\n");
  return { block: { kind: isQuote ? "quote" : "paragraph", text }, next: end };
}

function readBlock(lines: readonly string[], at: number): Read {
  const fence = FENCE.exec(lines[at] ?? "")?.[1];
  if (fence !== undefined) return readCode(lines, at, fence);
  if (isTable(lines, at)) return readTable(lines, at);
  if (ITEM.test(lines[at] ?? "")) return readList(lines, at);
  return readText(lines, at);
}

export function blocksIn(text: string): readonly Block[] {
  const lines = text.split("\n");
  const blocks: Block[] = [];
  let at = 0;
  while (at < lines.length) {
    if (!lines[at]?.trim()) {
      at += 1;
      continue;
    }
    const { block, next } = readBlock(lines, at);
    blocks.push(block);
    at = next;
  }
  return blocks;
}
