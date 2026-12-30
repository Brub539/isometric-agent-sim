// Dragging, turning, pinching, scrolling and tapping on the island.

const STILL = 6; // pixels that a finger may stray in a tap
const TURN = 0.006; // radians for a pixel
const NOTCH = 0.0015; // of zoom for a pixel of the wheel

/**
 * One finger or the left button moves the island. Two fingers pinch, turn it around their middle and,
 * moved up or down together, tilt it; so does the right button, or the left one with a key held.
 * `act`: pan(from, to), zoom(factor, x, y), turn(around, over) and tap(x, y), in pixels and radians.
 */
export function gestures(canvas, act) {
  const fingers = new Map();
  let moved = 0;
  const at = (e) => {
    const box = canvas.getBoundingClientRect();
    return [e.clientX - box.left, e.clientY - box.top];
  };
  canvas.onpointerdown = (e) => {
    canvas.setPointerCapture(e.pointerId);
    if (!fingers.size) moved = 0;
    fingers.set(e.pointerId, at(e));
  };
  canvas.onpointermove = (e) => {
    const before = fingers.get(e.pointerId);
    if (!before) return;
    const now = at(e);
    const [dx, dy] = [now[0] - before[0], now[1] - before[1]];
    const other = [...fingers].find(([id]) => id !== e.pointerId)?.[1];
    if (other) {
      two(before, now, other, act);
      moved = Infinity;
    } else {
      moved += Math.hypot(dx, dy);
      if (moved > STILL && turning(e)) act.turn(-dx * TURN, dy * TURN);
      else if (moved > STILL) act.pan(before, now);
    }
    fingers.set(e.pointerId, now);
  };
  canvas.onpointerup = (e) => {
    if (fingers.delete(e.pointerId) && moved <= STILL && !turning(e)) act.tap(...at(e));
  };
  canvas.onpointercancel = (e) => fingers.delete(e.pointerId);
  canvas.oncontextmenu = (e) => e.preventDefault();
  canvas.onwheel = (e) => {
    e.preventDefault();
    act.zoom(Math.exp(-e.deltaY * NOTCH), ...at(e));
  };
}

const turning = (e) => e.button === 2 || (e.buttons & 2) > 0 || e.shiftKey || e.ctrlKey || e.altKey;

/** One of two fingers moves: what that does to the distance, the angle and the middle between them. */
function two(before, now, other, act) {
  const arm = (p) => [p[0] - other[0], p[1] - other[1]];
  const [a, b] = [arm(before), arm(now)];
  const middle = [(now[0] + other[0]) / 2, (now[1] + other[1]) / 2];
  act.zoom((Math.hypot(...b) || 1) / (Math.hypot(...a) || 1), ...middle);
  const twist = Math.atan2(a[0] * b[1] - a[1] * b[0], a[0] * b[0] + a[1] * b[1]);
  act.turn(twist, ((now[1] - before[1]) / 2) * TURN);
}
