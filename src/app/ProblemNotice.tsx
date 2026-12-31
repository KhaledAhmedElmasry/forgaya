import { useLibrary } from '@/shared/library/LibraryContext';
import { useProblemWords } from '@/shared/library/useProblemWords';
import { Notice } from '@/shared/ui/Notice';

/** Says on every page what went wrong with the folders, until a scan works. */
export function ProblemNotice() {
  const { scan } = useLibrary();
  const words = useProblemWords();

  if (scan.state !== 'failed') {
    return null;
  }
  return (
    <div className="beside-search mb-6 raised rounded-item px-6 py-4">
      <Notice kind="problem" role="alert">
        {words(scan.problem)}
      </Notice>
    </div>
  );
}
