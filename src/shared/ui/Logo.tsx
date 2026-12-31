import { useText } from '@/shared/text';
import { LogoMark } from './LogoMark';

export function Logo() {
  const { t } = useText();

  return (
    <div className="flex items-center gap-2.5">
      <LogoMark size={26} />
      <span className="title-part">{t('app.name')}</span>
    </div>
  );
}
