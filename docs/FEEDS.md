# Удалённые ленты лаунчера

Адреса лент задаются в `src/lib/demo/content.json` → `feeds`. Пустая строка — лаунчер показывает встроенный демо-контент.
Разрешены только `https://`. Успешный ответ кэшируется в `%APPDATA%/<identifier>/cache/<имя>.json`; при обрыве сети отдаётся кэш, в ответе `source` = `remote | cache | demo | none`.

Каждая лента — либо массив, либо объект с ключом (`servers`, `news`, `changelog`, `mods`). Битые элементы пропускаются, недостающие поля получают значения по умолчанию.

| Лента | Ключ | Обязательные поля | Необязательные |
| --- | --- | --- | --- |
| `servers` | `servers` | `id`, `name` | `tag`, `online`, `maxPlayers`, `queue`, `multiplier`, `address`, `isOnline`, `isNew`, `recommended`, `ping`, `tags[]` (например `"ММ"`) |
| `news` | `news` | `slug`, `title` | `description`, `category`, `img`, `url`, `date`, `pinned`, `endsAt`, `content`, `views` |
| `changelog` (обновления игры) | `changelog` | `version` | `id`, `title`, `summary`, `publishedAt`, `entries[{id,type,content}]`, где `type` = `added \| changed \| fixed` |
| `mods` | `mods` | `id` (`[a-z0-9_-]`), `title` | `description`, `category`, `version`, `author`, `size`, `url`, `sha256` |

Опрос серверов — раз в 20 секунд, новости — раз в 10 минут (и кнопка «Обновить» на главной).

## Релизы лаунчера

Вкладка «Лаунчер» в «Обновлениях» читает GitHub Releases репозитория из `content.json` → `launcherRepo`. Черновики скрыты, пререлизы видны только при включённом бета-канале.

## Моды

- `url` пустой — демо-карточка: «установка» только помечает мод установленным.
- `url` задан — нужен `sha256` (64 hex-символа) и `https`; файл сохраняется в `%APPDATA%/<identifier>/mods/<id>/` только после совпадения суммы. В папку игры лаунчер ничего не копирует.

## session.json (контекст игровой сессии)

Пока игра запущена, лаунчер пишет `%APPDATA%/<identifier>/session.json` и удаляет его при закрытии игры:

```json
{ "server": { "id": 2, "name": "Horizon", "address": "10.0.0.12:22005" }, "edition": "legacy|enhanced|", "startedAt": 1765000000000, "launcherVersion": "4.0.3" }
```
