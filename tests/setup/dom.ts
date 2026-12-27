import '@testing-library/jest-dom/vitest';
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { cleanup } from '@testing-library/react';
import { afterEach, beforeEach } from 'vitest';

// The Rust side of the app does not run in these tests, so its answers are given here.
beforeEach(() => {
  mockIPC((command) => {
    if (command === 'plugin:app|version') {
      return '9.8.7';
    }
    throw new Error(`A test asked Rust for "${command}", which has no answer here`);
  });
});

afterEach(() => {
  cleanup();
  clearMocks();
});
