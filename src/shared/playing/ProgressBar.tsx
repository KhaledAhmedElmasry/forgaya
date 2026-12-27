import type { Position } from '@/shared/bridge/library';

type ProgressBarProps = {
  position: Position;
  /** A thin line with round ends, for a place of its own. */
  isLine?: boolean;
};

/**
 * How much of a video is played. It lies at the lower edge of its picture, or alone. The
 * time beside it says the same in words.
 */
export function ProgressBar({
  position: { seconds, length },
  isLine = false,
}: ProgressBarProps) {
  const percent = length > 0 ? Math.min(100, (seconds / length) * 100) : 0;

  return (
    <span
      aria-hidden="true"
      className={`block bg-deep/60 ${isLine ? 'h-1 overflow-hidden rounded-full' : 'h-1.5'}`}
    >
      <span className="block h-full bg-main" style={{ width: `${percent}%` }} />
    </span>
  );
}
