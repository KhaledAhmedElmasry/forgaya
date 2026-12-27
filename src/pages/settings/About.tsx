import { useAppVersion } from '@/shared/bridge/appVersion';
import { useText } from '@/shared/text';
import { Logo } from '@/shared/ui/Logo';
import { Section } from '@/shared/ui/Section';

export function About() {
  const { t } = useText();
  const version = useAppVersion();

  return (
    <Section title={t('settings.aboutTitle')}>
      <div className="flex items-center justify-between rounded-card bg-surface px-6 py-5">
        <Logo />
        <div className="text-right text-info text-sm">
          {version !== null && <p>{t('settings.version', { version })}</p>}
          <p>{t('app.rights')}</p>
        </div>
      </div>
    </Section>
  );
}
