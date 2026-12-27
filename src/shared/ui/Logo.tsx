import { useText } from '@/shared/text';

/** The mark is a placeholder until the real logo is chosen. */
export function Logo() {
  const { t } = useText();

  return (
    <div className="flex items-center gap-2.5">
      <svg viewBox="0 0 28 28" width={28} height={28} aria-hidden="true">
        <rect width="28" height="28" rx="8" fill="var(--color-main)" />
        <path d="M10 7 L20 14 L10 21Z" fill="var(--color-background)" />
      </svg>
      <span className="font-bold text-[23px] leading-7">{t('app.name')}</span>
    </div>
  );
}
