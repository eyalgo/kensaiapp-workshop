import { make } from "./element";
import { type Block, blocksIn, type Inline, inlinesIn } from "./markdown";

const INLINE_TAGS = { strong: "strong", emphasis: "em" } as const;

function drawInline(inline: Inline): Node {
  if (inline.kind === "text") return document.createTextNode(inline.text);
  if (inline.kind === "code") return make("code", "", inline.text);
  const inner = drawInlines(inline.text);
  if (inline.kind !== "link") return make(INLINE_TAGS[inline.kind], "", ...inner);
  const link = make("a", "", ...inner);
  link.href = inline.address;
  link.target = "_blank";
  link.rel = "noreferrer";
  return link;
}

function drawInlines(text: string): readonly Node[] {
  return inlinesIn(text).map(drawInline);
}

function drawTable(rows: readonly (readonly string[])[]): HTMLElement {
  const drawn = rows.map((cells, index) => {
    const tag = index === 0 ? "th" : "td";
    return make("tr", "", ...cells.map((cell) => make(tag, "", ...drawInlines(cell))));
  });
  return make("div", "table", make("table", "", ...drawn));
}

function drawList(block: Extract<Block, { kind: "list" }>): HTMLElement {
  const items = block.items.map((item) => make("li", "", ...drawInlines(item)));
  if (!block.isOrdered) return make("ul", "", ...items);
  const list = make("ol", "", ...items);
  list.start = block.start;
  return list;
}

function drawBlock(block: Block): HTMLElement {
  switch (block.kind) {
    case "paragraph":
      return make("p", "", ...drawInlines(block.text));
    case "heading":
      return make("h3", "", ...drawInlines(block.text));
    case "quote":
      return make("blockquote", "", ...drawInlines(block.text));
    case "code":
      return make("pre", "", make("code", "", block.text));
    case "list":
      return drawList(block);
    case "table":
      return drawTable(block.rows);
  }
}

/** A session's words, drawn from its Markdown. */
export function drawWords(text: string): HTMLElement {
  return make("div", "words", ...blocksIn(text).map(drawBlock));
}
