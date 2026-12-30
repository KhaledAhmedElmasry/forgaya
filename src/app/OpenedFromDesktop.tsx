import { useEffect, useRef } from 'react';
import { useNavigate } from 'react-router';
import { useNews } from '@/shared/news/NewsContext';

/** Opens the notifications when the viewer pressed one of Windows. */
export function OpenedFromDesktop() {
  const { timesOpened } = useNews();
  const known = useRef(timesOpened);
  const navigate = useNavigate();

  useEffect(() => {
    if (known.current !== timesOpened) {
      known.current = timesOpened;
      navigate('/notifications');
    }
  }, [timesOpened, navigate]);

  return null;
}
