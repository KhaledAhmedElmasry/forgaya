import { defineConfig } from 'vitest/config';

/** Drives the real app window. See docs/development.md for what it needs. */
export default defineConfig({
  test: {
    environment: 'node',
    include: ['tests/e2e/**/*.e2e.ts'],
    testTimeout: 30_000,
    hookTimeout: 60_000,
    fileParallelism: false,
  },
});
