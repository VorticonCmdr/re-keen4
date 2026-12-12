declare module 'opl3/lib/opl3.js' {
  class OPL3 {
    constructor();
    write(array: number, address: number, data: number): void;
    read(output: Int16Array | Float32Array, seek?: number): Int16Array | Float32Array;
  }
  export default OPL3;
}
