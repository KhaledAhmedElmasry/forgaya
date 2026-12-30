import { useId } from 'react';

/** Three holes of a film strip, and room around the end of the bar. */
const HOLES = [102, 136, 170]
  .map(
    (top) =>
      `M104 ${top}h8a6 6 0 0 1 6 6v8a6 6 0 0 1-6 6h-8a6 6 0 0 1-6-6v-8a6 6 0 0 1 6-6Z`,
  )
  .join('');
const KNOB_ROOM = 'M141 65a27 27 0 1 0 54 0a27 27 0 1 0-54 0Z';

type TrackItMarkProps = {
  size: number;
  /** `dark` has one color, for a bright button. */
  look?: 'colors' | 'dark';
};

/** The T of Trackema, drawn like the F of Forgaya. */
export function TrackItMark({ size, look = 'colors' }: TrackItMarkProps) {
  const cut = useId();
  const paint = (name: string) =>
    look === 'dark' ? 'var(--color-deep)' : `var(--color-${name})`;

  return (
    <svg
      viewBox="22 32 212 184"
      width={(size * 212) / 184}
      height={size}
      aria-hidden="true"
    >
      <mask
        id={cut}
        maskUnits="userSpaceOnUse"
        x="0"
        y="0"
        width="256"
        height="256"
        style={{ maskType: 'alpha' }}
      >
        <path fillRule="evenodd" d={`M0 0H256V256H0Z${HOLES}${KNOB_ROOM}`} />
      </mask>
      <g mask={`url(#${cut})`}>
        <path d="M168 50H209A15 15 0 0 1 209 80H168Z" fill={paint('blue')} />
        <path
          d="M47 50H168V80H130V190A16 16 0 0 1 114 206H102A16 16 0 0 1 86 190V80H47A15 15 0 0 1 47 50Z"
          fill={paint('text')}
        />
      </g>
      <circle cx="168" cy="65" r="19" fill={paint('main')} />
      <path
        d="M160 118L211 146L160 174Z"
        fill={paint('main')}
        stroke={paint('main')}
        strokeWidth="11.5"
        strokeLinejoin="round"
      />
    </svg>
  );
}
