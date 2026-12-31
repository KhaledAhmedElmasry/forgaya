import { Link } from 'react-router';
import tmdbLogo from '@/shared/assets/tmdb-logo.png';
import { useAppVersion } from '@/shared/bridge/appVersion';
import { useText } from '@/shared/text';
import { Part, Row } from './Part';
import { UpdateButtons, UpdateWords } from './Updates';

export function About() {
  const { t } = useText();
  const version = useAppVersion();

  return (
    <Part title={t('settings.aboutTitle')}>
      <Row
        name={version === null ? t('app.name') : t('settings.version', { version })}
        action={<UpdateButtons />}
      >
        <UpdateWords />
      </Row>
      <Row
        action={
          <Link
            to="/settings/licenses"
            draggable={false}
            className="text-quiet text-sm underline decoration-muted underline-offset-4 hover:text-text"
          >
            {t('settings.licenses')}
          </Link>
        }
      >
        <p className="text-quiet text-sm">{t('app.rights')}</p>
      </Row>
      <div className="flex items-center gap-5">
        <img src={tmdbLogo} alt="TMDB" width={90} height={12} draggable={false} />
        <p className="text-quiet text-sm">{t('tmdb.credit')}</p>
      </div>
    </Part>
  );
}
