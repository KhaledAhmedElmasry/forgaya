import type { Problem } from '@/shared/bridge/library';
import { useProblemWords } from '@/shared/library/useProblemWords';

/** Says what went wrong with the step that was just taken, if anything did. */
export function StepProblem({ problem }: { problem: Problem | null }) {
  const words = useProblemWords();

  return (
    problem && (
      <p role="alert" className="max-w-2xl wrap-anywhere">
        {words(problem)}
      </p>
    )
  );
}
