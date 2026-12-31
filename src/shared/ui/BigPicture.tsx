import { createContext, use, useState } from 'react';
import { createPortal } from 'react-dom';
import { posterAddress } from '@/shared/bridge/titles';

/** The place behind the whole window, for the picture of the page once more. */
export const BehindContext = createContext<HTMLElement | null>(null);

type PictureProps = {
  /** The file of the wide picture. Without one, there is a drawing. */
  file: string | null;
};

type BigPictureProps = PictureProps & {
  /** It was there already, so it does not come in again. */
  isStill?: boolean;
};

/** Fills the card around it. */
export function BigPicture({ file, isStill = false }: BigPictureProps) {
  const [failed, setFailed] = useState<string | null>(null);

  return (
    <span key={file} data-picture aria-hidden="true" className="absolute inset-0">
      {file !== null && file !== failed ? (
        <img
          src={posterAddress(file)}
          alt=""
          draggable={false}
          onError={() => setFailed(file)}
          className={`size-full object-cover object-[50%_25%] ${isStill ? '' : 'animate-fade'}`}
        />
      ) : (
        <Scenery />
      )}
    </span>
  );
}

/**
 * The same picture behind the whole window, very soft, so the glass of the sidebar has
 * something to show. It does not scroll.
 */
export function SoftPicture({ file }: PictureProps) {
  const behind = use(BehindContext);
  const [failed, setFailed] = useState<string | null>(null);

  if (behind === null || file === null || file === failed) {
    return null;
  }
  return createPortal(
    <div key={file} data-picture aria-hidden="true" className="soft animate-fade">
      <img
        src={posterAddress(file)}
        alt=""
        draggable={false}
        onError={() => setFailed(file)}
      />
    </div>,
    behind,
  );
}

/** A night over hills. */
function Scenery() {
  return (
    <svg
      viewBox="0 0 1440 660"
      preserveAspectRatio="xMidYMid slice"
      className="size-full"
      aria-hidden="true"
    >
      <defs>
        <linearGradient id="sky" x1="0" y1="0" x2="0.25" y2="1">
          <stop offset="0" stopColor="var(--color-second)" />
          <stop offset="0.55" stopColor="var(--color-blue)" />
          <stop offset="1" stopColor="var(--color-info)" />
        </linearGradient>
        <radialGradient id="light">
          <stop offset="0" stopColor="var(--color-text)" stopOpacity="0.45" />
          <stop offset="1" stopColor="var(--color-text)" stopOpacity="0" />
        </radialGradient>
      </defs>
      <rect width="1440" height="660" fill="url(#sky)" />
      <circle cx="1270" cy="170" r="220" fill="url(#light)" />
      <circle cx="1270" cy="170" r="56" fill="var(--color-text)" opacity="0.6" />
      <path
        d="M0 330 C180 260 320 300 480 340 S800 400 960 330 S1280 290 1440 360 V660 H0Z"
        fill="var(--color-info)"
        opacity="0.55"
      />
      <path
        d="M0 420 C160 440 300 360 500 390 S820 330 1000 340 S1300 430 1440 400 V660 H0Z"
        fill="var(--color-blue)"
      />
      <path
        d="M0 470 C200 420 360 480 560 440 S860 400 1060 450 S1320 480 1440 440 V660 H0Z"
        fill="var(--color-second)"
      />
      <path
        d="M0 540 C220 500 400 560 620 530 S980 500 1180 540 S1380 520 1440 530 V660 H0Z"
        fill="var(--color-deep)"
      />
    </svg>
  );
}
