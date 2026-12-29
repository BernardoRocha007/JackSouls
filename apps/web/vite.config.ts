import { defineConfig } from 'vite';

export default defineConfig({
  server: {
    port: 5173,
    fs: {
      allow: ['../..'],
    },
    proxy: {
      '/ws': {
        target: 'ws://127.0.0.1:4000',
        ws: true,
      },
      '/health': {
        target: 'http://127.0.0.1:4000',
      },
    },
  },
  build: {
    target: 'es2022',
  },
});
