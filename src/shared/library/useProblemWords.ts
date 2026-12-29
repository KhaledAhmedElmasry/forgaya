import type { Problem } from '@/shared/bridge/library';
import { useText } from '@/shared/text';

/** Puts what went wrong in words for the viewer. */
export function useProblemWords() {
  const { t } = useText();

  return (problem: Problem) => {
    switch (problem.kind) {
      case 'folderMissing':
        return t('problems.folderMissing', { path: problem.path });
      case 'folderUnreadable':
        return t('problems.folderUnreadable', { path: problem.path });
      case 'savedDataUnusable':
        return t('problems.savedDataUnusable', { details: problem.details });
      case 'keyStoreUnusable':
        return t('problems.keyStoreUnusable', { details: problem.details });
      case 'tmdbStrange':
        return t('problems.tmdbStrange', { details: problem.details });
      case 'vlcFailed':
        return t('problems.vlcFailed', { details: problem.details });
      case 'videoMissing':
        return t('problems.videoMissing', { path: problem.path });
      case 'accountRefused':
        return problem.details === ''
          ? t('problems.accountRefusedOnly')
          : t('problems.accountRefused', { details: problem.details });
      case 'trackitStrange':
        return t('problems.trackitStrange', { details: problem.details });
      case 'updatesStrange':
        return t('problems.updatesStrange', { details: problem.details });
      case 'updateFailed':
        return t('problems.updateFailed', { details: problem.details });
      case 'fault':
        return t('problems.fault', { details: problem.details });
      default:
        return t(`problems.${problem.kind}`);
    }
  };
}
