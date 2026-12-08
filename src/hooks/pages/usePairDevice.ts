interface IUsePairDevice {
  qrPayload: string
}

// 32 symbols so a random byte maps to one without modulo bias
const ALPHABET = 'abcdefghijklmnopqrstuvwxyz234567'

const randomString = (length: number): string =>
  Array.from(crypto.getRandomValues(new Uint8Array(length)), (byte) => ALPHABET[byte % 32]).join('')

const usePairDevice = (): IUsePairDevice => {
  // Android's "Pair device with QR code" reads this payload, then advertises service S over mDNS
  // shortcut: made in the UI for now; move to Rust when adb pairing lands, since adb pair needs P
  const qrPayload = `WIFI:T:ADB;S:wd-${randomString(10)};P:${randomString(12)};;`

  return { qrPayload }
}

export default usePairDevice
