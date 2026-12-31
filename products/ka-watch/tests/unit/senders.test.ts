import { expect, test } from "vitest";
import { isFromHook, isFromPage } from "../../src/server/senders";

const post = (headers: { readonly [name: string]: string }) => ({
  method: "POST",
  headers: { host: "127.0.0.1:4820", "content-type": "application/json", ...headers },
});

test("only the page's own address may answer", () => {
  expect(isFromPage(post({ origin: "http://127.0.0.1:4820" }))).toBe(true);
  expect(isFromPage(post({ origin: "https://elsewhere.example" }))).toBe(false);
  expect(isFromPage(post({ origin: "http://127.0.0.1:3000" }))).toBe(false);
  expect(isFromPage(post({}))).toBe(false);
  expect(isFromPage({ ...post({ origin: "http://127.0.0.1:4820" }), method: "GET" })).toBe(false);
});

test("no web page may pose as a session", () => {
  expect(isFromHook(post({}))).toBe(true);
  expect(isFromHook(post({ origin: "http://127.0.0.1:4820" }))).toBe(false);
  expect(isFromHook(post({ "sec-fetch-site": "same-origin" }))).toBe(false);
  expect(isFromHook(post({ "content-type": "text/plain" }))).toBe(false);
});
