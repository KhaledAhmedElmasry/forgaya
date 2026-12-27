import { useState } from 'react';
import { type Problem, problemFrom } from '@/shared/bridge/library';

/** Runs one step at a time, and keeps what went wrong for the place that asked. */
export function useStep() {
  const [isBusy, setBusy] = useState(false);
  const [problem, setProblem] = useState<Problem | null>(null);

  const run = async (step: () => Promise<void>) => {
    if (isBusy) {
      return;
    }
    setBusy(true);
    setProblem(null);
    try {
      await step();
    } catch (thrown) {
      setProblem(problemFrom(thrown));
    } finally {
      setBusy(false);
    }
  };

  return { isBusy, problem, run, clearProblem: () => setProblem(null) };
}
