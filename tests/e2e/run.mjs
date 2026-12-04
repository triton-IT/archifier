// Lance les E2E Playwright du build statique.
//
// Usage : node tests/e2e/run.mjs
// Prérequis : `npm ci`, `npx playwright install chromium` et un build statique.
// Playwright démarre lui-même le serveur via `webServer`.

import { spawnSync } from "node:child_process";

const result = spawnSync("npm", ["run", "test:e2e"], {
  stdio: "inherit",
  shell: true,
  env: process.env,
});
process.exit(result.status ?? 1);
