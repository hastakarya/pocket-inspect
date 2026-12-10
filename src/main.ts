import { createApp } from 'vue'

import App from './App.vue'
import './styles/theme.css'
import './styles/layout.css'
import './styles/controls.css'
import { followTheme } from './utils/theme'

followTheme()
createApp(App).mount('#app')
