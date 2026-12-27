import { useState } from 'react';
import { posterAddress } from '@/shared/bridge/titles';
import { Icon, type IconName } from './Icon';

type PosterProps = {
  /** The file of the poster on this computer. */
  file: string | null;
  /** Shows when there is no poster. */
  icon: IconName;
};

/** Fills the box around it with a poster. The name has to be beside it. */
export function Poster({ file, icon }: PosterProps) {
  const [broken, setBroken] = useState<string | null>(null);

  if (file === null || file === broken) {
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
      onError={() => setBroken(file)}
      className="size-full object-cover"
    />
  );
}
