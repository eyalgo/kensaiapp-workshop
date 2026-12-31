import type { IncomingMessage } from "node:http";

type Request = Pick<IncomingMessage, "method" | "headers">;

const isJsonPost = ({ method, headers }: Request) =>
  method === "POST" && headers["content-type"]?.split(";")[0]?.trim() === "application/json";

/** Claude Code's hook is no browser. A browser names the site a POST comes from, so none can pose as it. */
export function isFromHook(request: Request): boolean {
  const { origin, "sec-fetch-site": site } = request.headers;
  return isJsonPost(request) && origin === undefined && site === undefined;
}

/** The page's own POST names the address it was served from. Another site's names that site. */
export function isFromPage(request: Request): boolean {
  const { origin, host } = request.headers;
  return isJsonPost(request) && host !== undefined && origin === `http://${host}`;
}
