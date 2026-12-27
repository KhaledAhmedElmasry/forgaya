import { getVersion } from '@tauri-apps/api/app';
import { useEffect, useState } from 'react';

/** The version of the installed app, or `null` while Rust has not answered. */
export function useAppVersion(): string | null {
  const [version, setVersion] = useState<string | null>(null);

  useEffect(() => {
    let isOpen = true;

    getVersion().then(
      (answer) => {
        if (isOpen) {
          setVersion(answer);
        }
      },
      () => {
        // The page is complete without the version, so a missing answer is not an error.
      },
    );

    return () => {
      isOpen = false;
    };
  }, []);

  return version;
}
