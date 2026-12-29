import type { Problem } from '@/shared/bridge/library';
import { useProblemWords } from '@/shared/library/useProblemWords';
import { Notice } from '@/shared/ui/Notice';

/** Says what went wrong with the step that was just taken, if anything did. */
export function StepProblem({ problem }: { problem: Problem | null }) {
  const words = useProblemWords();

  return (
    problem && (
      <div className="max-w-2xl">
        <Notice kind="problem" role="alert">
          {words(problem)}
        </Notice>
      </div>
    )
  );
}
