import { useEffect, useState } from 'react';

/** How often the words are looked at again, in milliseconds. */
const LOOK_EVERY = 10_000;

/** The time, which goes on while it shows. */
export function useNow() {
  const [now, setNow] = useState(Date.now);

  useEffect(() => {
    const clock = setInterval(() => setNow(Date.now()), LOOK_EVERY);
    return () => clearInterval(clock);
  }, []);

  return now;
}
