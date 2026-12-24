// Reading the record of a run. engine/src/recording.rs writes it and explains every column.

const KINDS = { i1: Int8Array, u1: Uint8Array, u2: Uint16Array, i4: Int32Array, u4: Uint32Array, f4: Float32Array, f8: Float64Array };
export const FINE = 64; // positions are kept in 64ths of a tile

export class Record {
  constructor(bytes) {
    const text = new TextDecoder(), head = new DataView(bytes.buffer, bytes.byteOffset);
    if (text.decode(bytes.subarray(0, 8)) !== "ISOSIM01") throw new Error("This file is not a recording of a run.");
    const size = head.getUint32(8, true);
    this.about = JSON.parse(text.decode(bytes.subarray(12, 12 + size)));
    this.bytes = bytes;
    const start = bytes.byteOffset + 12 + size;
    for (const [name, table] of Object.entries(this.about.tables)) {
      const t = (this[name] = { rows: table.rows });
      for (const [field, [kind, at, n]] of Object.entries(table.columns)) t[field] = new KINDS[kind](bytes.buffer, start + at, n);
    }
  }
}
