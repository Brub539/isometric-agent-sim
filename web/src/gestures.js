// Dragging, pinching, scrolling and tapping on the island.

/** `act`: pan(dx, dy), zoom(factor, x, y) and tap(x, y), all in pixels of the canvas. */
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
    const other = [...fingers].find(([id]) => id !== e.pointerId)?.[1];
    if (other) {
      const reach = (p) => Math.hypot(p[0] - other[0], p[1] - other[1]) || 1;
      act.zoom(reach(now) / reach(before), (now[0] + other[0]) / 2, (now[1] + other[1]) / 2);
      moved = Infinity;
    } else {
      moved += Math.hypot(now[0] - before[0], now[1] - before[1]);
      if (moved > 6) act.pan(now[0] - before[0], now[1] - before[1]);
    }
    fingers.set(e.pointerId, now);
  };
  canvas.onpointerup = (e) => {
    fingers.delete(e.pointerId);
    if (moved <= 6) act.tap(...at(e));
  };
  canvas.onpointercancel = (e) => fingers.delete(e.pointerId);
  canvas.onwheel = (e) => {
    e.preventDefault();
    act.zoom(Math.exp(-e.deltaY * 0.0015), ...at(e));
  };
}
