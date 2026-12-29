import { Channel, invoke } from '@tauri-apps/api/core';

// The same shapes are written in Rust in `src-tauri/src/messages`.

/** A newer version of Forgaya. */
export type Update = {
  version: string;
};

/** In bytes. `total` is `null` when nobody said how much there is. */
export type UpdateProgress = {
  done: number;
  total: number | null;
};

/** The answer is `null` when this is the newest version. */
export const lookForUpdate = () => invoke<Update | null>('look_for_update');

/**
 * Downloads the version that was found, and installs it. Forgaya ends with that, so there
 * is an answer only if something was in the way.
 */
export function installUpdate(onProgress: (progress: UpdateProgress) => void) {
  const progress = new Channel<UpdateProgress>(onProgress);
  return invoke<void>('install_update', { progress });
}
