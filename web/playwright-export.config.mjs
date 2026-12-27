import {defineConfig} from '@playwright/test';
const base=process.env.STORYLOOM_BASE||'/story/';
if(!process.env.STORYLOOM_OUT_DIR) throw new Error('Set STORYLOOM_OUT_DIR to a private exported game');
export default defineConfig({
 testDir:(process.env.STORYLOOM_TIDE_EXPORT||process.env.STORYLOOM_SEAT_EXPORT||process.env.STORYLOOM_TABLE_EXPORT||process.env.STORYLOOM_HORROR_EXPORT)?'./tests':'./export-tests',testMatch:process.env.STORYLOOM_HORROR_EXPORT?'horror-adventure.spec.mjs':process.env.STORYLOOM_TABLE_EXPORT?'dating-sim.spec.mjs':process.env.STORYLOOM_SEAT_EXPORT?'replayability.spec.mjs':process.env.STORYLOOM_TIDE_EXPORT?'tide-archive.spec.mjs':process.env.STORYLOOM_MEDIA_EXPORT?'media-game.spec.mjs':'game.spec.mjs',workers:1,
 use:{baseURL:'http://127.0.0.1:4175'+base,launchOptions:process.env.CHROMIUM_PATH?{executablePath:process.env.CHROMIUM_PATH}:{}},
 webServer:{command:'node scripts/serve.mjs',url:'http://127.0.0.1:4175'+base,reuseExistingServer:false},
});
