import type { ReactNode } from 'react';

type BannerProps = {
  title: string;
  text: string;
  /** What to press next. */
  children?: ReactNode;
};

/** The wide picture at the top of Home. */
export function Banner({ title, text, children }: BannerProps) {
  return (
    <section className="relative h-[270px] shrink-0 overflow-hidden rounded-card bg-second">
      <Scenery />
      <div className="absolute inset-0 bg-linear-to-b from-transparent from-30% to-background" />
      <div className="absolute inset-x-8 bottom-8">
        <h1 className="font-bold text-[42px] leading-tight">{title}</h1>
        <p className="mt-2 max-w-xl text-balance text-[17px]">{text}</p>
        {children && <div className="mt-5">{children}</div>}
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
