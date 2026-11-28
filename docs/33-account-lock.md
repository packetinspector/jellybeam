# 33 — Account lock

A saved account can carry a D-pad pattern. A locked account is shown only
after its pattern has been entered. The lock hides the account on the screen;
it does not protect the server or the token (§2).

## 1. The rule

- **One rule:** a locked account is shown only after its pattern was entered
  since the app last came to the screen. Cold start on it, a return to the app,
  a drawer switch to it, and removing the active account so the next one is
  locked all ask.
- **Left the screen** means no Activity of ours is started. The player and
  picture-in-picture keep the app on the screen, so they do not relock. The
  screensaver takes the app off the screen, so it relocks. A display or
  configuration change does not.
- **Unlock ends** when the app leaves the screen or you switch to another
  account, whichever comes first.
- **Pattern:** 4 to 12 presses of Up, Down, Left, Right. The lock screen
  checks the entry from the 4th press on (§4). Back on the lock screen always
  leaves and never deletes a press, since an editable tail would buy free
  checks. When setting, OK ends each entry from 4 presses up, and Back deletes
  the last press or, on an empty pad, leaves.
- **Set** from Manage Servers, on any unlocked account: enter the pattern, then
  enter it again. A mismatch starts over with a note.
- **Remove** from the same place, on the active, shown account only. It asks for
  no pattern, because the account is already open. A locked inactive account
  says to switch to it first.
- **Signing in again** to a locked account (password or Quick Connect) keeps its
  lock. A server password never removes a pattern.
- **Forgot the pattern:** Remove server in Manage Servers needs no pattern.
  Adding the server back is a normal sign-in. There is no other recovery.

## 2. Storage

- The pattern is stored as a salted SHA-256 on the saved account in the core's
  account list, with the miss count and wait of §3. The pattern itself is
  never stored, logged or returned.
- Honest limit: there are only 4^4 to 4^12 patterns, so the hash cannot resist
  offline guessing by someone who can read the file. The hash keeps the pattern
  out of plain text. The file is app-private, beside the token.
- The core tells the app whether an account is locked, never the salt, the
  hash or the pattern's length.

## 3. Backoff

- The check of an entry's first 4 presses starts the entry. It first counts the
  previous entry as one miss if that entry never came right, so a wrong entry
  counts once, when the next one starts. The checks of 5 to 12 presses are
  free, and only inside a started entry; without one they check nothing.
- Four wrong entries are free. Each miss after that starts a wait: 30 s, 1 min,
  2 min, then 5 min for every further miss.
- While a wait runs, no entry can start, so no pattern opens, the right one
  included. The countdown shows from the first try after the lock screen
  opens; before that try a saved wait still blocks the core, which answers
  with the time left.
- The wait and the miss count are saved with the account, so a force-stop does
  not clear them. A right pattern resets both.
- The wait is wall-clock time, so it is a speed bump, not a guarantee. A wait
  longer than 5 min from now is cut to 5 min, so a clock moved back cannot lock
  an account out.
- Back always leaves the lock screen, during a wait too. The wait stays.

## 4. The lock screen

- The jelly mascot holding a padlock, dimmed while the pad is not focused, over
  the caption "Enter your pattern with the arrows on your remote". There are no
  dots, since they would show the length. A press never shows which direction
  it was: each press squashes the mascot, and the mascot tilts left and right
  alternately by press count, not by direction.
- From the 4th press, every press checks the entry so far, up to 12. Presses
  keep coming while a check runs and are checked one at a time, in order. A
  wrong check shows nothing and the entry goes on; the right one opens at any
  length.
- An entry ends when a wait meets it at its start (its 4-press check), a check
  fails, OK is pressed, 2 s pass with no press, or its 12-press check is wrong.
  A wait shakes, holds input and shows its countdown; a failed check holds
  30 s the same way, so a fault never opens. On OK, a pause or 12 presses the
  checks already queued still answer; if none opened and no press came since,
  an entry of 4 presses or more shakes with "That's not the pattern", which
  stays 2.5 s or until the next press, and a shorter one shows the "at least 4
  presses" hint. A check that answers after its entry ended never touches an
  entry already being typed, except that the right pattern always opens.
- Success hops the mascot, then the account shows.
- Setting shows dots and the instruction "Press any 4 to 12 arrows, then press
  OK", then "Press the same arrows in the same order, then press OK".
- Back leaves. From a drawer switch it returns to the previous account and
  screen with no switch. From a cold start, a return or a removal there is no
  previous account, so Back follows the root rule: press again to exit.
- OK before the 4th press (an empty pad included) drops those presses and moves
  to Other servers (Manage servers); the prompt says so. Other servers is hidden when
  there is only one account, and a switch excludes the account you came from.
- A drawer pick of a locked account asks for the pattern before switching.
  Back means no switch and nothing resets.
- A locked account stays in the drawer with its name verbatim. Manage Servers
  marks it Locked.
- While the active account is locked, recent apps shows no picture of the app
  (Android 13 and later).

## 5. Remote control, Watch Together, external intents

- Remote Play (docs/31) and an external PLAY intent play. The lock guards what
  the app shows, and both come from someone already signed in or already
  holding the item. Leaving the player lands on the lock screen.
- Remote DisplayContent opens a library or detail, which is browsing. It drops
  with the usual drop line while the lock screen is up (docs/31 §4.3).
- An external OPEN_DETAIL lands under the lock screen and shows after unlock.
- A Watch Together group keeps running.
- Background music and the system Now Playing card keep showing.

## 6. Idle cost

With no locked account, nothing new runs: one field write when the app leaves
the screen, one read of the restored account's lock flag, and no timers or
requests. The lock screen and pad compose only while shown. The countdown runs
only while a wait is showing.
