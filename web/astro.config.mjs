import { defineConfig } from 'astro/config';
export default defineConfig({
  output: 'static',
  base: process.env.STORYLOOM_BASE || '/',
  trailingSlash: 'always',
  build: { inlineStylesheets: 'always' },
});
