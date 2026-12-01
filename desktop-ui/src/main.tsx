import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import './index.css'
import App from './App.tsx'
import MobileApp from './MobileApp.tsx'

const isAndroid = /Android/i.test(navigator.userAgent)

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    {isAndroid ? <MobileApp /> : <App />}
  </StrictMode>,
)
