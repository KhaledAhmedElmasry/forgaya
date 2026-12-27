import type { MissingPart } from '@/shared/bridge/library';
import { Caption } from '@/shared/library/cards/Card';
import { Poster } from '@/shared/library/Poster';
import { useText } from '@/shared/text';

type MissingCardProps = {
  part: MissingPart;
};

/** A part of a set that the viewer does not have. There is nothing to press. */
export function MissingCard({ part }: MissingCardProps) {
  const { t } = useText();

  return (
    <>
      <span className="block aspect-2/3 overflow-hidden rounded-card border border-info border-dashed">
        <span className="block size-full opacity-35">
          <Poster file={part.poster} icon="movies" />
        </span>
      </span>
      <Caption title={part.title}>{part.year}</Caption>
      <span className="block text-main text-sm">{t('movies.missingPart')}</span>
    </>
  );
}
