import { type ReactNode, type Ref, useRef } from 'react';
import { Navigate } from 'react-router';
import type { Movie, Series, Title, TitleKind } from '@/shared/bridge/library';
import { HelpLink } from '@/shared/library/HelpLink';
import { useLibrary } from '@/shared/library/LibraryContext';
import { Poster } from '@/shared/library/Poster';
import { linkToMatch, linkToTitle, needsHelp } from '@/shared/library/titles';
import { useOpenTitle } from '@/shared/library/useOpenTitle';
import { useText } from '@/shared/text';
import { BackLink } from '@/shared/ui/BackLink';
import { ButtonLink } from '@/shared/ui/Button';
import { Page } from '@/shared/ui/Page';
import { TitleSearch } from './TitleSearch';

type TitlePageProps = {
  kind: TitleKind;
};

/** Where the viewer says which title of TMDB one of theirs is. */
export function TitlePage({ kind }: TitlePageProps) {
  const { t } = useText();
  const { title, movedTo } = useOpenTitle(kind);
  const { hasKey } = useLibrary();
  const state = useRef<HTMLParagraphElement>(null);

  if (title === undefined || hasKey === undefined) {
    return null;
  }

  if (title === null) {
    const shelf = kind === 'movie' ? '/movies' : '/series';
    return <Navigate to={movedTo ? linkToMatch(movedTo.key) : shelf} replace />;
  }

  return (
    <Page title={title.title} back={<Above title={title} />}>
      <Facts title={title} hasKey={hasKey} stateRef={state} />
      {!needsHelp(title) && <HelpAfterThis state={title.state} />}
      {hasKey ? (
        <TitleSearch
          key={linkToTitle(title.key)}
          title={title}
          // What was pressed is gone, so the keyboard goes on from what it did.
          onAnswer={() => state.current?.focus()}
        />
      ) : (
        <p>
          <ButtonLink to="/settings">{t('tmdb.add')}</ButtonLink>
        </p>
      )}
    </Page>
  );
}

/** An open question belongs to the page for help, and everything else to its title. */
function Above({ title }: { title: Title }) {
  const { t } = useText();

  return needsHelp(title) ? (
    <BackLink to="/settings/help">{t('help.title')}</BackLink>
  ) : (
    <BackLink to={linkToTitle(title.key)}>
      {t('titlePage.back', { title: title.title })}
    </BackLink>
  );
}

/** Only who came to help with one is asked for the next. */
function HelpAfterThis({ state }: Pick<Movie, 'state'>) {
  return state === 'picked' || state === 'kept' ? <HelpLink isAfterOne /> : null;
}

type FactsProps = {
  title: Movie | Series;
  hasKey: boolean;
  stateRef: Ref<HTMLParagraphElement>;
};

function Facts({ title, hasKey, stateRef }: FactsProps) {
  const { t } = useText();

  return (
    <div className="flex items-center gap-7 raised rounded-card p-6">
      {/* Without a poster, the room is for the titles to pick from. */}
      {title.poster !== null && (
        <div className="framed aspect-2/3 w-28 shrink-0 rounded-item bg-surface">
          <Poster file={title.poster} icon={'path' in title ? 'movies' : 'series'} />
        </div>
      )}
      <div className="min-w-0 flex-1">
        {title.year !== null && <p className="text-quiet text-lg">{title.year}</p>}
        <p ref={stateRef} role="status" tabIndex={-1} className="mt-1">
          {/* What TMDB said is gone with the key. The choice to keep a name is not. */}
          {hasKey || title.state === 'kept'
            ? t(`titlePage.states.${title.state}`)
            : t('home.keyText')}
        </p>
        <dl className="mt-5 grid grid-cols-[auto_1fr] gap-x-6 gap-y-2">
          <Fact name={t('titlePage.nameInFiles')}>{title.fileTitle}</Fact>
          {'path' in title ? (
            <Fact name={t('titlePage.file')}>{title.path}</Fact>
          ) : (
            <Fact name={t('series.seasons')}>{title.seasons.length}</Fact>
          )}
        </dl>
      </div>
    </div>
  );
}

type FactProps = {
  name: string;
  children: ReactNode;
};

function Fact({ name, children }: FactProps) {
  return (
    <>
      <dt className="text-quiet">{name}</dt>
      <dd dir="auto" className="text-left wrap-anywhere">
        {children}
      </dd>
    </>
  );
}
