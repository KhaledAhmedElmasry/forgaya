import '@testing-library/jest-dom/vitest';
import { clearMocks } from '@tauri-apps/api/mocks';
import { cleanup } from '@testing-library/react';
import { afterEach, beforeEach } from 'vitest';
import { makeRoom } from './room';
import { rustAnswers } from './rust';

beforeEach(() => {
  makeRoom();
  rustAnswers();
});

afterEach(() => {
  cleanup();
  clearMocks();
});
