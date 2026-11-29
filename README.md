# NOVA Launcher

Неофициальный лаунчер для NOVA RP (GTA V, RAGE Multiplayer) на Tauri 2 и Svelte 5.

- Поиск RAGE:MP и всех копий GTA V (Legacy и Enhanced, Steam, Epic, Rockstar), переключение версии в настройках
- Выбор сервера с онлайном и очередью, запуск в один клик
- Отслеживание игры: статус «В игре», время сессии, закрытие игры из лаунчера
- NOVA ID — официальный сайт во встроенном окне
- Автообновление через релизы GitHub

## Сборка

```sh
npm ci
npm run app:dev
npm run app:build
```

Нужны Node 20+, Rust (MSVC) и WebView2.
