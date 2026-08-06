import fs from "node:fs/promises";
import os from "node:os";
import path from "node:path";

import { afterEach, beforeEach } from "@jest/globals";

const originalJarvisHome = process.env.JARVIS_HOME;
let currentJarvisHome: string | undefined;

beforeEach(async () => {
  currentJarvisHome = await fs.mkdtemp(path.join(os.tmpdir(), "jarvis-sdk-test-"));
  process.env.JARVIS_HOME = currentJarvisHome;
});

afterEach(async () => {
  const jarvisHomeToDelete = currentJarvisHome;
  currentJarvisHome = undefined;

  if (originalJarvisHome === undefined) {
    delete process.env.JARVIS_HOME;
  } else {
    process.env.JARVIS_HOME = originalJarvisHome;
  }

  if (jarvisHomeToDelete) {
    await fs.rm(jarvisHomeToDelete, { recursive: true, force: true });
  }
});
