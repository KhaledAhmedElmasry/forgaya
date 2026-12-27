import { useAppVersion } from '@/shared/bridge/appVersion';
import { useText } from '@/shared/text';
import { Logo } from '@/shared/ui/Logo';

export function About() {
  const { t } = useText();
  const version = useAppVersion();

  return (
    <section aria-labelledby="about" className="flex flex-col gap-4">
      <h2 id="about" className="font-bold text-xl">
        {t('settings.aboutTitle')}
      </h2>
      <div className="flex items-center justify-between rounded-card bg-surface px-6 py-5">
        <Logo />
        <div className="text-right text-info text-sm">
          {version !== null && <p>{t('settings.version', { version })}</p>}
          <p>{t('app.rights')}</p>
        </div>
      </div>
    </section>
  );
}
