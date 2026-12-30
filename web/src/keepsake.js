// What the page remembers of its trainings from one visit to the next. A page that may not store anything
// forgets it when it closes, and says so.

const pack = (numbers) => {
  const bytes = new Uint8Array(numbers.buffer, numbers.byteOffset, numbers.byteLength);
  let text = "";
  for (let k = 0; k < bytes.length; k += 8192) text += String.fromCharCode(...bytes.subarray(k, k + 8192));
  return btoa(text);
};
const unpack = (text) => new Float32Array(Uint8Array.from(atob(text), (c) => c.charCodeAt(0)).buffer);

export class Keepsake {
  /** `kind` changes with the build of the brains, so that no old one is mistaken for one of today's. */
  constructor(kind) {
    this.kind = `isosim ${kind}`;
    this.works = this.write("test", 1);
  }

  /** Says whether it is stored now. */
  write(name, what) {
    try {
      const state = what?.state && pack(what.state);
      localStorage.setItem(`${this.kind} ${name}`, JSON.stringify(state ? { ...what, state } : what));
      return true;
    } catch {
      return false;
    }
  }

  read(name) {
    try {
      const what = JSON.parse(localStorage.getItem(`${this.kind} ${name}`));
      if (!what?.state) return what;
      const state = unpack(what.state);
      return state.every(Number.isFinite) ? { ...what, state } : null;
    } catch {
      return null;
    }
  }
}
