export type TPairingStatus =
  | { state: 'waiting' }
  | { state: 'pairing' }
  | { state: 'connected', address: string }
  | { state: 'paired', host: string }
  | { state: 'failed', message: string }

export type TPairingState = TPairingStatus['state']
