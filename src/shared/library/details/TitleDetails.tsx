import type { ReactNode } from 'react';
import { Link } from 'react-router';
import type { Title } from '@/shared/bridge/library';
import { useText } from '@/shared/text';
import { Poster } from '../Poster';
import { linkToMatch, needsHelp } from '../titles';

type TitleDetailsProps = {
  title: Title;
  /** The years, and how much of it there is. */
  facts: string;
  back: ReactNode;
  /** How far the viewer is, and what they can do. */
  children: ReactNode;
};

/** The top of the page of a movie or a series. */
export function TitleDetails({ title, facts, back, children }: TitleDetailsProps) {
  const { t } = useText();

  return (
    <div className="flex items-start gap-[30px]">
      <div className="framed aspect-2/3 w-[clamp(200px,19vw,300px)] shrink-0 rounded-item bg-surface">
        <Poster
          file={title.poster}
          icon={title.key.kind === 'movie' ? 'movies' : 'series'}
        />
      </div>
      <div className="min-w-0 flex-1">
        <h1
          dir="auto"
          className="text-left font-bold text-[42px] leading-[1.15] tracking-[-0.02em] wrap-anywhere"
        >
          {title.title}
        </h1>
        {facts !== '' && <p className="mt-2 text-info">{facts}</p>}
        {title.overview !== null && (
          <p
            dir="auto"
            className="mt-4 max-w-[640px] text-pretty text-[17px] leading-[25px]"
          >
            {title.overview}
          </p>
        )}
        {children}
        <p className="mt-[18px] flex flex-wrap items-center gap-x-8 gap-y-2">
          {back}
          <Link
            to={linkToMatch(title.key)}
            draggable={false}
            className={
              needsHelp(title) ? 'text-main hover:text-text' : 'text-info hover:text-text'
            }
          >
            {needsHelp(title) ? t('help.needs') : t('titlePage.wrong')}
          </Link>
        </p>
      </div>
    </div>
  );
}
