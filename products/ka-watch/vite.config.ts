import { defineConfig } from "vite";
// Node loads this file and `src/server/` itself, with no bundler to complete a path, so their imports
// carry the file extension that the page's own leave out.
import { fleetApi } from "./src/server/plugin.ts";

// The page shows private conversations, so it is served to this computer alone: one loopback
// address, no cross-origin reads, and no other port that a stale tab would miss.
export default defineConfig({
  plugins: [fleetApi()],
  server: { host: "127.0.0.1", port: 4820, strictPort: true, cors: false },
});
