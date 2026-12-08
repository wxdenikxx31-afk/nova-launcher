# Data Schema — NOVA Launcher

Локальное хранилище лаунчера — JSON `%APPDATA%/ru.novarp.launcher(.beta)/launcher.json`, атомарно перезаписываемый через `launcher.json.tmp`. Это не общедоступная БД; схема нужна для миграций и безопасного handoff.

## `launcher.json` (версия данных 2)

```json
{
  "settings": {},
  "savedServer": [0, ""],
  "gamePath": "",
  "ragempPath": "",
  "installed": false,
  "revoked": [],
  "corePath": "",
  "authSession": ""
}
```

### Поля

| Поле | Тип | Назначение | Секретность |
|---|---|---|---|
| `settings` | object | пользовательские настройки UI/launcher | не секрет |
| `savedServer` | `[number, string]` | выбранный сервер и адрес | не секрет |
| `gamePath` | string | путь к GTA V | локальная пользовательская информация |
| `ragempPath` | string | путь к RAGE MP | локальная пользовательская информация |
| `installed` | boolean | отметка demo-установки ресурсов | не секрет |
| `revoked` | string[] | публичные id отозванных demo-сессий | не секрет |
| `corePath` | string | путь к внешнему ядру NOVA | локальная пользовательская информация |
| `authSession` | string | hex-encoded DPAPI blob с JSON `{v, id, login, token, issuedAt, remember}` | защищённый секрет; не расшифровывается вне текущего пользователя Windows |

## Миграция с версии 1

Версия 1 содержала:

```json
{
  "signedIn": true,
  "login": "player"
}
```

Проблемы версии 1: вход восстанавливался без токена, а логин лежал открытым текстом.

Правила миграции:

1. `signedIn` и `login` больше не используются как источник авторизации.
2. При первой записи обновлённого `launcher.json` эти поля удаляются естественным образом, потому что Rust `Data` их не сериализует.
3. Существующая v1-сессия не восстанавливается: пользователь входит заново один раз, после чего создаётся `authSession`.
4. Если `authSession` повреждён, не hex, не DPAPI или не JSON нужной версии — поле очищается, возвращается `not_signed_in`.

## Запрещённые поля

В `launcher.json` запрещено добавлять:

- пароли или их хэши локального происхождения;
- коды подтверждения;
- открытые access/refresh token;
- ключи подписи обновлений;
- Telegram/GitHub/API tokens.
