import type { Entry, Question } from "../fleet.ts";
import { isObject, type JsonObject, listOf, parseObject, textOf } from "./json.ts";

const QUESTION_TOOL = "AskUserQuestion";
/** The input fields that say in words what a step does, best first. */
const DETAIL_FIELDS = ["description", "file_path", "skill", "project", "query", "pattern"];

function questionsIn(input: JsonObject): readonly Question[] {
  return listOf(input["questions"])
    .filter(isObject)
    .map((question) => ({
      text: textOf(question["question"]) ?? "",
      options: listOf(question["options"])
        .filter(isObject)
        .map((option) => ({
          label: textOf(option["label"]) ?? "",
          description: textOf(option["description"]) ?? "",
        })),
      takesSeveral: question["multiSelect"] === true,
    }));
}

function stepLabel(tool: string): string {
  // An MCP tool's name is mcp__<server>__<tool>.
  return tool.startsWith("mcp__") ? tool.split("__").slice(1).join(" · ") : tool;
}

function detailOf(input: JsonObject): string {
  for (const field of DETAIL_FIELDS) {
    const text = textOf(input[field]);
    if (text) return text;
  }
  return "";
}

function answeredIn(records: readonly JsonObject[]): ReadonlySet<string> {
  const blocks = records.flatMap((record) => contentOf(record).filter(isObject));
  return new Set(blocks.flatMap((block) => textOf(block["tool_use_id"]) ?? []));
}

function contentOf(record: JsonObject): readonly unknown[] {
  const message = record["message"];
  return isObject(message) ? listOf(message["content"]) : [];
}

function assistantEntries(
  record: JsonObject,
  id: string,
  at: string,
  answered: ReadonlySet<string>,
): readonly Entry[] {
  return contentOf(record)
    .filter(isObject)
    .flatMap((block, index): readonly Entry[] => {
      const text = textOf(block["text"])?.trim();
      if (block["type"] === "text" && text)
        return [{ kind: "said", id: `${id}:${index}`, at, text }];
      const tool = textOf(block["name"]);
      const call = textOf(block["id"]);
      if (block["type"] !== "tool_use" || tool === undefined || call === undefined) return [];
      const input = isObject(block["input"]) ? block["input"] : {};
      if (tool === QUESTION_TOOL) {
        const isAnswered = answered.has(call);
        const questions = questionsIn(input);
        return [{ kind: "question", id: call, at, questions, isAnswered, reply: null }];
      }
      return [{ kind: "step", id: call, at, label: stepLabel(tool), detail: detailOf(input) }];
    });
}

/** What was put to the session: the owner's own words, or a note that another session wrote. */
function promptEntries(prompt: unknown, origin: unknown, id: string, at: string): readonly Entry[] {
  const from = isObject(origin) ? origin["kind"] : undefined;
  if (from === "peer") {
    return [{ kind: "step", id, at, label: "Message from another session", detail: "" }];
  }
  if (from !== "human") return [];
  const blocks = listOf(prompt).filter(isObject);
  const text = textOf(prompt) ?? blocks.flatMap((block) => textOf(block["text"]) ?? []).join("\n");
  return text.trim() ? [{ kind: "owner", id, at, text: text.trim() }] : [];
}

function entriesOf(record: JsonObject, answered: ReadonlySet<string>): readonly Entry[] {
  const id = textOf(record["uuid"]);
  if (id === undefined || record["isSidechain"] === true) return [];
  const at = textOf(record["timestamp"]) ?? "";
  if (record["type"] === "assistant") return assistantEntries(record, id, at, answered);
  if (record["type"] === "user" && isObject(record["message"])) {
    return promptEntries(record["message"]["content"], record["origin"], id, at);
  }
  // A prompt sent while the session was busy is recorded as an attachment.
  const attachment = record["attachment"];
  if (isObject(attachment) && attachment["type"] === "queued_command") {
    return promptEntries(attachment["prompt"], attachment["origin"], id, at);
  }
  return [];
}

/** A saved conversation's text as entries, oldest first. Lines that are no whole record are passed over. */
export function entriesIn(text: string): readonly Entry[] {
  const records = text
    .split("\n")
    .map(parseObject)
    .filter((record) => record !== undefined);
  const answered = answeredIn(records);
  return records.flatMap((record) => entriesOf(record, answered));
}
