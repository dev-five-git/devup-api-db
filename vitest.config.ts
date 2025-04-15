import swc from 'rollup-plugin-swc'
import { defineConfig } from 'vitest/config'

export default defineConfig({
  plugins: [
    (swc as any).default({
      jsc: {
        parser: {
          syntax: 'typescript',
          // tsx: true, // If you use react
          dynamicImport: true,
          decorators: true,
        },
        target: 'es2021',
        transform: {
          decoratorMetadata: true,
        },
      },
    }),
  ],
  esbuild: false,
})
