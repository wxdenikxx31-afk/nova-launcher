<script lang="ts">
  import type { Component } from 'svelte';
  import { Eye, EyeOff } from '@lucide/svelte';

  interface Props {
    value: string;
    label: string;
    icon: Component<{ size?: number }>;
    type?: 'text' | 'password' | 'email';
    autocomplete?: HTMLInputElement['autocomplete'];
    invalid?: boolean;
    disabled?: boolean;
    autofocus?: boolean;
  }

  let {
    value = $bindable(),
    label,
    icon: Icon,
    type = 'text',
    autocomplete = 'off',
    invalid = false,
    disabled = false,
    autofocus = false,
  }: Props = $props();

  let reveal = $state(false);
  let input: HTMLInputElement;

  $effect(() => {
    if (autofocus) input.focus();
  });
</script>

<label class="field" class:invalid class:has={!!value}>
  <span class="ico"><Icon size={17} /></span>
  <input
    bind:this={input}
    bind:value
    type={type === 'password' && reveal ? 'text' : type}
    placeholder=" "
    spellcheck="false"
    {autocomplete}
    {disabled}
  />
  <span class="label">{label}</span>
  {#if type === 'password'}
    <button
      type="button"
      class="eye"
      tabindex="-1"
      aria-label={reveal ? 'Скрыть пароль' : 'Показать пароль'}
      onclick={() => (reveal = !reveal)}
    >
      {#if reveal}<EyeOff size={16} />{:else}<Eye size={16} />{/if}
    </button>
  {/if}
</label>

<style>
  .field {
    position: relative;
    display: flex;
    align-items: center;
    height: 56px;
    border-radius: var(--r-panel);
    background: rgb(var(--hl-rgb) / 0.045);
    box-shadow: inset 0 0 0 1px var(--line-2);
    transition:
      box-shadow 160ms ease,
      background-color 160ms ease;
  }

  .field:hover {
    background: rgb(var(--hl-rgb) / 0.06);
  }

  .field:focus-within {
    background: rgb(var(--hl-rgb) / 0.06);
    box-shadow:
      inset 0 0 0 1.5px var(--nova),
      0 0 0 4px rgb(var(--nova-rgb) / 0.1);
  }

  .field.invalid {
    box-shadow: inset 0 0 0 1.5px rgb(255 100 100 / 0.65);
  }

  .ico {
    display: grid;
    place-items: center;
    width: 48px;
    color: var(--fg-3);
    transition: color 160ms ease;
  }

  .field:focus-within .ico {
    color: var(--nova);
  }

  input {
    flex: 1;
    height: 100%;
    padding: 18px 12px 0 0;
    border: 0;
    background: none;
    font-size: 14.5px;
    font-weight: 500;
  }

  input::placeholder {
    color: transparent;
  }

  .label {
    position: absolute;
    left: 48px;
    top: 50%;
    font-size: 14px;
    color: var(--fg-3);
    pointer-events: none;
    transform-origin: left center;
    translate: 0 -50%;
    transition:
      transform 180ms var(--ease),
      color 180ms ease;
  }

  .field:focus-within .label,
  .field.has .label {
    transform: translateY(-11px) scale(0.78);
    color: var(--fg-3);
  }

  .eye {
    display: grid;
    place-items: center;
    width: 44px;
    height: 100%;
    color: var(--fg-3);
    transition: color 140ms ease;
  }

  .eye:hover {
    color: var(--fg);
  }
</style>
