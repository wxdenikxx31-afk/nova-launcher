<script lang="ts">
  let { checked = $bindable(), label, onchange }: { checked: boolean; label: string; onchange?: (v: boolean) => void } = $props();
</script>

<button
  class="switch"
  class:on={checked}
  role="switch"
  aria-checked={checked}
  aria-label={label}
  onclick={() => {
    checked = !checked;
    onchange?.(checked);
  }}
>
  <span class="knob"></span>
</button>

<style>
  .switch {
    position: relative;
    flex: none;
    width: 40px;
    height: 22px;
    border-radius: var(--r);
    background: rgb(var(--hl-rgb) / 0.12);
    transition: background-color 200ms ease;
  }

  .switch.on {
    background: var(--nova);
  }

  .knob {
    position: absolute;
    top: 3px;
    left: 3px;
    width: 16px;
    height: 16px;
    border-radius: 1px;
    background: #fff;
    box-shadow: 0 1px 3px rgb(0 0 0 / 0.35);
    transition:
      transform 260ms var(--ease),
      width 160ms var(--ease);
  }

  .on .knob {
    transform: translateX(18px);
    background: var(--nova-ink);
  }

</style>
