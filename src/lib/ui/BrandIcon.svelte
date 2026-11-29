<script lang="ts">
  import { siDiscord, siTelegram, siVk, siYoutube } from 'simple-icons';

  const icons = { discord: siDiscord, telegram: siTelegram, vk: siVk, youtube: siYoutube };

  let { name, size = 18 }: { name: keyof typeof icons; size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
  <path d={icons[name].path} />
</svg>
