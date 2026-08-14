"""Single source of truth for this frame's pygame events.

`pygame.event.get()` is *destructive*: it drains the queue, so whichever caller
runs first consumes each event permanently and later callers never see it.

This project previously had two independent pumps — one in the main event
handler (which owns QUIT and Alt+F4) and one inside the sidebar renderer (which
owns scrollbar input). Because the sidebar's pump ran during drawing, it would
sometimes swallow the QUIT event, and the window's close button would silently
do nothing. Mouse-wheel input raced the same way.

The fix is structural rather than defensive: **the main loop is the only caller
of `pygame.event.get()`.** It publishes the frame's events here, and every other
consumer reads the same buffered list. No event is consumed twice and none is
lost.

Ordering requirement: `set_frame_events()` must be called once per frame, before
anything draws. `main.py` satisfies this by calling `handle_events()` at the top
of the loop.
"""

_frame_events = []


def set_frame_events(events):
    """Publish this frame's events. Call once per frame, from the main pump only."""
    global _frame_events
    _frame_events = list(events)


def get_frame_events():
    """Read this frame's events. Non-destructive — safe to call from any consumer."""
    return _frame_events
