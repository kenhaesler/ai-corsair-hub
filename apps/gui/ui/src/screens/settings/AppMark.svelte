<!-- App icon tile for the About group; the app icon (apps/gui/icons/source/app-icon.svg). -->
<script lang="ts">
  interface Props {
    size?: number;
  }
  let { size = 64 }: Props = $props();
</script>

<svg class="mark" viewBox="0 0 512 512" width={size} height={size} aria-hidden="true">
  <defs>
  <linearGradient id="about-mark-tile" x1="0" y1="0" x2="0" y2="1">
  <stop stop-color="#fff"/>
  <stop offset="1" stop-color="#c9d0df"/>
  </linearGradient>
  <linearGradient id="about-mark-edge" x1="0" y1="0" x2="0" y2="1">
  <stop stop-color="#d5dae5"/>
  <stop offset="1" stop-color="#8e97ab"/>
  </linearGradient>
  <linearGradient id="about-mark-ink" gradientUnits="userSpaceOnUse" x1="0" y1="64" x2="0" y2="448">
  <stop stop-color="#3a4152"/>
  <stop offset="1" stop-color="#0b0c0f"/>
  </linearGradient>
  <linearGradient id="about-mark-lit" gradientUnits="userSpaceOnUse" x1="250" y1="70" x2="410" y2="240">
  <stop stop-color="#5f6eff"/>
  <stop offset="1" stop-color="#b08cff"/>
  </linearGradient>
  <filter id="about-mark-glow" x="-60%" y="-60%" width="220%" height="220%">
  <feGaussianBlur stdDeviation="20"/>
  </filter>
  </defs>
  <rect x="16" y="16" width="480" height="480" rx="112" fill="url(#about-mark-edge)"/>
  <rect x="20" y="19" width="472" height="471" rx="108" fill="url(#about-mark-tile)"/>
  <path d="M290.3 202Q330.1 157.2 427.4 191.8A183 183 0 0 1 430 312.6Q394.3 254.4 314.6 230.3ZM319.6 249.2Q379.4 252.3 413 349.9A183 183 0 0 1 320.2 427.4Q343.5 363.1 312.6 285.8ZM301 301.5Q335.8 350.2 280.5 437.4A183 183 0 0 1 162.1 413Q226.8 391.2 268 318.9ZM248.5 319.6Q232.1 377.2 129.5 388.2A183 183 0 0 1 74.6 280.5Q132.1 317.5 214.3 304.6ZM201.6 289.8Q146.4 312.9 73.7 239.5A183 183 0 0 1 123.8 129.5Q130.7 197.4 192 253.7ZM195.7 234.6Q143.2 205.7 155.3 103.2A183 183 0 0 1 272.5 73.7Q223.6 121.5 217.9 204.5Z" fill="url(#about-mark-ink)" stroke="url(#about-mark-ink)" stroke-width="6" stroke-linejoin="round"/>
  <path d="M235.2 195.5Q225 136.5 312.6 82A183 183 0 0 1 408.8 155.3Q341 146.9 272.5 194.2Z" fill="url(#about-mark-lit)" stroke="url(#about-mark-lit)" stroke-width="6" stroke-linejoin="round" filter="url(#about-mark-glow)" opacity=".7"/>
  <path d="M235.2 195.5Q225 136.5 312.6 82A183 183 0 0 1 408.8 155.3Q341 146.9 272.5 194.2Z" fill="url(#about-mark-lit)" stroke="url(#about-mark-lit)" stroke-width="6" stroke-linejoin="round"/>
  <circle cx="256" cy="256" r="35" fill="#14171e"/>
</svg>

<style>
  .mark {
    flex: none;
    display: block;
    filter: drop-shadow(0 2px 3px rgb(0 0 0 / 0.4)) drop-shadow(0 10px 18px rgb(0 0 0 / 0.35));
  }
</style>
