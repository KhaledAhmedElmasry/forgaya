import type { ReactNode } from 'react';
import { Navigate, useParams, useSearchParams } from 'react-router';
import type { Movie, Series, TitleKind } from '@/shared/bridge/library';
import { HelpLink } from '@/shared/library/HelpLink';
import { useLibrary } from '@/shared/library/LibraryContext';
import { Poster } from '@/shared/library/Poster';
import { findTitle, linkToTitle, needsHelp } from '@/shared/library/titles';
import { useText } from '@/shared/text';
import { BackLink } from '@/shared/ui/BackLink';
import { ButtonLink } from '@/shared/ui/Button';
import { Page } from '@/shared/ui/Page';
import { TitleSearch } from './TitleSearch';

type TitlePageProps = {
  kind: TitleKind;
};

/** What Forgaya knows about one title, and where a wrong match is put right. */
export function TitlePage({ kind }: TitlePageProps) {
  const { t } = useText();
  const { name = '' } = useParams();
  const [search] = useSearchParams();
  const { library, hasKey } = useLibrary();

  if (library === undefined || hasKey === undefined) {
    return null;
  }

  const year = search.has('year') ? Number(search.get('year')) : null;
  const title = library && findTitle(library, { kind, name, year });
  if (!title) {
    return <Navigate to={kind === 'movie' ? '/movies' : '/series'} replace />;
  }

  return (
    <Page title={title.title}>
      {kind === 'movie' ? (
        <BackLink to="/movies">{t('movies.all')}</BackLink>
      ) : (
        <BackLink to="/series">{t('titlePage.allSeries')}</BackLink>
      )}
      <Facts title={title} />
      {!needsHelp(title) && <HelpAfterThis state={title.state} />}
      {hasKey ? (
        <TitleSearch key={linkToTitle(title.key)} title={title} />
      ) : (
        <p>
          <ButtonLink to="/settings">{t('tmdb.add')}</ButtonLink>
        </p>
      )}
    </Page>
  );
}

/** Only who came to help with one is asked for the next. */
function HelpAfterThis({ state }: Pick<Movie, 'state'>) {
  return state === 'picked' || state === 'kept' ? <HelpLink isAfterOne /> : null;
}

function Facts({ title }: { title: Movie | Series }) {
  const { t } = useText();

  return (
    <div className="flex items-start gap-7">
      <div className="aspect-2/3 w-36 shrink-0 overflow-hidden rounded-card border border-line bg-surface">
        <Poster file={title.poster} icon={'path' in title ? 'movies' : 'series'} />
      </div>
      <div className="min-w-0">
        {title.year !== null && <p className="text-info text-lg">{title.year}</p>}
        <p role="status" className="mt-1">
          {t(`titlePage.states.${title.state}`)}
        </p>
        <dl className="mt-5 grid grid-cols-[auto_1fr] gap-x-6 gap-y-2">
          <Fact name={t('titlePage.nameInFiles')}>{title.fileTitle}</Fact>
          {'path' in title ? (
            <Fact name={t('titlePage.file')}>{title.path}</Fact>
          ) : (
            <Fact name={t('titlePage.seasons')}>{title.seasons.length}</Fact>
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
      <dt className="text-info">{name}</dt>
      <dd className="wrap-anywhere">{children}</dd>
    </>
  );
}
