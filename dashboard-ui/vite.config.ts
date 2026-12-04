import { defineConfig } from 'vitest/config'
import react from '@vitejs/plugin-react'
import { readdir, readFile, writeFile } from 'node:fs/promises'
import { createHash } from 'node:crypto'
import { fileURLToPath, URL } from 'node:url'

const EXPECTED_DIST_FILES = [
  'index.html',
  'pm-dashboard.css',
  'pm-dashboard.js',
]

export default defineConfig({
  base: '/assets/dashboard/',
  plugins: [
    react(),
    {
      name: 'verify-embedded-dashboard-assets',
      apply: 'build',
      async closeBundle() {
        const distPath = fileURLToPath(new URL('./dist', import.meta.url))
        const files = (await readdir(distPath)).sort()
        if (files.join('\n') !== EXPECTED_DIST_FILES.join('\n')) {
          throw new Error(
            `Embedded dashboard assets changed: expected ${EXPECTED_DIST_FILES.join(', ')}, received ${files.join(', ')}`,
          )
        }
        // Embedded filenames stay fixed, while URLs change with their contents
        // so existing immutable browser caches cannot retain a previous UI.
        const indexPath = `${distPath}/index.html`
        let html = await readFile(indexPath, 'utf8')
        for (const name of ['pm-dashboard.js', 'pm-dashboard.css']) {
          const digest = createHash('sha256')
            .update(await readFile(`${distPath}/${name}`))
            .digest('hex').slice(0, 12)
          html = html.replaceAll(`${name}"`, `${name}?v=${digest}"`)
        }
        await writeFile(indexPath, html)

      },
    },
  ],
  resolve: {
    alias: {
      '@': fileURLToPath(new URL('./src', import.meta.url)),
    },
  },
  build: {
    outDir: 'dist',
    emptyOutDir: true,
    cssCodeSplit: false,
    rolldownOptions: {
      output: {
        entryFileNames: 'pm-dashboard.js',
        assetFileNames: 'pm-dashboard[extname]',
        codeSplitting: false,
      },
    },
  },
  test: {
    environment: 'jsdom',
    setupFiles: './src/setup-tests.ts',
    css: true,
  },
})
