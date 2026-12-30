import { Channel, invoke } from '@tauri-apps/api/core';
import type { Problem } from './library';
import type { News } from './news';

// The same shapes are written in Rust in `src-tauri/src/messages`.

export type SyncState =
  | { state: 'running' }
  | {
      state: 'done';
      /** Seconds since 1970. */
      at: number;
    }
  | {
      state: 'failed';
      problem: Problem;
      /** The last one that worked, or `null` if none did yet. */
      at: number | null;
    };

/** The account on TrackIt that this computer uses. Without one, nothing is sent. */
export type Account =
  | {
      state: 'signedOut';
      /** TrackIt ended the sign-in, and not the viewer. */
      hasEnded: boolean;
    }
  | {
      /**
       * Another account was used on this computer. Nothing is synced until the viewer says
       * what to do with the progress that is here.
       */
      state: 'joining';
      email: string;
      /** The address of the account that was used before. */
      before: string;
    }
  | {
      state: 'signedIn';
      email: string;
      /** The viewer pressed the link in the email from TrackIt. */
      isVerified: boolean;
      sync: SyncState;
    };

export type AccountEvent =
  | { kind: 'account'; account: Account }
  /** A sync brought something new, so the library has to be loaded again. */
  | { kind: 'libraryChanged' }
  /** The viewer closes the window, and it stays open while they may lose codes. */
  | { kind: 'askBeforeClosing' }
  | { kind: 'news'; news: News }
  /** The viewer pressed a notification of Windows. */
  | { kind: 'openNotices' }
  /** The window was closed to near the clock, and shows again. */
  | { kind: 'openedAgain' };

/** Gives the account as it is now. Every change after that comes as an event. */
export function followAccount(onEvent: (event: AccountEvent) => void) {
  const events = new Channel<AccountEvent>(onEvent);
  return invoke<Account>('follow_account', { events });
}

/**
 * Opens TrackIt in the browser, and waits until the viewer is back. The new state comes as an
 * event. The answer is `false` if they gave up.
 */
export const signIn = () => invoke<boolean>('sign_in');

/** The viewer does not want to wait for the browser any more, so `signIn` answers. */
export const stopSigningIn = () => invoke<void>('stop_signing_in');

/** Gives new recovery codes, and the old ones stop working. They come only this once. */
export const newCodes = (password: string) => invoke<string[]>('new_codes', { password });

/** From now on the window closes without a question. */
export const codesAreSaved = () => invoke<void>('codes_are_saved');

/** Closes the window. What is not saved is gone. */
export const closeWithoutCodes = () => invoke<void>('close_without_codes');

/**
 * Says whether the progress of this computer is added to the account. If not, only what is
 * watched from now on is sent. What the account knows comes here in both cases.
 */
export const answerJoining = (add: boolean) => invoke<void>('answer_joining', { add });

/** Works without the internet too. */
export const signOut = () => invoke<void>('sign_out');

export const syncNow = () => invoke<void>('sync_now');

/** Opens TrackIt in the browser. The answer is whether the browser opened. */
export const openTrackIt = () => invoke<boolean>('open_trackit');
