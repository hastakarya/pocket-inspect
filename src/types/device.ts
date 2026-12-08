export interface IDevice {
  serial: string
  name: string
  /** adb's state: `device` when usable, else `offline`, `unauthorized` and the like */
  state: string
  wireless: boolean
}

export interface IPage {
  id: string
  title: string
  url: string
  /** Missing while another DevTools window is attached to the page */
  devtoolsUrl: string | null
}
