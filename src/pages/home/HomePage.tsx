import { useText } from '@/shared/text';
import { Banner } from './Banner';

export function HomePage() {
  const { t } = useText();

  return (
    <div className="flex min-h-full flex-col gap-8">
      <Banner title={t('home.emptyTitle')} text={t('home.emptyText')} />
      <section aria-labelledby="continue" className="flex flex-col gap-4">
        <h2 id="continue" className="font-bold text-xl">
          {t('home.continueTitle')}
        </h2>
        <p className="rounded-item bg-surface px-6 py-5 text-info">
          {t('home.continueEmpty')}
        </p>
      </section>
    </div>
  );
}
