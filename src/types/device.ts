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
  faviconUrl: string | null
  /** On the phone's screen right now */
  active: boolean
}

/** The pages of one app on the phone: Chrome, or an app showing pages in a WebView */
export interface IPageGroup {
  /** "Chrome", else the app's package name */
  app: string
  webview: boolean
  pages: IPage[]
}

export interface IMirrorStopped {
  serial: string
  error: string | null
}
