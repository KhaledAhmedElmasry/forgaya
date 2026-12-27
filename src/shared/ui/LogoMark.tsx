import { useId } from 'react';

/** Three holes of a film strip, and room around the end of the resume bar. */
const HOLES = [102, 136, 170]
  .map(
    (top) =>
      `M74 ${top}h8a6 6 0 0 1 6 6v8a6 6 0 0 1-6 6h-8a6 6 0 0 1-6-6v-8a6 6 0 0 1 6-6Z`,
  )
  .join('');
const KNOB_ROOM = 'M129 65a27 27 0 1 0 54 0a27 27 0 1 0-54 0Z';

type LogoMarkProps = {
  size: number;
};

/**
 * An F made of a film strip, with a resume bar and a play button.
 *
 * The same drawing is in src-tauri/icons/forgaya-mark.svg. Change both together.
 */
export function LogoMark({ size }: LogoMarkProps) {
  const cut = useId();

  return (
    <svg
      viewBox="46 32 176 184"
      width={(size * 176) / 184}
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
        <path d="M156 50H198A15 15 0 0 1 198 80H156Z" fill="var(--color-blue)" />
        <path
          d="M72 50H156V80H100V190A16 16 0 0 1 84 206H72A16 16 0 0 1 56 190V66A16 16 0 0 1 72 50Z"
          fill="var(--color-text)"
        />
      </g>
      <circle cx="156" cy="65" r="19" fill="var(--color-main)" />
      <path
        d="M128 110L190 144L128 178Z"
        fill="var(--color-main)"
        stroke="var(--color-main)"
        strokeWidth="14"
        strokeLinejoin="round"
      />
    </svg>
  );
}
