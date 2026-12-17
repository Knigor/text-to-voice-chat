import VueI18nPlugin from '@intlify/unplugin-vue-i18n/vite'
import tailwindcss from '@tailwindcss/vite'
import vue from '@vitejs/plugin-vue'
import path from 'node:path'
import process from 'node:process'
import { defineConfig } from 'vite'

const host = process.env.TAURI_DEV_HOST
const platform = process.env.TAURI_ENV_PLATFORM ?? process.platform

export default defineConfig({
    define: {
        'import.meta.env.DESKTOP_PLATFORM': JSON.stringify(platform),
    },
    plugins: [
        vue(),
        tailwindcss(),
        VueI18nPlugin({ include: path.resolve(import.meta.dirname, 'src/i18n/*.json') }),
    ],
    resolve: {
        alias: {
            '@': path.resolve(import.meta.dirname, 'src'),
            '@lib': path.resolve(import.meta.dirname, 'src/lib'),
        },
    },
    clearScreen: false,
    server: {
        port: 1420,
        strictPort: true,
        host: host || false,
        hmr: host ? {
            protocol: 'ws',
            host,
            port: 1421
        } : undefined,
        watch: {
            ignored: ['**/src-tauri/**'],
        },
    },
})
