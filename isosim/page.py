"""Serves the page from this folder, to this computer only."""
import functools
import http.server
import webbrowser
from pathlib import Path

PAGE = Path(__file__).resolve().parent.parent / "docs"


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *_):
        pass


def serve(port, browser=True):
    try:
        server = http.server.ThreadingHTTPServer(("127.0.0.1", port), functools.partial(Quiet, directory=str(PAGE)))
    except OSError:
        server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Quiet, directory=str(PAGE)))
    address = f"http://127.0.0.1:{server.server_port}/"
    print(f"The island is at {address}  (Ctrl+C to stop)")
    if browser:
        webbrowser.open(address)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print()
    finally:
        server.server_close()
