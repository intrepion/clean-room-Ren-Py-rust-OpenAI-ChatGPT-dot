import { assetUrl,type PlayableAsset } from './assets';

const channels = ['music', 'sound', 'voice'] as const;
export type Channel = typeof channels[number];
/** Host-only reconciliation. Playback clocks never affect story state. */
export class StoryAudio {
  private enabled = false;
  constructor(private elements: Record<Channel, HTMLAudioElement>,
              private report: (message: string) => void) {}
  setEnabled(enabled: boolean) {
    this.enabled = enabled;
    if (!enabled) for (const channel of channels) this.clear(channel);
  }
  volume(channel: Channel, volume: number) {
    this.elements[channel].volume = Math.max(0, Math.min(1, volume));
  }
  private clear(channel: Channel) {
    const el = this.elements[channel];
    if (el.hasAttribute('src')) {
      el.pause();
      el.removeAttribute('src');
      el.removeAttribute('data-asset');
      el.load();
    }
  }
  sync(state: string, assets: PlayableAsset[], forward: boolean) {
    const ids = state.split('\n');
    const unavailable: string[] = [];
    channels.forEach((channel, i) => {
      const el=this.elements[channel];
      const id=ids[i];
      if (!this.enabled || !id || (channel!=='music'&&!forward)) {
        this.clear(channel);return;
      }
      const asset=assets.find(a=>a.kind==='audio'&&a.id===id);
      if(!asset){this.clear(channel);unavailable.push(id);return;}
      const src=assetUrl(asset,'audio/wav');
      if(channel==='music'&&el.getAttribute('src')===src&&!el.paused)return;
      this.clear(channel);
      el.loop=channel==='music';el.src=src;el.dataset.asset=id;
      void el.play().catch(()=>{
        if(el.getAttribute('src')===src)this.report('Audio unavailable or blocked: '+id);
      });
    });
    this.report(unavailable.length?'Missing audio: '+unavailable.join(', '):this.enabled?'Audio enabled.':'Audio off.');
  }
}
