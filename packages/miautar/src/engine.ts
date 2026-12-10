interface Exports {
  readonly memory: WebAssembly.Memory
  readonly miautar_alloc: (length: number) => number
  readonly miautar_free: (pointer: number, length: number) => void
  readonly miautar_call: (pointer: number, length: number) => bigint
}

export type Field = readonly [key: string, value: string]

export type Reply = { readonly ok: true; readonly value: string } | { readonly ok: false; readonly message: string }

export interface Engine {
  readonly call: (fields: ReadonlyArray<Field>) => Reply
}

const encoder = new TextEncoder()
const decoder = new TextDecoder()

const encode = (fields: ReadonlyArray<Field>): Uint8Array => {
  const parts = fields.map(([key, value]) => [encoder.encode(key), encoder.encode(value)] as const)
  const size = parts.reduce((total, [key, value]) => total + 8 + key.length + value.length, 0)
  const bytes = new Uint8Array(size)
  const view = new DataView(bytes.buffer)
  let at = 0
  for (const [key, value] of parts) {
    view.setUint32(at, key.length, true)
    bytes.set(key, at + 4)
    at += 4 + key.length
    view.setUint32(at, value.length, true)
    bytes.set(value, at + 4)
    at += 4 + value.length
  }
  return bytes
}

export const decodeBase64 = (text: string): Uint8Array => {
  const binary = atob(text)
  const bytes = new Uint8Array(binary.length)
  for (let i = 0; i < binary.length; i++) bytes[i] = binary.charCodeAt(i)
  return bytes
}

export const instantiate = (bytes: Uint8Array): Engine => {
  const instance = new WebAssembly.Instance(new WebAssembly.Module(bytes as Uint8Array<ArrayBuffer>), {})
  const exports = instance.exports as unknown as Exports
  return {
    call: (fields) => {
      const request = encode(fields)
      const pointer = exports.miautar_alloc(request.length) >>> 0
      new Uint8Array(exports.memory.buffer, pointer, request.length).set(request)
      const packed = BigInt.asUintN(64, exports.miautar_call(pointer, request.length))
      exports.miautar_free(pointer, request.length)
      const replyPointer = Number(packed >> 32n)
      const replyLength = Number(packed & 0xffffffffn)
      const reply = new Uint8Array(exports.memory.buffer, replyPointer, replyLength).slice()
      exports.miautar_free(replyPointer, replyLength)
      const text = decoder.decode(reply.subarray(1))
      return reply[0] === 0 ? { ok: true, value: text } : { ok: false, message: text }
    },
  }
}

export const encodeNumber = (value: number): string => {
  const view = new DataView(new ArrayBuffer(8))
  view.setFloat64(0, value)
  return `#${view.getBigUint64(0).toString(16).padStart(16, "0")}`
}

export const decodeNumber = (text: string): number => {
  const view = new DataView(new ArrayBuffer(8))
  view.setBigUint64(0, BigInt(`0x${text.replace(/^#/, "")}`))
  return view.getFloat64(0)
}
