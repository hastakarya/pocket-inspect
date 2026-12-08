import type { IDevice, IPage } from '../types/device'

export const isUsable = (device: IDevice): boolean => device.state === 'device'

export const describeDevice = (device: IDevice): string => {
  if (isUsable(device)) {
    return `Connected · ${device.wireless ? 'Wi-Fi' : 'USB'}`
  }
  return device.state === 'unauthorized' ? 'Allow debugging on the phone' : 'Offline'
}

/** First letter of the page title for web pages; empty for chrome:// and other inner pages */
export const siteInitial = (page: IPage): string =>
  /^https?:/.test(page.url) ? (page.title.match(/[\p{L}\p{N}]/u)?.[0] ?? '').toUpperCase() : ''
