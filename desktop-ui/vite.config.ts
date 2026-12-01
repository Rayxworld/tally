import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

// Tauri serves bundled assets from its app origin on Android. Relative URLs
// avoid root-path resolution failures that can leave the WebView blank.
export default defineConfig({
  base: './',
  plugins: [react()],
})
