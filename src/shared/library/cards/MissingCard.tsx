import type { MissingPart } from '@/shared/bridge/library';
import { Poster } from '../Poster';
import { Caption } from './Card';

type MissingCardProps = {
  part: MissingPart;
  icon: 'movies' | 'series';
  /** Says that the viewer does not have it. */
  note: string;
};

/** A movie or series that the viewer does not have. There is nothing to press. */
export function MissingCard({ part, icon, note }: MissingCardProps) {
  return (
    <>
      <span className="block aspect-2/3 overflow-hidden rounded-item border border-muted border-dashed">
        <span className="block size-full opacity-35">
          <Poster file={part.poster} icon={icon} />
        </span>
      </span>
      <Caption title={part.title}>{part.year}</Caption>
      <span className="block text-quiet text-sm">{note}</span>
    </>
  );
}
