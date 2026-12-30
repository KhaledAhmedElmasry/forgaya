const PATHS = {
  home: 'M3 10 L11 3 L19 10 V19 H13 V13 H9 V19 H3Z',
  movies: 'M3 5 H19 V17 H3Z M8 5 V17 M14 5 V17',
  series: 'M3 4 H19 V15 H3Z M7 19 H15',
  search: 'M9 3 A6 6 0 1 0 9.01 3 M14 14 L19 19',
  next: 'M8 4 L15 11 L8 18',
  back: 'M14 4 L7 11 L14 18',
  down: 'M4 8 L11 15 L18 8',
  play: 'M7 4.5 L17.5 11 L7 17.5Z',
  again: 'M17.5 8 A7 7 0 1 0 18 12 M18 3.5 V8 H13.5',
  bell: 'M6 9 A5 5 0 0 1 16 9 C16 14 18 15 18 15 H4 C4 15 6 14 6 9 M9.4 18.6 H12.6',
  close: 'M5.5 5.5 L16.5 16.5 M16.5 5.5 L5.5 16.5',
  tick: 'M5 11.5 L9.3 15.8 L17 6.8',
  problem: 'M11 2.5 A8.5 8.5 0 1 0 11.01 2.5 M11 6.7 V11.7 M11 15.3 V15.31',
  warning: 'M11 3 L20 18.5 H2Z M11 8.7 V12.7 M11 15.6 V15.61',
  settings: 'M4 6 H18 M4 11 H18 M4 16 H18 M8 4 V8 M14 9 V13 M7 14 V18',
} as const;

export type IconName = keyof typeof PATHS;

type IconProps = {
  name: IconName;
  size?: number;
};

/** A line icon in the color of the text around it. Only the one to play is full. */
export function Icon({ name, size = 22 }: IconProps) {
  return (
    <svg
      viewBox="0 0 22 22"
      width={size}
      height={size}
      fill={name === 'play' ? 'currentColor' : 'none'}
      stroke="currentColor"
      strokeWidth={2}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d={PATHS[name]} />
    </svg>
  );
}
