import path from 'path'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'
import { VitePWA } from 'vite-plugin-pwa'
import { inspectAttr } from 'kimi-plugin-inspect-react'

export default defineConfig({
  base: './',
  plugins: [
    inspectAttr(),
    react(),
    VitePWA({
      registerType: 'autoUpdate',
      includeAssets: ['fonts/*.woff', 'icons/*.png'],
      manifest: {
        name: 'P_Logic 命题逻辑证明练习',
        short_name: 'P_Logic',
        description: '阅读教材并逐行练习命题逻辑形式证明。',
        theme_color: '#fafafa',
        background_color: '#fafafa',
        display: 'standalone',
        start_url: './',
        icons: [
          { src: 'icons/icon-192.png', sizes: '192x192', type: 'image/png' },
          { src: 'icons/icon-512.png', sizes: '512x512', type: 'image/png' },
          { src: 'icons/icon-maskable-512.png', sizes: '512x512', type: 'image/png', purpose: 'maskable' },
        ],
      },
      workbox: {
        globPatterns: ['**/*.{js,css,woff,woff2,png,svg,ico}'],
        navigateFallback: undefined,
        runtimeCaching: [{ urlPattern: ({ request }) => request.mode === 'navigate', handler: 'NetworkOnly' }],
      },
    }),
  ],
  server: { port: 8000 },
  resolve: { alias: { '@': path.resolve(__dirname, './src') } },
})
