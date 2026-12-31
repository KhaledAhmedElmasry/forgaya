import type { MissingEpisode } from '@/shared/bridge/library';
import { useText } from '@/shared/text';

type MissingRowProps = {
  episode: MissingEpisode;
};

/** An episode that the viewer does not have. There is nothing to press. */
export function MissingRow({ episode: { number, title } }: MissingRowProps) {
  const { t } = useText();

  return (
    <li className="my-1 flex min-h-14 items-center gap-6 rounded-item border border-muted border-dashed px-5 py-2 text-quiet">
      <span dir="auto" className="min-w-0 flex-1 text-left font-bold wrap-anywhere">
        {title === null ? (
          t('episode.untitled', { count: 1, numbers: number })
        ) : (
          <>
            <span className="tabular-nums">{number}. </span>
            {title}
          </>
        )}
      </span>
      <span className="shrink-0 text-sm">{t('series.missingEpisode')}</span>
    </li>
  );
}
