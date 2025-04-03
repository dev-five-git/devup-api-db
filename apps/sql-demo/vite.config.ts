import { defineConfig } from 'vite'

export default defineConfig({
  build: {
    rollupOptions: {
      onwarn: (warning) => {
        if (warning.code === 'MODULE_LEVEL_DIRECTIVE') {
          return
        }
      },
      external: (source) => {
        return !(source.includes('src') || source.startsWith('.'))
      },

      output: {
        dir: 'dist',
        preserveModules: true,
        preserveModulesRoot: 'src',

        exports: 'named',
        assetFileNames({ name }) {
          return name?.replace(/^src\//g, '') ?? ''
        },
      },
    },
    lib: {
      formats: ['es'],
      entry: {
        index: 'src/index.ts',
      },
    },
    outDir: 'dist',
    target: 'esnext',
  },
})
