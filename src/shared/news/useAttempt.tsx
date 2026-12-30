import { useState } from 'react';
import { type Problem, problemFrom } from '@/shared/bridge/library';
import { useProblemWords } from '@/shared/library/useProblemWords';
import { Notice } from '@/shared/ui/Notice';

/**
 * Changes something in the news, and says why if that did not work. Several can be on their
 * way at once, as when the viewer deletes one after the other.
 */
export function useAttempt() {
  const [problem, setProblem] = useState<Problem | null>(null);
  const words = useProblemWords();

  const attempt = async (change: Promise<void>) => {
    setProblem(null);
    try {
      await change;
    } catch (thrown) {
      setProblem(problemFrom(thrown));
    }
  };

  return {
    attempt,
    problem: problem && (
      <Notice kind="problem" role="alert">
        {words(problem)}
      </Notice>
    ),
  };
}
