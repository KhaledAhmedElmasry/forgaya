import type { MissingEpisode } from '@/shared/bridge/library';
import { useText } from '@/shared/text';

type MissingRowProps = {
  episode: MissingEpisode;
};

/** An episode that the viewer does not have. There is nothing to press. */
export function MissingRow({ episode: { number, title } }: MissingRowProps) {
  const { t } = useText();

  return (
    <li className="flex min-h-14 items-center rounded-item border border-info border-dashed py-2 pr-[23px]">
      <span
        className={`w-16 shrink-0 text-center font-bold text-info ${number > 999 ? 'text-base' : 'text-xl'}`}
      >
        {number}
      </span>
      <span
        dir="auto"
        className="mr-6 min-w-0 flex-1 text-left font-bold text-info wrap-anywhere"
      >
        {title ?? t('episode.untitled', { count: 1, numbers: number })}
      </span>
      <span className="shrink-0 text-main text-sm">{t('series.missingEpisode')}</span>
    </li>
  );
}
