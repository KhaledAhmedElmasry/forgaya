import { useEffect, useState } from 'react';

/** After so long without a letter, in milliseconds, nobody is typing any more. */
const PAUSE = 2000;

/** Whether the viewer is typing in a box now. */
export function useIsTyping() {
  const [isTyping, setIsTyping] = useState(false);

  useEffect(() => {
    let pause: ReturnType<typeof setTimeout> | undefined;
    const typed = () => {
      setIsTyping(true);
      clearTimeout(pause);
      pause = setTimeout(() => setIsTyping(false), PAUSE);
    };
    document.addEventListener('input', typed);
    return () => {
      clearTimeout(pause);
      document.removeEventListener('input', typed);
    };
  }, []);

  return isTyping;
}
