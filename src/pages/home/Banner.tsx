import { type ReactNode, useId, useState } from 'react';
import { posterAddress } from '@/shared/bridge/titles';

type BannerProps = {
  title: string;
  text: string;
  /** The file of the wide picture. Without one, there is a drawing. */
  backdrop?: string | null;
  /** What to press next. */
  children?: ReactNode;
};

/** The wide picture at the top of Home. */
export function Banner({ title, text, backdrop = null, children }: BannerProps) {
  const id = useId();
  const [failed, setFailed] = useState<string | null>(null);
  const hasPicture = backdrop !== null && backdrop !== failed;

  return (
    <section
      aria-labelledby={id}
      className={`relative h-[270px] shrink-0 overflow-hidden rounded-card ${hasPicture ? 'bg-background' : 'bg-second'}`}
    >
      {hasPicture ? (
        <>
          <img
            src={posterAddress(backdrop)}
            alt=""
            draggable={false}
            onError={() => setFailed(backdrop)}
            className="absolute inset-0 size-full object-cover object-[50%_25%]"
          />
          {/* A bright picture would swallow the words on it. */}
          <div className="absolute inset-0 bg-linear-to-r from-background/90 via-40% via-background/65 to-80% to-transparent" />
        </>
      ) : (
        <Scenery />
      )}
      <div className="absolute inset-0 bg-linear-to-b from-transparent from-30% to-background" />
      <div className="absolute inset-x-8 bottom-4">
        <h1
          id={id}
          dir="auto"
          className="line-clamp-2 text-left font-bold text-[42px] leading-[1.2] wrap-anywhere"
        >
          {title}
        </h1>
        <p className="mt-1.5 max-w-xl text-balance">{text}</p>
        {children && <div className="mt-2.5 flex items-start gap-3">{children}</div>}
      </div>
    </section>
  );
}

function Scenery() {
  return (
    <svg
      viewBox="0 0 1150 270"
      preserveAspectRatio="xMidYMid slice"
      className="absolute inset-0 size-full"
      aria-hidden="true"
    >
      <circle cx="860" cy="110" r="80" fill="var(--color-text)" opacity="0.25" />
      <path
        d="M0 230 L260 130 L480 215 L700 110 L930 220 L1150 140 V270 H0Z"
        fill="var(--color-background)"
        opacity="0.45"
      />
    </svg>
  );
}
