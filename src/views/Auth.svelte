<script lang="ts">
  import { onDestroy } from 'svelte';
  import { cubicOut } from 'svelte/easing';
  import { ArrowLeft, ArrowRight, Check, KeyRound, LoaderCircle, Lock, Mail, ShieldCheck, User } from '@lucide/svelte';
  import { bridge } from '$lib/bridge';
  import { app } from '$lib/state/app.svelte';
  import Field from '$lib/ui/Field.svelte';
  import CodeInput from '$lib/ui/CodeInput.svelte';
  import Logo from '$lib/ui/Logo.svelte';

  type Step = 'login' | 'register' | 'register-code' | 'code' | 'done' | 'recover' | 'recover-code' | 'recover-done';
  const ORDER: Step[] = ['login', 'register', 'register-code', 'code', 'done', 'recover', 'recover-code', 'recover-done'];

  let step = $state<Step>(app.authMode === 'recover' ? 'recover' : 'login');
  let dir = $state(1);

  let login = $state('');
  let password = $state('');
  let remember = $state(true);
  let email = $state('');
  let newPassword = $state('');
  let masked = $state('');
  let factorMethod = $state('totp');

  let pending = $state(false);
  let error = $state('');
  let codeError = $state(false);
  let cooldown = $state(0);
  let cooldownTimer = 0;

  let code: CodeInput | undefined = $state();
  let registerCode: CodeInput | undefined = $state();
  let recoverCode = $state('');

  let regLogin = $state('');
  let regEmail = $state('');
  let regPassword = $state('');

  let inner: HTMLDivElement | undefined = $state();
  let height = $state(0);

  $effect(() => {
    if (!inner) return;
    const ro = new ResizeObserver(([e]) => (height = e.borderBoxSize[0].blockSize));
    ro.observe(inner);
    return () => ro.disconnect();
  });

  onDestroy(() => clearInterval(cooldownTimer));

  function go(next: Step) {
    dir = ORDER.indexOf(next) >= ORDER.indexOf(step) ? 1 : -1;
    error = '';
    codeError = false;
    step = next;
  }

  function slide(_: Element, { out = false } = {}) {
    const d = out ? -dir : dir;
    return {
      duration: out ? 180 : 360,
      delay: out ? 0 : 60,
      easing: cubicOut,
      css: (t: number, u: number) =>
        `opacity:${t};transform:translateX(${u * 28 * d}px);filter:blur(${u * 6}px)`,
    };
  }

  function startCooldown(sec: number) {
    cooldown = sec;
    clearInterval(cooldownTimer);
    cooldownTimer = window.setInterval(() => {
      cooldown = Math.max(0, cooldown - 1);
      if (!cooldown) clearInterval(cooldownTimer);
    }, 1000);
  }

  async function submitLogin(e?: SubmitEvent) {
    e?.preventDefault();
    if (pending) return;
    if (!login.trim() || !password) {
      error = 'Введите логин и пароль';
      return;
    }
    pending = true;
    const res = await bridge.auth.beginSignIn(login.trim(), password);
    pending = false;
    if (res.ok) {
      factorMethod = res.twoFactorMethod || 'totp';
      masked = factorMethod === 'totp' ? 'authenticator' : (res.maskedEmail ?? 'вашу почту');
      startCooldown(45);
      go('code');
      if (bridge.runtime === 'demo') app.toast('info', 'Письмо отправлено', 'Демо-режим: подойдёт любой код, кроме 000000');
    } else {
      error = res.message || 'Не удалось войти';
      if (res.retryAfter) startCooldown(res.retryAfter);
    }
  }

  async function submitCode(value: string) {
    if (pending) return;
    pending = true;
    codeError = false;
    const res = await bridge.auth.verifyCode(value, remember);
    pending = false;
    if (res.ok) {
      go('done');
      setTimeout(() => app.signedInAs(res.login || login.trim()), 1300);
      return;
    }
    codeError = true;
    error = res.code === 'rate_limited' ? `Слишком много попыток. Подождите ${res.retryAfter} с` : res.message;
    setTimeout(() => {
      codeError = false;
      code?.reset();
    }, 520);
  }

  async function resend() {
    if (cooldown || pending) return;
    pending = true;
    const res = step === 'register-code'
      ? await bridge.auth.beginRegistration(regLogin.trim(), regEmail.trim(), regPassword)
      : await bridge.auth.beginSignIn(login.trim(), password);
    pending = false;
    if (res.ok) {
      startCooldown(45);
      app.toast('success', 'Код отправлен повторно');
    }
  }

  function back(target: Step = 'login') {
    bridge.auth.cancelSignIn();
    go(target);
  }

  async function submitRegister(e?: SubmitEvent) {
    e?.preventDefault();
    if (pending) return;
    if (!regLogin.trim() || !regEmail.trim() || !regPassword) {
      error = 'Заполните логин, почту и пароль';
      return;
    }
    pending = true;
    const res = await bridge.auth.beginRegistration(regLogin.trim(), regEmail.trim(), regPassword);
    pending = false;
    if (res.ok) {
      masked = res.maskedEmail ?? regEmail.trim();
      startCooldown(45);
      go('register-code');
      if (bridge.runtime === 'demo') app.toast('info', 'Письмо отправлено', 'Демо-режим: подойдёт любой код, кроме 000000');
    } else {
      error = res.message || 'Не удалось создать аккаунт';
      if (res.retryAfter) startCooldown(res.retryAfter);
    }
  }

  async function submitRegisterCode(value: string) {
    if (pending) return;
    pending = true;
    codeError = false;
    const res = await bridge.auth.verifyRegistration(value, remember);
    pending = false;
    if (res.ok) {
      login = res.login || regLogin.trim();
      go('done');
      setTimeout(() => app.signedInAs(res.login || regLogin.trim()), 1300);
      return;
    }
    codeError = true;
    error = res.code === 'rate_limited' ? `Слишком много попыток. Подождите ${res.retryAfter} с` : res.message;
    setTimeout(() => {
      codeError = false;
      registerCode?.reset();
    }, 520);
  }

  async function submitRecover(e: SubmitEvent) {
    e.preventDefault();
    pending = true;
    const res = await bridge.auth.beginRecovery(email.trim());
    pending = false;
    if (!res.ok) {
      error = res.message;
      return;
    }
    if (res.code === 'unsupported') {
      app.open('recover');
      return;
    }
    masked = res.maskedEmail ?? email;
    go('recover-code');
  }

  async function submitNewPassword(e: SubmitEvent) {
    e.preventDefault();
    pending = true;
    const res = await bridge.auth.finishRecovery(recoverCode, newPassword);
    pending = false;
    if (res.ok) go('recover-done');
    else error = res.message;
  }

  const strength = $derived.by(() => {
    const p = newPassword;
    let s = 0;
    if (p.length >= 8) s++;
    if (p.length >= 12) s++;
    if (/[A-ZА-Я]/.test(p) && /[a-zа-я]/.test(p)) s++;
    if (/\d/.test(p)) s++;
    if (/[^\w\s]/.test(p)) s++;
    return Math.min(4, s);
  });
  const strengthLabel = ['Слишком простой', 'Слабый', 'Средний', 'Хороший', 'Надёжный'];

  function cancel() {
    bridge.auth.cancelSignIn();
    app.authReturn = null;
    app.authMode = 'login';
    app.go('home');
  }
</script>

<div class="auth">
  <section class="art">
    <img src="media/hero-night.webp" alt="" />
    <div class="art-shade"></div>
    <div class="art-copy">
      <Logo class="art-logo" />
      <h2 class="title">Один аккаунт<br />на весь Лос‑Сантос</h2>
      <ul>
        <li><span><ShieldCheck size={15} /></span>Вход с подтверждением в authenticator</li>
        <li><span><User size={15} /></span>Персонажи и статистика в лаунчере</li>
        <li><span><KeyRound size={15} /></span>Форум, магазин и поддержка — с теми же данными</li>
      </ul>
    </div>
  </section>

  <section class="form-side">
    <button class="close btn btn-quiet btn-sm" onclick={cancel}><ArrowLeft size={14} /> На главную</button>

    <div class="card" style:height={height ? `${height}px` : 'auto'}>
      <div class="stack">
        {#key step}
          <div class="step" bind:this={inner} in:slide out:slide={{ out: true }}>
            {#if step === 'login'}
              <form onsubmit={submitLogin} novalidate>
                <span class="caption">NOVA ID</span>
                <h1>Вход в аккаунт</h1>
                <p class="lead">
                  {app.authReturn === 'play' ? 'Чтобы начать игру, войдите в NOVA ID' : 'Используйте логин или почту от аккаунта на сайте'}
                </p>
                <div class="fields">
                  <Field bind:value={login} label="Логин или почта" icon={Mail} autocomplete="username" invalid={!!error} autofocus />
                  <Field bind:value={password} label="Пароль" icon={Lock} type="password" autocomplete="current-password" invalid={!!error} />
                </div>
                <div class="row">
                  <label class="check">
                    <input type="checkbox" bind:checked={remember} />
                    <span class="box"><Check size={12} strokeWidth={3.5} /></span>
                    Запомнить меня
                  </label>
                  <button type="button" class="link" onclick={() => go('recover')}>Забыли пароль?</button>
                </div>
                {#if error}<div class="error" role="alert">{error}</div>{/if}
                <button class="btn btn-primary submit" disabled={pending || cooldown > 0}>
                  {#if pending}<LoaderCircle size={18} class="spin" />{:else if cooldown}Подождите {cooldown} с{:else}Продолжить <ArrowRight size={16} />{/if}
                </button>
                <div class="foot">
                  Нет аккаунта?
                  <button type="button" class="link strong" onclick={() => go('register')}>Создать NOVA ID</button>
                </div>
              </form>
            {:else if step === 'register'}
              <form onsubmit={submitRegister} novalidate>
                <button type="button" class="back" onclick={() => go('login')}><ArrowLeft size={15} /> Назад</button>
                <h1>Создать NOVA ID</h1>
                <p class="lead">Аккаунт для лаунчера, форума, магазина и поддержки. Подтвердим почту кодом.</p>
                <div class="fields">
                  <Field bind:value={regLogin} label="Логин" icon={User} autocomplete="username" invalid={!!error} autofocus />
                  <Field bind:value={regEmail} label="Почта" icon={Mail} type="email" autocomplete="email" invalid={!!error} />
                  <Field bind:value={regPassword} label="Пароль" icon={Lock} type="password" autocomplete="new-password" invalid={!!error} />
                </div>
                <div class="row">
                  <label class="check">
                    <input type="checkbox" bind:checked={remember} />
                    <span class="box"><Check size={12} strokeWidth={3.5} /></span>
                    Запомнить меня
                  </label>
                </div>
                {#if error}<div class="error" role="alert">{error}</div>{/if}
                <button class="btn btn-primary submit" disabled={pending || cooldown > 0}>
                  {#if pending}<LoaderCircle size={18} class="spin" />{:else if cooldown}Подождите {cooldown} с{:else}Создать аккаунт <ArrowRight size={16} />{/if}
                </button>
                <div class="foot">
                  Уже есть аккаунт?
                  <button type="button" class="link strong" onclick={() => go('login')}>Войти</button>
                </div>
              </form>
            {:else if step === 'register-code'}
              <div>
                <button class="back" onclick={() => back('register')}><ArrowLeft size={15} /> Назад</button>
                <h1>Подтверждение входа</h1>
                <p class="lead">Введите 6-значный код из <b>{factorMethod === 'totp' ? 'приложения authenticator' : masked}</b>.</p>
                <div class="code-wrap">
                  <CodeInput bind:this={registerCode} oncomplete={submitRegisterCode} disabled={pending} error={codeError} />
                </div>
                {#if error}<div class="error center" role="alert">{error}</div>{/if}
                <div class="resend">
                  {#if pending}
                    <span class="muted"><LoaderCircle size={14} class="spin" /> Проверяем код</span>
                  {:else if cooldown}
                    <span class="muted tnum">Отправить снова через 0:{String(cooldown).padStart(2, '0')}</span>
                  {:else}
                    <button class="link strong" onclick={resend}>Повторить вход</button>
                  {/if}
                </div>
              </div>
            {:else if step === 'code'}
              <div>
                <button class="back" onclick={() => back()}><ArrowLeft size={15} /> Назад</button>
                <h1>Подтвердите вход</h1>
                <p class="lead">Введите 6-значный код из <b>{factorMethod === 'totp' ? 'приложения authenticator' : masked}</b>.</p>
                <div class="code-wrap">
                  <CodeInput bind:this={code} oncomplete={submitCode} disabled={pending} error={codeError} />
                </div>
                {#if error}<div class="error center" role="alert">{error}</div>{/if}
                <div class="resend">
                  {#if pending}
                    <span class="muted"><LoaderCircle size={14} class="spin" /> Проверяем код</span>
                  {:else if cooldown}
                    <span class="muted tnum">Отправить снова через 0:{String(cooldown).padStart(2, '0')}</span>
                  {:else}
                    <button class="link strong" onclick={resend}>Повторить вход</button>
                  {/if}
                </div>
              </div>
            {:else if step === 'done'}
              <div class="done">
                <svg class="tick" viewBox="0 0 52 52" aria-hidden="true">
                  <circle cx="26" cy="26" r="24" />
                  <path d="M15 27l7 7 15-15" />
                </svg>
                <h1>С возвращением!</h1>
                <p class="lead">Входим как <b>{login}</b></p>
              </div>
            {:else if step === 'recover'}
              <form onsubmit={submitRecover} novalidate>
                <button type="button" class="back" onclick={() => go('login')}><ArrowLeft size={15} /> Назад</button>
                <h1>Восстановление</h1>
                <p class="lead">Укажите почту, привязанную к NOVA ID — пришлём код для сброса пароля.</p>
                <div class="fields">
                  <Field bind:value={email} label="Почта" icon={Mail} type="email" autocomplete="email" invalid={!!error} autofocus />
                </div>
                {#if error}<div class="error" role="alert">{error}</div>{/if}
                <button class="btn btn-primary submit" disabled={pending}>
                  {#if pending}<LoaderCircle size={18} class="spin" />{:else}Отправить код{/if}
                </button>
              </form>
            {:else if step === 'recover-code'}
              <form onsubmit={submitNewPassword} novalidate>
                <button type="button" class="back" onclick={() => go('recover')}><ArrowLeft size={15} /> Назад</button>
                <h1>Новый пароль</h1>
                <p class="lead">Код отправлен на <b>{masked}</b></p>
                <div class="code-wrap">
                  <CodeInput oncomplete={(c) => (recoverCode = c)} />
                </div>
                <div class="fields">
                  <Field bind:value={newPassword} label="Новый пароль" icon={Lock} type="password" autocomplete="new-password" />
                </div>
                <div class="meter" aria-label="Надёжность пароля">
                  {#each [0, 1, 2, 3] as i (i)}
                    <span class:on={newPassword && i < strength} data-level={strength}></span>
                  {/each}
                  <em>{newPassword ? strengthLabel[strength] : 'Минимум 8 символов'}</em>
                </div>
                {#if error}<div class="error" role="alert">{error}</div>{/if}
                <button class="btn btn-primary submit" disabled={pending || recoverCode.length < 6 || newPassword.length < 8}>
                  {#if pending}<LoaderCircle size={18} class="spin" />{:else}Сменить пароль{/if}
                </button>
              </form>
            {:else}
              <div class="done">
                <svg class="tick" viewBox="0 0 52 52" aria-hidden="true">
                  <circle cx="26" cy="26" r="24" />
                  <path d="M15 27l7 7 15-15" />
                </svg>
                <h1>Пароль обновлён</h1>
                <p class="lead">Все остальные сессии завершены. Войдите с новым паролем.</p>
                <button class="btn btn-primary submit" onclick={() => go('login')}>Войти</button>
              </div>
            {/if}
          </div>
        {/key}
      </div>
    </div>

    <p class="legal">Продолжая, вы принимаете <button class="link" onclick={() => app.open('rules')}>правила проекта</button></p>
  </section>
</div>

<style>
  .auth {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 520px;
    height: 100%;
    padding: 6px 24px 24px;
    gap: 16px;
  }

  .art {
    position: relative;
    overflow: hidden;
    border-radius: var(--r-panel);
    box-shadow: inset 0 0 0 1px var(--line);
    isolation: isolate;
  }

  .art img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: 30% 50%;
    z-index: -2;
    animation: slow-zoom 24s ease-out both;
  }

  @keyframes slow-zoom {
    from {
      transform: scale(1.12);
    }
    to {
      transform: scale(1.02);
    }
  }

  .art-shade {
    position: absolute;
    inset: 0;
    z-index: -1;
    background: linear-gradient(0deg, rgb(var(--bg-deep-rgb) / 0.95) 5%, rgb(var(--bg-deep-rgb) / 0.35) 55%, rgb(var(--bg-deep-rgb) / 0.1));
  }

  .art-copy {
    position: absolute;
    left: 36px;
    right: 36px;
    bottom: 34px;
  }

  .art-copy :global(.art-logo) {
    width: 92px;
    margin-bottom: 18px;
  }

  h2 {
    margin: 0 0 20px;
    font-size: 28px;
    line-height: 32px;
  }

  ul {
    display: grid;
    gap: 10px;
    margin: 0;
    padding: 0;
    list-style: none;
    color: var(--fg-2);
    font-size: 13.5px;
  }

  li {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  li span {
    display: grid;
    color: var(--nova);
  }

  .form-side {
    position: relative;
    display: grid;
    align-content: center;
    justify-items: center;
    gap: 18px;
  }

  .close {
    position: absolute;
    top: 0;
    right: 0;
  }

  .card {
    width: 400px;
    overflow: hidden;
    border-radius: var(--r-panel);
    background: var(--panel);
    box-shadow:
      inset 0 0 0 1px var(--line),
      0 30px 80px -30px rgb(0 0 0 / 0.8);
    transition: height 380ms var(--ease);
  }

  .stack {
    display: grid;
  }

  .step {
    grid-area: 1 / 1;
    padding: 30px 30px 28px;
  }

  h1 {
    margin: 8px 0 6px;
    font-size: 24px;
    font-weight: 750;
    letter-spacing: -0.015em;
  }

  .lead {
    margin: 0 0 22px;
    color: var(--fg-3);
    font-size: 13.5px;
    text-wrap: pretty;
  }

  .lead b {
    color: var(--fg);
    font-weight: 600;
  }

  .fields {
    display: grid;
    gap: 10px;
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin: 16px 0 0;
  }

  .check {
    display: flex;
    align-items: center;
    gap: 9px;
    font-size: 13px;
    color: var(--fg-2);
    cursor: pointer;
  }

  .check input {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }

  .box {
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    border-radius: var(--r);
    color: transparent;
    box-shadow: inset 0 0 0 1.5px var(--line-3);
    transition:
      background-color 140ms ease,
      box-shadow 140ms ease,
      color 140ms ease;
  }

  .check input:checked + .box {
    color: var(--nova-ink);
    background: var(--nova);
    box-shadow: none;
  }

  .check input:focus-visible + .box {
    outline: 2px solid var(--nova);
    outline-offset: 2px;
  }

  .link {
    font-size: 13px;
    color: var(--fg-2);
    transition: color 140ms ease;
  }

  .link:hover {
    color: var(--nova);
  }

  .link.strong {
    color: var(--nova);
    font-weight: 600;
  }

  .link.strong:hover {
    color: var(--nova-hi);
  }

  .error {
    margin-top: 14px;
    padding: 10px 12px;
    border-radius: var(--r);
    font-size: 13px;
    color: #ff9a9a;
    background: rgb(255 100 100 / 0.08);
    animation: copy-in 240ms var(--ease);
  }

  .error.center {
    text-align: center;
  }

  @keyframes copy-in {
    from {
      opacity: 0;
      transform: translateY(-4px);
    }
  }

  .submit {
    --h: 50px;
    width: 100%;
    margin-top: 20px;
    border-radius: var(--r-panel);
    font-size: 14.5px;
  }

  .submit :global(.spin),
  .muted :global(.spin) {
    animation: spin 800ms linear infinite;
  }

  .foot {
    margin-top: 18px;
    padding-top: 18px;
    border-top: 1px solid var(--line);
    text-align: center;
    font-size: 13px;
    color: var(--fg-3);
  }

  .back {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    margin: -6px 0 4px -6px;
    padding: 6px;
    border-radius: var(--r);
    font-size: 12.5px;
    color: var(--fg-3);
    transition:
      color 140ms ease,
      background-color 140ms ease;
  }

  .back:hover {
    color: var(--fg);
    background: rgb(var(--hl-rgb) / 0.05);
  }

  .code-wrap {
    display: flex;
    justify-content: center;
    margin: 4px 0 16px;
  }

  .resend {
    display: flex;
    justify-content: center;
    min-height: 22px;
    font-size: 13px;
  }

  .muted {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--fg-3);
  }

  .done {
    display: grid;
    justify-items: center;
    text-align: center;
    padding: 12px 0 4px;
  }

  .done .lead {
    margin-bottom: 0;
  }

  .tick {
    width: 64px;
    height: 64px;
    margin-bottom: 10px;
  }

  .tick circle {
    fill: rgb(61 220 151 / 0.1);
    stroke: var(--ok);
    stroke-width: 2;
    stroke-dasharray: 151;
    stroke-dashoffset: 151;
    animation: dash 600ms var(--ease) 120ms forwards;
  }

  .tick path {
    fill: none;
    stroke: var(--ok);
    stroke-width: 3.5;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-dasharray: 34;
    stroke-dashoffset: 34;
    animation: dash 380ms var(--ease) 560ms forwards;
  }

  @keyframes dash {
    to {
      stroke-dashoffset: 0;
    }
  }

  .meter {
    display: flex;
    align-items: center;
    gap: 5px;
    margin-top: 12px;
  }

  .meter span {
    width: 38px;
    height: 4px;
    border-radius: var(--r);
    background: rgb(var(--hl-rgb) / 0.08);
    transition: background-color 200ms ease;
  }

  .meter span.on[data-level='1'] {
    background: var(--bad);
  }

  .meter span.on[data-level='2'] {
    background: var(--warn);
  }

  .meter span.on[data-level='3'],
  .meter span.on[data-level='4'] {
    background: var(--ok);
  }

  .meter em {
    margin-left: 8px;
    font-style: normal;
    font-size: 12px;
    color: var(--fg-3);
  }

  .legal {
    margin: 0;
    font-size: 12px;
    color: var(--fg-3);
  }

  .legal .link {
    font-size: 12px;
    color: var(--fg-3);
    text-decoration: underline;
    text-underline-offset: 3px;
  }
</style>
