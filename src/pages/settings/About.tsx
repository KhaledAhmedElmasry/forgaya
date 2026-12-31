import { Link } from 'react-router';
import tmdbLogo from '@/shared/assets/tmdb-logo.png';
import { useAppVersion } from '@/shared/bridge/appVersion';
import { useText } from '@/shared/text';
import { Logo } from '@/shared/ui/Logo';
import { Section } from '@/shared/ui/Section';
import { Updates } from './Updates';

export function About() {
  const { t } = useText();
  const version = useAppVersion();

  return (
    <Section isBeside title={t('settings.aboutTitle')}>
      <div className="flex flex-col gap-5 raised rounded-card p-6">
        <div className="flex items-center justify-between">
          <Logo />
          <div className="text-right text-quiet text-sm">
            {version !== null && <p>{t('settings.version', { version })}</p>}
            <p>{t('app.rights')}</p>
          </div>
        </div>
        <Updates />
        <div className="flex items-center gap-5 border-line border-t pt-5">
          <img src={tmdbLogo} alt="TMDB" width={90} height={12} draggable={false} />
          <p className="text-quiet text-sm">{t('tmdb.credit')}</p>
        </div>
        <Link
          to="/settings/licenses"
          draggable={false}
          className="self-start text-quiet text-sm hover:text-text"
        >
          {t('settings.licenses')}
        </Link>
      </div>
    </Section>
  );
}
