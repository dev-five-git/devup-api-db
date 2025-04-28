import react from '@vitejs/plugin-react-swc'
import { defineConfig } from 'vitest/config'

export default defineConfig({
  plugins: [
    react({
      useAtYourOwnRisk_mutateSwcOptions: (options) => {
        options.jsc = {
          parser: {
            syntax: 'typescript',
            tsx: true,
            dynamicImport: true,
            decorators: true,
          },
          transform: {
            decoratorMetadata: true,
          },
        }
      },
    }),
  ],
  // esbuild: false,
})
