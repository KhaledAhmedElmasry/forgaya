import { useText } from '@/shared/text';
import { LogoMark } from './LogoMark';

export function Logo() {
  const { t } = useText();

  return (
    <div className="flex items-center gap-2.5">
      <LogoMark size={30} />
      <span className="font-bold text-[23px] leading-7">{t('app.name')}</span>
    </div>
  );
}
