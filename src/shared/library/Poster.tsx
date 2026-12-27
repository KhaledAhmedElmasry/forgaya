import { useEffect, useRef, useState } from 'react';
import { posterAddress } from '@/shared/bridge/titles';
import { Icon, type IconName } from '@/shared/ui/Icon';
import { useSavedLibrary } from './LibraryContext';

type PosterProps = {
  /** The file of the poster, or of another picture, on this computer. */
  file: string | null;
  /** Shows when there is no picture. */
  icon: IconName;
};

/** Fills the box around it with a picture. The name has to be beside it. */
export function Poster({ file, icon }: PosterProps) {
  const [failed, setFailed] = useState<string | null>(null);

  if (file === null) {
    return <Blank icon={icon} />;
  }
  if (failed === file) {
    return <TryAgain icon={icon} onNews={() => setFailed(null)} />;
  }
  return (
    <img
      src={posterAddress(file)}
      alt=""
      loading="lazy"
      decoding="async"
      draggable={false}
      onError={() => setFailed(file)}
      className="size-full object-cover"
    />
  );
}

function Blank({ icon }: Pick<PosterProps, 'icon'>) {
  return (
    <span className="flex size-full items-center justify-center text-line">
      <Icon name={icon} size={44} />
    </span>
  );
}

type TryAgainProps = Pick<PosterProps, 'icon'> & {
  onNews: () => void;
};

/**
 * Names come before their pictures, so each newer library is a new try. Only a picture
 * that failed listens for it, and not every picture on the shelf.
 */
function TryAgain({ icon, onNews }: TryAgainProps) {
  const library = useSavedLibrary();
  const failedIn = useRef(library);

  useEffect(() => {
    if (failedIn.current !== library) {
      onNews();
    }
  });

  return <Blank icon={icon} />;
}
