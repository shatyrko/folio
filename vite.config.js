import { defineConfig } from 'vite';
import vue from '@vitejs/plugin-vue';

export default defineConfig({
  plugins: [vue()],
  clearScreen: false,
  server: {
    port: 1431,
    strictPort: true,
    host: '127.0.0.1',
    watch: { ignored: ['**/src-tauri/**', '**/crates/**', '**/target/**'] },
    // in a browser: the engine of `cargo run -p folio-core --example serve`
    proxy: { '/api': `http://127.0.0.1:${process.env.FOLIO_PORT ?? 1432}` },
  },
});
