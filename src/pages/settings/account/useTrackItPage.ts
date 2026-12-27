import { useState } from 'react';
import { openTrackItPage } from '@/shared/bridge/account';

/** Opens TrackIt in the browser, and remembers whether the browser did not open. */
export function useTrackItPage() {
  const [hasNoBrowser, setNoBrowser] = useState(false);

  const openPage = async (page: Parameters<typeof openTrackItPage>[0]) => {
    setNoBrowser(!(await openTrackItPage(page).catch(() => false)));
  };

  return { openPage, hasNoBrowser };
}
