import { useLibrary } from '@/shared/library/LibraryContext';
import { useProblemWords } from '@/shared/library/useProblemWords';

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
