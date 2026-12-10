import { createApp } from 'vue'

import App from './App.vue'
import './styles/theme.css'
import './styles/layout.css'
import './styles/controls.css'
import { followTheme } from './utils/theme'
import SettingsView from './views/SettingsView.vue'

followTheme()
// The Settings window loads this same page with #settings
createApp(location.hash === '#settings' ? SettingsView : App).mount('#app')
