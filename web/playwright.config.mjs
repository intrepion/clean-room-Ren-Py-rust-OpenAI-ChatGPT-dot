import { defineConfig } from '@playwright/test';
const base=process.env.STORYLOOM_BASE||'/';
export default defineConfig({
 testDir:'./tests', workers:1,
 use:{baseURL:'http://127.0.0.1:4175'+base, launchOptions: process.env.CHROMIUM_PATH?{executablePath:process.env.CHROMIUM_PATH}:{}},
 webServer:{command:'node scripts/serve.mjs',url:'http://127.0.0.1:4175'+base,reuseExistingServer:false},
});
