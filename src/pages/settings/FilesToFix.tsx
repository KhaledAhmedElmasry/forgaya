import type { UnclearFile } from '@/shared/bridge/library';
import { useLibrary } from '@/shared/library/LibraryContext';
import { useText } from '@/shared/text';
import { Section } from '@/shared/ui/Section';

type FilesToFixProps = {
  unclear: UnclearFile[];
};

/** The files that no rule could place, and the places that could not be read. */
export function FilesToFix({ unclear }: FilesToFixProps) {
  const { t } = useText();
  const { scan } = useLibrary();
  const unreadable = scan.state === 'done' ? scan.check.unreadable : [];

  return (
    <>
      {unclear.length > 0 && (
        <Section title={t('settings.unclearTitle', { count: unclear.length })}>
          <ul className="flex flex-col gap-4 rounded-card bg-surface px-6 py-5">
            {unclear.map(({ path, reason }) => (
              <li key={path}>
                <p className="wrap-anywhere">{path}</p>
                <p className="mt-0.5 text-info text-sm">
                  {t(`settings.unclear.${reason}`)}
                </p>
              </li>
            ))}
          </ul>
        </Section>
      )}
      {unreadable.length > 0 && (
        <Section title={t('settings.unreadableTitle', { count: unreadable.length })}>
          <ul className="flex flex-col gap-2 rounded-card bg-surface px-6 py-5">
            {unreadable.map((path) => (
              <li key={path} className="wrap-anywhere">
                {path}
              </li>
            ))}
          </ul>
        </Section>
      )}
    </>
  );
}
