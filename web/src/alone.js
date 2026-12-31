/** What a worker would do without one, for pages that may not have any. It holds the page up a little. */
export function onThePage(works) {
  const port = { postMessage: (data) => worker.onmessage({ data }) };
  works(port);
  const worker = {
    postMessage: (data) => setTimeout(() => port.onmessage?.({ data })),
    terminate: () => (port.postMessage = port.onmessage = () => {}),
  };
  return worker;
}
