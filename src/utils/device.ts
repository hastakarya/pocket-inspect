import type { IDevice } from '../types/device'

export const isUsable = (device: IDevice): boolean => device.state === 'device'

export const describeDevice = (device: IDevice): string => {
  if (isUsable(device)) {
    return `Connected · ${device.wireless ? 'Wi-Fi' : 'USB'}`
  }
  return device.state === 'unauthorized' ? 'Allow debugging on the phone' : 'Offline'
}
