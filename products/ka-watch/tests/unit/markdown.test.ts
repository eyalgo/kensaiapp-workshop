import { expect, test } from "vitest";
import { blocksIn, inlinesIn } from "../../src/page/markdown";
import { piecesOf } from "../../src/page/entries";
import { ageWords } from "../../src/page/state-words";

test("blocks are told apart with no blank line between them", () => {
  const text = "# Now\nTwo things:\n1. one\n   more\n2. two\n```sh\n# not a heading\n```\n> said";
  expect(blocksIn(text)).toEqual([
    { kind: "heading", text: "Now" },
    { kind: "paragraph", text: "Two things:" },
    { kind: "list", isOrdered: true, start: 1, items: ["one more", "two"] },
    { kind: "code", text: "# not a heading" },
    { kind: "quote", text: "said" },
  ]);
});

test("a table keeps its empty cells and the bars inside code", () => {
  expect(blocksIn("| a | b | c |\n|---|---|---|\n| `x|y` |  | z |\nafter")).toEqual([
    {
      kind: "table",
      rows: [
        ["a", "b", "c"],
        ["`x|y`", "", "z"],
      ],
    },
    { kind: "paragraph", text: "after" },
  ]);
});

test("a fence never closed runs to the end", () => {
  expect(blocksIn("```\nopen")).toEqual([{ kind: "code", text: "open" }]);
});

test("only a web address becomes a link", () => {
  expect(inlinesIn("[ok](https://a.b/c) [no](javascript:x)")).toEqual([
    { kind: "link", text: "ok", address: "https://a.b/c" },
    { kind: "text", text: " [no](javascript:x)" },
  ]);
});

test("names and globs with underscores and stars stay as written", () => {
  expect(inlinesIn("read_walk_states and 2 * 3 * 4")).toEqual([
    { kind: "text", text: "read_walk_states and 2 * 3 * 4" },
  ]);
});

test("steps with nothing said between them are one piece", () => {
  const step = (id: string) => ({ kind: "step", id, at: "", label: "Bash", detail: "" }) as const;
  const words = { kind: "said", id: "w", at: "", text: "hi" } as const;
  expect(piecesOf([step("1"), step("2"), words, step("3")])).toEqual([
    { kind: "steps", steps: [step("1"), step("2")] },
    { kind: "entry", entry: words },
    { kind: "steps", steps: [step("3")] },
  ]);
});

test("an age is told in its largest whole unit", () => {
  expect([0, 5 * 60_000, 3 * 3_600_000, 49 * 3_600_000].map((age) => ageWords(0, age))).toEqual([
    "just now",
    "5 min",
    "3 h",
    "2 d",
  ]);
});
