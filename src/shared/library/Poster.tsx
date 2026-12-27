import { useState } from 'react';
import type { Library } from '@/shared/bridge/library';
import { posterAddress } from '@/shared/bridge/titles';
import { Icon, type IconName } from '@/shared/ui/Icon';
import { useSavedLibrary } from './LibraryContext';

type PosterProps = {
  /** The file of the poster on this computer. */
  file: string | null;
  /** Shows when there is no poster. */
  icon: IconName;
};

/** Fills the box around it with a poster. The name has to be beside it. */
export function Poster({ file, icon }: PosterProps) {
  const library = useSavedLibrary();
  // Names come before their pictures, so each newer library is a new try.
  const [failedIn, setFailedIn] = useState<Library | null>(null);

  if (file === null || (failedIn !== null && failedIn === library)) {
    return (
      <span className="flex size-full items-center justify-center text-line">
        <Icon name={icon} size={44} />
      </span>
    );
  }
  return (
    <img
      src={posterAddress(file)}
      alt=""
      loading="lazy"
      decoding="async"
      draggable={false}
      onError={() => setFailedIn(library ?? null)}
      className="size-full object-cover"
    />
  );
}
