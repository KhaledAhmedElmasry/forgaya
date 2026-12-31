import type { ReactNode } from 'react';
import { Link } from 'react-router';
import type { Title } from '@/shared/bridge/library';
import { useText } from '@/shared/text';
import { BigPicture, SoftPicture } from '@/shared/ui/BigPicture';
import { linkToMatch, needsHelp } from '../titles';

type TitleDetailsProps = {
  title: Title;
  /** The years, how much of it there is, and how far the viewer is. */
  facts: string;
  back: ReactNode;
  /** It has nothing under it, so it takes more of the window. */
  isAlone?: boolean;
  /** What the viewer can do. */
  children: ReactNode;
};

/** The top of the page of a movie or a series: its words on its picture. */
export function TitleDetails(props: TitleDetailsProps) {
  const { title, facts, back, isAlone = false, children } = props;
  const { t } = useText();

  return (
    <div
      className={`framed flex shrink-0 flex-col justify-between gap-8 rounded-stage bg-surface px-[clamp(28px,3.4vw,44px)] pt-6 pb-9 ${isAlone ? 'min-h-[380px] flex-1' : 'min-h-[352px]'}`}
    >
      <SoftPicture file={title.backdrop} />
      <BigPicture file={title.backdrop} />
      <span aria-hidden="true" className="absolute inset-0 shade" />
      <p className="relative z-10">{back}</p>
      <div className="relative z-10">
        <h1
          dir="auto"
          className="title-details max-w-[900px] pb-[0.1em] text-left wrap-anywhere"
        >
          {title.title}
        </h1>
        {facts !== '' && <p className="mt-2 text-quiet">{facts}</p>}
        {title.overview !== null && (
          <p dir="auto" className="mt-2 max-w-[560px] text-left text-pretty">
            {title.overview}
          </p>
        )}
        <div className="mt-6 flex flex-wrap items-center gap-3 [--button-height:50px]">
          {children}
          <Link
            to={linkToMatch(title.key)}
            draggable={false}
            className="order-2 underline-offset-4 not-first:ml-2 hover:underline"
          >
            {needsHelp(title) ? t('help.needs') : t('titlePage.wrong')}
          </Link>
        </div>
      </div>
    </div>
  );
}
