<script lang="ts">
  interface Props {
    length?: number;
    disabled?: boolean;
    error?: boolean;
    oncomplete: (code: string) => void;
  }

  let { length = 6, disabled = false, error = false, oncomplete }: Props = $props();

  let digits = $state<string[]>(Array(6).fill(''));
  let cells: HTMLInputElement[] = $state([]);

  $effect(() => {
    const t = setTimeout(() => cells[0]?.focus(), 380);
    return () => clearTimeout(t);
  });

  export function reset() {
    digits = Array(length).fill('');
    queueMicrotask(() => cells[0]?.focus());
  }

  export function focus() {
    cells[digits.findIndex((d) => !d)]?.focus() ?? cells[length - 1]?.focus();
  }

  function fill(from: number, text: string) {
    const chars = text.replace(/\D/g, '').slice(0, length - from).split('');
    if (!chars.length) return;
    chars.forEach((c, i) => (digits[from + i] = c));
    const next = Math.min(length - 1, from + chars.length);
    cells[next]?.focus();
    const code = digits.join('');
    if (code.length === length) oncomplete(code);
  }

  function oninput(i: number, e: Event) {
    const el = e.currentTarget as HTMLInputElement;
    const v = el.value;
    el.value = digits[i];
    fill(i, v.slice(-length));
  }

  function onkeydown(i: number, e: KeyboardEvent) {
    if (e.key === 'Backspace') {
      e.preventDefault();
      if (digits[i]) digits[i] = '';
      else if (i > 0) {
        digits[i - 1] = '';
        cells[i - 1].focus();
      }
    } else if (e.key === 'ArrowLeft' && i > 0) {
      cells[i - 1].focus();
    } else if (e.key === 'ArrowRight' && i < length - 1) {
      cells[i + 1].focus();
    }
  }

  function onpaste(i: number, e: ClipboardEvent) {
    e.preventDefault();
    fill(i, e.clipboardData?.getData('text') ?? '');
  }
</script>

<div class="code" class:error role="group" aria-label="Код подтверждения">
  {#each digits as d, i (i)}
    <input
      bind:this={cells[i]}
      class:filled={!!d}
      value={d}
      inputmode="numeric"
      autocomplete={i === 0 ? 'one-time-code' : 'off'}
      maxlength={length}
      aria-label="Цифра {i + 1}"
      {disabled}
      oninput={(e) => oninput(i, e)}
      onkeydown={(e) => onkeydown(i, e)}
      onpaste={(e) => onpaste(i, e)}
      onfocus={(e) => (e.currentTarget as HTMLInputElement).select()}
    />
    {#if i === 2}<span class="gap"></span>{/if}
  {/each}
</div>

<style>
  .code {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .gap {
    width: 10px;
    height: 2px;
    border-radius: var(--r);
    background: var(--fg-3);
  }

  input {
    width: 48px;
    height: 58px;
    border: 0;
    border-radius: var(--r-panel);
    text-align: center;
    font: 700 24px var(--mono);
    caret-color: var(--nova);
    background: rgb(var(--hl-rgb) / 0.05);
    box-shadow: inset 0 0 0 1px var(--line-2);
    transition:
      box-shadow 140ms ease,
      background-color 140ms ease,
      transform 160ms var(--ease);
  }

  input:focus {
    outline: none;
    background: rgb(var(--nova-rgb) / 0.06);
    box-shadow:
      inset 0 0 0 1.5px var(--nova),
      0 0 0 4px rgb(var(--nova-rgb) / 0.12);
  }

  input.filled {
    animation: pop 220ms var(--ease);
  }

  @keyframes pop {
    from {
      transform: scale(0.9);
    }
  }

  .error {
    animation: shake 420ms var(--ease);
  }

  .error input {
    box-shadow: inset 0 0 0 1.5px rgb(255 100 100 / 0.7);
    color: #ff9090;
  }

  @keyframes shake {
    15%,
    55% {
      transform: translateX(-7px);
    }
    35%,
    75% {
      transform: translateX(6px);
    }
  }
</style>
