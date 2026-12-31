import { useEffect, useRef, useState } from 'react';
import { posterAddress } from '@/shared/bridge/titles';
import { Icon, type IconName } from '@/shared/ui/Icon';
import { useSavedLibrary } from './LibraryContext';

type PosterProps = {
  /** The file of the poster, or of another picture, on this computer. */
  file: string | null;
  /** Shows when there is no picture. */
  icon: IconName;
  /** Stands there too when there is no picture, so cards without one are told apart. */
  name?: string;
};

/** Fills the box around it with a picture. The name has to be beside it. */
export function Poster({ file, icon, name }: PosterProps) {
  const [failed, setFailed] = useState<string | null>(null);

  if (file === null) {
    return <Blank icon={icon} name={name} />;
  }
  if (failed === file) {
    return <TryAgain icon={icon} name={name} onNews={() => setFailed(null)} />;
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

function Blank({ icon, name }: Pick<PosterProps, 'icon' | 'name'>) {
  if (name !== undefined) {
    return (
      <span
        data-cover
        aria-hidden="true"
        className="flex size-full flex-col justify-between p-[9%]"
      >
        <span className="text-info">
          <Icon name={icon} size={24} />
        </span>
        <span
          dir="auto"
          className="line-clamp-5 font-bold text-[22px] leading-tight wrap-anywhere"
        >
          {name}
        </span>
      </span>
    );
  }
  return (
    <span className="flex size-full items-center justify-center text-line">
      <Icon name={icon} size={44} />
    </span>
  );
}

type TryAgainProps = Pick<PosterProps, 'icon' | 'name'> & {
  onNews: () => void;
};

/**
 * Names come before their pictures, so each newer library is a new try. Only a picture
 * that failed listens for it, and not every picture on the shelf.
 */
function TryAgain({ icon, name, onNews }: TryAgainProps) {
  const library = useSavedLibrary();
  const failedIn = useRef(library);

  useEffect(() => {
    if (failedIn.current !== library) {
      onNews();
    }
  });

  return <Blank icon={icon} name={name} />;
}
