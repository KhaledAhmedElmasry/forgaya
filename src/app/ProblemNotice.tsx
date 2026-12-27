import type { Problem } from '@/shared/bridge/library';
import { useLibrary } from '@/shared/library/LibraryContext';
import { useText } from '@/shared/text';

/** Says on every page what went wrong with the folders, until a scan works. */
export function ProblemNotice() {
  const { scan } = useLibrary();
  const words = useProblemWords();

  if (scan.state !== 'failed') {
    return null;
  }
  return (
    <p
      role="alert"
      className="mb-6 rounded-item border border-line bg-surface px-6 py-4 wrap-anywhere"
    >
      {words(scan.problem)}
    </p>
  );
}

function useProblemWords() {
  const { t } = useText();

  return (problem: Problem) => {
    switch (problem.kind) {
      case 'folderMissing':
        return t('problems.folderMissing', { path: problem.path });
      case 'folderUnreadable':
        return t('problems.folderUnreadable', { path: problem.path });
      case 'sameFolder':
        return t('problems.sameFolder');
      case 'noFolders':
        return t('problems.noFolders');
      case 'savedDataUnusable':
        return t('problems.savedDataUnusable', { details: problem.details });
      case 'fault':
        return t('problems.fault', { details: problem.details });
    }
  };
}
