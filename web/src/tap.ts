/**
 * When a tap happened. Safari on iPhone can stamp a tap's click when the page handles it, not when
 * the finger touched, so a busy page made a double tap look slow. The touch keeps its own time.
 * Only a click that follows a lifted finger takes it: keys and a mouse keep the click's time.
 * When two taps wait for a busy page, the first click takes the second finger's time and the second
 * click keeps its own. So note when a box opened by the click's `timeStamp`, never by `tapTime`.
 */
export type Tap = { nativeEvent: Event; timeStamp: number };

/** Page scope, cleared by the next press or click: when a finger last left the screen. */
let lifted: number | null = null;
const times = new WeakMap<Event, number>();

// Capture on the window: these run before the handlers that ask. They last as long as the page.
addEventListener("pointerdown", () => (lifted = null), true);
addEventListener("touchend", (e) => (lifted = e.timeStamp), { capture: true, passive: true });
addEventListener(
  "click",
  (e) => {
    // A click from a key has no tap count.
    if (lifted !== null && e.detail > 0) times.set(e, Math.min(lifted, e.timeStamp));
    lifted = null;
  },
  true,
);

export const tapTime = (tap: Tap) => times.get(tap.nativeEvent) ?? tap.timeStamp;
