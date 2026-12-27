import type { Position } from '@/shared/bridge/library';

type ProgressBarProps = {
  position: Position;
};

/** How much of a video is played. The time beside it says the same in words. */
export function ProgressBar({ position }: ProgressBarProps) {
  const percent = (position.seconds / position.length) * 100;

  return (
    <span aria-hidden="true" className="block h-1.5 bg-deep/60">
      <span className="block h-full bg-main" style={{ width: `${percent}%` }} />
    </span>
  );
}
