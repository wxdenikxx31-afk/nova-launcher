<script lang="ts" generics="T extends string">
  interface Props {
    options: T[];
    value: T;
    labels?: Partial<Record<T, string>>;
    size?: 'sm' | 'md';
    onchange?: (value: T) => void;
  }

  let { options, value = $bindable(), labels = {}, size = 'md', onchange }: Props = $props();

  const refs: Record<string, HTMLButtonElement> = $state({});
  let pill = $state({ x: 0, w: 0 });

  $effect(() => {
    const el = refs[value];
    if (el) pill = { x: el.offsetLeft, w: el.offsetWidth };
  });
</script>

<div class="seg {size}" role="tablist">
  <span class="pill" style:width="{pill.w}px" style:transform="translateX({pill.x}px)"></span>
  {#each options as o (o)}
    <button
      bind:this={refs[o]}
      role="tab"
      aria-selected={value === o}
      class:on={value === o}
      onclick={() => {
        value = o;
        onchange?.(o);
      }}
    >
      {labels[o] ?? o}
    </button>
  {/each}
</div>

<style>
  .seg {
    position: relative;
    display: inline-flex;
    flex: none;
    padding: 3px;
    border-radius: var(--r-panel);
    background: rgb(var(--hl-rgb) / 0.04);
    box-shadow: inset 0 0 0 1px var(--line);
  }

  .pill {
    position: absolute;
    top: 3px;
    bottom: 3px;
    left: 0;
    border-radius: var(--r);
    background: rgb(var(--hl-rgb) / 0.1);
    box-shadow: 0 1px 2px rgb(0 0 0 / 0.3);
    transition:
      transform 300ms var(--ease),
      width 300ms var(--ease);
  }

  button {
    position: relative;
    height: 30px;
    padding: 0 13px;
    border-radius: var(--r);
    font-size: 12.5px;
    font-weight: 550;
    color: var(--fg-3);
    transition: color 160ms ease;
  }

  .sm button {
    height: 26px;
    padding: 0 10px;
    font-size: 12px;
  }

  button:hover {
    color: var(--fg-2);
  }

  button.on {
    color: var(--fg);
  }
</style>
