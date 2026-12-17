<script lang="ts">
  interface Props {
    text: string;
  }

  type Token =
    | { kind: 'text'; value: string }
    | { kind: 'diff'; before: string; after: string }
    | { kind: 'path'; steps: string[] }
    | { kind: 'key'; value: string }
    | { kind: 'strong'; value: string; metric: boolean };

  let { text }: Props = $props();

  const TOKEN_RE =
    /~~([^~]+)~~\s*(?:->|→)\s*\*\*([^*]+)\*\*|`([^`]+)`|\[(F(?:1[0-2]|[1-9])|ESC|TAB|ENTER|SPACE|SHIFT|CTRL|ALT|Ё|[A-Z])\]|\*\*([^*]+)\*\*/g;

  const METRIC_RE = /(\d|\$|%|км\/ч|ур\.|МСК|час|мин|сек|дн)/i;

  function tokenize(src: string): Token[] {
    const out: Token[] = [];
    let last = 0;
    for (const m of src.matchAll(TOKEN_RE)) {
      const i = m.index ?? 0;
      if (i > last) out.push({ kind: 'text', value: src.slice(last, i) });
      if (m[1] !== undefined && m[2] !== undefined) {
        out.push({ kind: 'diff', before: m[1].trim(), after: m[2].trim() });
      } else if (m[3] !== undefined) {
        out.push({ kind: 'path', steps: m[3].split(/\s*→\s*/).map((s) => s.trim()).filter(Boolean) });
      } else if (m[4] !== undefined) {
        out.push({ kind: 'key', value: m[4] });
      } else if (m[5] !== undefined) {
        out.push({ kind: 'strong', value: m[5], metric: METRIC_RE.test(m[5]) });
      }
      last = i + m[0].length;
    }
    if (last < src.length) out.push({ kind: 'text', value: src.slice(last) });
    return out;
  }

  const tokens = $derived(tokenize(text));
</script>

{#each tokens as t, i (i)}
  {#if t.kind === 'diff'}
    <span class="diff tnum">
      <del>{t.before}</del>
      <span class="arr" aria-hidden="true">→</span>
      <ins>{t.after}</ins>
    </span>
  {:else if t.kind === 'path'}
    <span class="path">
      {#each t.steps as step, si (si)}
        {#if si > 0}<span class="sep" aria-hidden="true">›</span>{/if}
        <span>{step}</span>
      {/each}
    </span>
  {:else if t.kind === 'key'}
    <kbd class="key mono">{t.value}</kbd>
  {:else if t.kind === 'strong'}
    <strong class="hl" class:metric={t.metric} class:tnum={t.metric}>{t.value}</strong>
  {:else}
    {t.value}
  {/if}
{/each}

<style>
  .hl {
    font-weight: 600;
    color: var(--fg);
  }

  .hl.metric {
    color: #ffe07d;
  }

  .diff {
    display: inline-flex;
    align-items: baseline;
    gap: 5px;
    padding: 0 6px;
    border-radius: 5px;
    background: rgb(var(--hl-rgb) / 0.04);
    box-shadow: inset 0 0 0 1px var(--line);
    vertical-align: baseline;
  }

  .diff del {
    font-size: 0.92em;
    color: var(--fg-3);
    text-decoration-color: rgb(235 90 90 / 0.7);
  }

  .diff .arr {
    font-size: 0.85em;
    color: var(--fg-3);
  }

  .diff ins {
    font-weight: 600;
    color: var(--nova);
    text-decoration: none;
  }

  .path {
    display: inline-flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px;
    padding: 1px 7px;
    margin: 0 1px;
    border-radius: 5px;
    font-size: 12px;
    font-weight: 500;
    color: var(--fg);
    background: rgb(140 190 255 / 0.08);
    box-shadow: inset 0 0 0 1px rgb(140 190 255 / 0.22);
  }

  .path .sep {
    color: rgb(140 190 255 / 0.75);
  }

  .key {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: 22px;
    height: 20px;
    padding: 0 6px;
    margin: 0 2px;
    border-radius: 5px;
    font-size: 11px;
    font-weight: 600;
    line-height: 1;
    color: var(--fg);
    background: var(--raised-2);
    box-shadow:
      inset 0 0 0 1px var(--line-2),
      inset 0 -2px 0 rgb(0 0 0 / 0.55);
    vertical-align: 1px;
  }
</style>
