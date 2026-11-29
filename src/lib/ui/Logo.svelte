<script lang="ts">
  interface Props {
    mark?: boolean;
    class?: string;
    title?: string;
  }

  let { mark = false, class: cls = '', title = 'NOVA' }: Props = $props();
  const uid = $props.id();
</script>

<svg
  class="logo {cls}"
  viewBox={mark ? '0 0 67 63' : '0 0 240 63'}
  role="img"
  aria-label={title}
  xmlns="http://www.w3.org/2000/svg"
>
  <defs>
    <linearGradient id="{uid}-fold" x1="28" y1="8" x2="50" y2="60" gradientUnits="userSpaceOnUse">
      <stop offset="0" stop-color="var(--logo-fold-a, #a77a00)" />
      <stop offset="0.55" stop-color="var(--logo-fold-b, #e0aa00)" />
      <stop offset="1" stop-color="var(--logo-fill, #ffc300)" />
    </linearGradient>
    <linearGradient id="{uid}-rise" x1="62" y1="2" x2="48" y2="52" gradientUnits="userSpaceOnUse">
      <stop offset="0.25" stop-color="var(--logo-fill, #ffc300)" />
      <stop offset="1" stop-color="var(--logo-rise, #c99300)" />
    </linearGradient>
  </defs>

  <g class="glyph n">
    <path class="n-l" d="M13.6 1.7H28.9L16.9 60.9H0Z" />
    <path class="n-d" fill="url(#{uid}-fold)" d="M31.5 7.6L34.6 12.8L54.9 60.2L54.4 60.9H38.3L26.1 32.5Z" />
    <path class="n-r" fill="url(#{uid}-rise)" d="M50.8 1.7H66.6V6.4L56.3 53.6L45 27.9Z" />
  </g>
  {#if !mark}
    <path
      class="glyph o"
      fill-rule="evenodd"
      d="M120.18 56.2A30.44 33.76 54.7 1 1 84.98 6.54A30.44 33.76 54.7 1 1 120.18 56.2ZM114.41 38.85A13.99 15.94 32.5 1 0 90.81 23.83A13.99 15.94 32.5 1 0 114.41 38.85Z"
    />
    <path class="glyph v" d="M137.3 1.7H155.9L160.6 38.4L180.4 1.7H199.6L165.9 60.9H145.9Z" />
    <path
      class="glyph a"
      fill-rule="evenodd"
      d="M210.1 1.7H230.6L239.9 60.9H221.5L219.5 50.6H201.5L195.3 60.9H176.3ZM216.8 20.6L218.9 36.2H208.4Z"
    />
  {/if}
</svg>

<style>
  .logo {
    display: block;
    height: auto;
    overflow: visible;
    fill: var(--logo-fill, #ffc300);
  }
</style>
