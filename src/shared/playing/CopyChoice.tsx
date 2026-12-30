import type { Version } from '@/shared/bridge/library';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { Dialog } from '@/shared/ui/Dialog';
import { nameOfCopy, qualityOf } from './copies';

const MEGABYTE = 1024 ** 2;
const GIGABYTE = 1024 ** 3;

type CopyChoiceProps = {
  versions: Version[];
  onChoose: (version: Version) => void;
  onClose: () => void;
};

/** Asks which copy to play, and says what tells them apart. */
export function CopyChoice({ versions, onChoose, onClose }: CopyChoiceProps) {
  const { t } = useText();

  return (
    <Dialog title={t('playing.whichCopy')} onClose={onClose}>
      <ul className="mt-5 flex flex-col gap-3">
        {versions.map((version) => (
          <li key={version.path}>
            <button
              type="button"
              onClick={() => onChoose(version)}
              className="presses-little flex w-full flex-col gap-1 rounded-item border border-line bg-raised px-5 py-3 text-left hover:border-main"
            >
              <Facts version={version} />
              <span className="text-sm wrap-anywhere">
                {nameOfCopy(version.path, versions)}
              </span>
            </button>
          </li>
        ))}
      </ul>
      <div className="mt-6 flex justify-end">
        <Button look="second" onClick={onClose}>
          {t('playing.cancel')}
        </Button>
      </div>
    </Dialog>
  );
}

function Facts({ version: { path, size } }: { version: Version }) {
  const { t } = useText();
  const quality = qualityOf(path);

  return (
    <span className="flex gap-3 font-bold">
      {quality !== null && <span className="text-main">{quality}</span>}
      <span>
        {size >= GIGABYTE
          ? t('playing.gigabytes', { size: size / GIGABYTE })
          : t('playing.megabytes', { size: size / MEGABYTE })}
      </span>
    </span>
  );
}
