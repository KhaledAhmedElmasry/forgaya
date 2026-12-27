import type { ReactNode } from 'react';
import { Link } from 'react-router';
import type { Title } from '@/shared/bridge/library';
import { useLibrary } from '@/shared/library/LibraryContext';
import { linkToMatch, titlesToFix } from '@/shared/library/titles';
import { useText } from '@/shared/text';
import { EmptyState } from '@/shared/ui/EmptyState';
import { Page } from '@/shared/ui/Page';
import { Section } from '@/shared/ui/Section';

/** The titles and files that no rule could place, and the places that failed. */
export function HelpPage() {
  const { t } = useText();
  const { library, scan } = useLibrary();

  if (library === undefined) {
    return null;
  }

  const titles = library ? titlesToFix(library) : [];
  const files = library?.unclear ?? [];
  const unreadable = scan.state === 'done' ? scan.check.unreadable : [];

  return (
    <Page title={t('help.title')}>
      {titles.length > 0 && (
        <Section title={t('count.titles', { count: titles.length })}>
          <List>
            {titles.map((title) => (
              <TitleRow key={linkToMatch(title.key)} title={title} />
            ))}
          </List>
        </Section>
      )}
      {files.length > 0 && (
        <Section title={t('count.files', { count: files.length })}>
          <List>
            {files.map(({ path, reason }) => (
              <li key={path} className="px-6 py-4">
                <p className="wrap-anywhere">{path}</p>
                <p className="mt-0.5 text-info text-sm">{t(`help.unclear.${reason}`)}</p>
              </li>
            ))}
          </List>
        </Section>
      )}
      {unreadable.length > 0 && (
        <Section title={t('help.unreadableTitle', { count: unreadable.length })}>
          <List>
            {unreadable.map((path) => (
              <li key={path} className="px-6 py-4 wrap-anywhere">
                {path}
              </li>
            ))}
          </List>
        </Section>
      )}
      {titles.length + files.length + unreadable.length === 0 && (
        <EmptyState
          icon="search"
          title={t('help.emptyTitle')}
          text={t('help.emptyText')}
        />
      )}
    </Page>
  );
}

function List({ children }: { children: ReactNode }) {
  return <ul className="overflow-hidden rounded-card bg-surface">{children}</ul>;
}

function TitleRow({ title }: { title: Title }) {
  const { t } = useText();

  return (
    <li>
      <Link
        to={linkToMatch(title.key)}
        draggable={false}
        className="group block px-6 py-4 hover:bg-raised"
      >
        <span dir="auto" className="font-bold wrap-anywhere">
          {title.fileTitle}
        </span>
        <span className="ml-3 text-info text-sm group-hover:text-text">
          {t(`help.${title.key.kind}`)}
        </span>
        <span className="mt-0.5 block text-info text-sm group-hover:text-text">
          {title.state === 'unsure' ? t('help.unsure') : t('help.notFound')}
        </span>
      </Link>
    </li>
  );
}
