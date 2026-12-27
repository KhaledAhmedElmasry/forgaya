import { useLibrary } from '@/shared/library/LibraryContext';
import { useText } from '@/shared/text';
import { ButtonLink } from '@/shared/ui/Button';
import { Section } from '@/shared/ui/Section';
import { Banner } from './Banner';

export function HomePage() {
  const { t } = useText();

  return (
    <div className="flex min-h-full flex-col gap-8">
      <LibraryBanner />
      <Section title={t('home.continueTitle')}>
        <p className="rounded-item bg-surface px-6 py-5 text-info">
          {t('home.continueEmpty')}
        </p>
      </Section>
    </div>
  );
}

function LibraryBanner() {
  const { t } = useText();
  const { library, scan } = useLibrary();

  // Rust answers in a moment. Words that change at once would only flicker.
  if (library === undefined) {
    return <Banner title="" text="" />;
  }

  if (library === null) {
    return (
      <Banner title={t('home.emptyTitle')} text={t('home.emptyText')}>
        <ButtonLink to="/folders">{t('folders.choose')}</ButtonLink>
      </Banner>
    );
  }

  const isEmpty = library.movies.length + library.series.length === 0;
  return (
    <Banner
      title={
        isEmpty && scan.state === 'running'
          ? t('home.scanningTitle')
          : t('home.readyTitle')
      }
      text={t('home.readyText', {
        movies: library.movies.length,
        series: library.series.length,
      })}
    />
  );
}
