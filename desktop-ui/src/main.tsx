import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import './index.css'
import App from './App.tsx'
import MobileApp from './MobileApp.tsx'

// Prefer the explicit build target: Android WebView user-agent strings can be
// customized or vary between devices. Keep UA detection as a local-dev fallback.
const isAndroidBuild = import.meta.env.VITE_TALLY_ANDROID === '1'
const isAndroid = isAndroidBuild || /Android/i.test(navigator.userAgent)

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    {isAndroid ? <MobileApp /> : <App />}
  </StrictMode>,
)
