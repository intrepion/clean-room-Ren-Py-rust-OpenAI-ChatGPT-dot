import { defineConfig } from 'astro/config';
export default defineConfig({
  output: 'static',
  ...(process.env.STORYLOOM_OUT_DIR ? {outDir:process.env.STORYLOOM_OUT_DIR} : {}),
  base: process.env.STORYLOOM_BASE || '/',
  trailingSlash: 'always',
  build: { inlineStylesheets: 'always' },
});
