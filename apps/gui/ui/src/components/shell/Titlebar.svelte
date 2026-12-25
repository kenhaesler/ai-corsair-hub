<!--
  Titlebar (inventory 0.1): 32px frameless chrome with a drag region,
  "Corsair Hub", Windows 11 caption buttons and, while scrubbing, the centred time pill ("−1:42 · 14:03:21").
-->
<script lang="ts">
  import { appWindow } from '../../lib/api';
  import { toasts } from '../../lib/stores/toasts.svelte';
  import { display, scrub } from '../../lib/stores/scrub.svelte';
  import { fmtClock, fmtOffset } from '../../lib/format';
  import { createSpring, springTo, springs } from '../../lib/motion.svelte';

  /** Window commands are IPC calls too: surface a failure instead of an unhandled rejection. */
  function windowCmd(cmd: () => Promise<void>) {
    cmd().catch((e) => toasts.error('Window command failed', { detail: String(e) }));
  }

  const drop = createSpring(0, springs.sheet);
  $effect(() => {
    springTo(drop, scrub.active ? 1 : 0);
  });
</script>

<header class="titlebar" data-tauri-drag-region>
  <div class="left" data-tauri-drag-region>
    <!-- small-size app icon (apps/gui/icons/source/app-icon-small.svg) -->
    <svg class="mark" viewBox="0 0 512 512" aria-hidden="true">
      <defs>
      <linearGradient id="tb-mark-tile" x1="0" y1="0" x2="0" y2="1">
      <stop stop-color="#fff"/>
      <stop offset="1" stop-color="#d3d9e6"/>
      </linearGradient>
      <linearGradient id="tb-mark-edge" x1="0" y1="0" x2="0" y2="1">
      <stop stop-color="#d5dae5"/>
      <stop offset="1" stop-color="#8e97ab"/>
      </linearGradient>
      <linearGradient id="tb-mark-ink" gradientUnits="userSpaceOnUse" x1="0" y1="64" x2="0" y2="448">
      <stop stop-color="#232733"/>
      <stop offset="1" stop-color="#0b0c0f"/>
      </linearGradient>
      <linearGradient id="tb-mark-lit" gradientUnits="userSpaceOnUse" x1="250" y1="70" x2="410" y2="240">
      <stop stop-color="#5f6eff"/>
      <stop offset="1" stop-color="#9a7bff"/>
      </linearGradient>
      </defs>
      <rect x="8" y="8" width="496" height="496" rx="116" fill="url(#tb-mark-edge)"/>
      <rect x="16" y="14" width="480" height="478" rx="108" fill="url(#tb-mark-tile)"/>
      <path d="M322.1 214.7Q378.5 196.9 438.5 321.8A194 194 0 0 1 337.4 432.1Q366.8 360.5 332.5 271.2ZM315.8 306.1Q350.1 354.2 249.8 449.9A194 194 0 0 1 113.7 387.8Q190.8 393.7 265.2 333.5ZM226.8 328.3Q191.7 375.8 69.7 310A194 194 0 0 1 86.7 161.4Q104.9 236.5 185.2 288.7ZM178.2 250.6Q122.2 231.9 147.1 95.5A194 194 0 0 1 293.7 65.7Q227.8 106.3 203 198.8Z" fill="url(#tb-mark-ink)" stroke="url(#tb-mark-ink)" stroke-width="12" stroke-linejoin="round"/>
      <path d="M237.1 180.3Q237.6 121.3 375 102.8A194 194 0 0 1 448.6 233Q389.7 182.9 294.1 187.9Z" fill="url(#tb-mark-lit)" stroke="url(#tb-mark-lit)" stroke-width="12" stroke-linejoin="round"/>
      <circle cx="256" cy="256" r="44" fill="#14171e"/>
    </svg>
    <span class="title" data-tauri-drag-region>Corsair Hub</span>
  </div>

  <div class="center" data-tauri-drag-region>
    {#if drop.current > 0.01}
      <button
        type="button"
        class="pill"
        style:opacity={Math.min(1, drop.current)}
        style:transform="translateY({(1 - drop.current) * -14}px) scale({0.92 + 0.08 * drop.current})"
        onclick={() => scrub.release()}
        title="Return to live (Esc)"
        aria-live="polite"
      >
        <span class="rew" aria-hidden="true"></span>
        <span class="num">−{fmtOffset(display.offsetSec)}</span>
        <span class="sep" aria-hidden="true">·</span>
        <span class="num clock">{fmtClock(display.timestamp)}</span>
        <span class="live">Live</span>
      </button>
    {/if}
  </div>

  <div class="right">
    <div class="caption">
      <button type="button" class="cb" title="Minimize" aria-label="Minimize" onclick={() => windowCmd(() => appWindow.minimize())}>
        <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true"><rect x="0" y="4.5" width="10" height="1" fill="currentColor" /></svg>
      </button>
      <button type="button" class="cb" title="Maximize" aria-label="Maximize" onclick={() => windowCmd(() => appWindow.toggleMaximize())}>
        <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true"><rect x="0.5" y="0.5" width="9" height="9" rx="1.5" fill="none" stroke="currentColor" stroke-width="1" /></svg>
      </button>
      <button type="button" class="cb close" title="Close" aria-label="Close" onclick={() => windowCmd(() => appWindow.close())}>
        <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true"><path d="M0.5 0.5l9 9M9.5 0.5l-9 9" stroke="currentColor" stroke-width="1.1" /></svg>
      </button>
    </div>
  </div>
</header>

<style>
  .titlebar {
    position: relative;
    z-index: 30;
    height: var(--titlebar-h);
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    -webkit-app-region: drag;
    user-select: none;
  }
  .left {
    display: flex;
    align-items: center;
    gap: 8px;
    padding-left: 14px;
  }
  .mark {
    width: 18px;
    height: 18px;
  }
  .title {
    font-size: 12px;
    font-weight: 600;
    color: var(--t2);
    letter-spacing: 0.005em;
  }
  .center {
    display: flex;
    justify-content: center;
    min-width: 0;
  }
  .pill {
    -webkit-app-region: no-drag;
    display: inline-flex;
    align-items: center;
    gap: 7px;
    height: 24px;
    padding: 0 4px 0 10px;
    border: 0;
    border-radius: 999px;
    background: rgba(124, 156, 255, 0.18);
    box-shadow:
      inset 0 0 0 1px rgba(124, 156, 255, 0.4),
      0 6px 18px -8px rgba(124, 156, 255, 0.6);
    color: #dfe6ff;
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
    will-change: transform, opacity;
  }
  .rew {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 0 3px rgba(124, 156, 255, 0.25);
  }
  .sep {
    color: rgba(223, 230, 255, 0.5);
  }
  .clock {
    color: rgba(223, 230, 255, 0.78);
  }
  .live {
    margin-left: 3px;
    height: 18px;
    padding: 0 8px;
    display: inline-grid;
    place-items: center;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.14);
    font-size: 11px;
    color: #fff;
    transition: background-color var(--dur-fast) ease-out;
  }
  .pill:hover .live {
    background: rgba(255, 255, 255, 0.24);
  }
  .right {
    display: flex;
    justify-content: flex-end;
    align-items: center;
    gap: 6px;
  }
  .caption {
    display: flex;
    -webkit-app-region: no-drag;
  }
  .cb {
    width: 46px;
    height: var(--titlebar-h);
    display: grid;
    place-items: center;
    border: 0;
    background: transparent;
    color: var(--t2);
    cursor: pointer;
    transition:
      background-color 80ms linear,
      color 80ms linear;
  }
  .cb:hover {
    background: rgba(255, 255, 255, 0.08);
    color: var(--t1);
  }
  .cb:active {
    background: rgba(255, 255, 255, 0.05);
  }
  .cb.close:hover {
    background: #c42b1c;
    color: #fff;
  }
  .cb.close:active {
    background: #b0281a;
  }
  .cb:focus-visible {
    box-shadow: inset var(--focus-ring);
  }
</style>
