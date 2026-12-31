import type { UpdateProgress as Progress } from '@/shared/bridge/updates';
import { useText } from '@/shared/text';

/** Says how far the download is, and at its end that Forgaya closes. */
export function UpdateProgress({ done, total }: Progress) {
  const { t } = useText();

  const words = () => {
    if (total === null || total === 0) {
      return t('updates.downloading');
    }
    return done >= total
      ? t('updates.closing')
      : t('updates.downloadingPart', { percent: Math.floor((done / total) * 100) });
  };
  return (
    <p role="status" className="text-quiet">
      {words()}
    </p>
  );
}
