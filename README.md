# femmeSoul

Desktop-компаньонка для Claude Code. Это прозрачное окно поверх экрана, где персонаж меняет эмоцию в зависимости от того, что сейчас делает Claude.

```
Claude Code ──hooks──> hooks/emit.mjs ──POST 127.0.0.1:47821/event──> оверлей (Tauri)
```

## Запуск

```sh
npm install
npm run hooks:install      # регистрирует хуки в ~/.claude/settings.json (бэкап: settings.json.bak-femmesoul)
npm run tauri dev          # или: npm run tauri build
```

Удалить хуки: `npm run hooks:uninstall`. Если оверлей не запущен, хук молча завершается и ничего не ломает.

## Эмоции

| Состояние  | Когда                                         |
|------------|-----------------------------------------------|
| thinking   | отправлен промпт / между тулами               |
| coding     | Edit, Write, MultiEdit, NotebookEdit          |
| reading    | Read, Grep, Glob, WebFetch, WebSearch         |
| running    | Bash                                          |
| delegating | Agent / Task                                  |
| error      | тул упал (держится ≥ 3 с)                     |
| waiting    | Notification: нужен ответ или разрешение      |
| done       | Stop, через 10 с переходит в idle             |
| idle       | ничего не происходит                          |
| sleepy     | 5 минут без активности                        |

Логика переходов лежит в `src/state.ts`, тесты запускаются через `npm test`.

## Спрайты

Картинки кладутся в `~/.config/femmesoul/assets/` (путь можно переопределить через `FEMMESOUL_ASSETS`):

- либо `<эмоция>.png|gif|webp|apng|jpg|svg`, например `coding.gif`;
- либо любые имена, а соответствие эмоциям задаётся в окне настроек (старый способ через `manifest.json`, см. `assets/manifest.example.json`, тоже работает).

Если для эмоции нет картинки, показывается `idle`, а если нет и его, то цветной кружок-плейсхолдер.
После замены файлов выбери в трее «Reload sprites» («Перезагрузить спрайты»).

Арт персонажей из чужих игр подходит только для личного использования, в публичный репозиторий его не коммить.

## Окно не мешает работе

Мышь ловит только сам персонаж. Всё вокруг него прозрачно для кликов и наведения, они проходят к окнам снизу.
Персонажа можно просто схватить левой кнопкой и перетащить. Позиция сохраняется в `~/.config/femmesoul/position.json`, при первом запуске он появляется в правом нижнем углу.

## Hyprland

На Hyprland оверлей — это layer-shell поверхность (namespace `femmesoul`), а не обычное окно. Причина: у плавающих и закреплённых окон Hyprland ловит мышь по всему прямоугольнику окна и ещё ~15 px рамки для ресайза, а область ввода игнорирует. Layer-поверхность учитывает область ввода, видна на всех рабочих столах, не берёт фокус и не рисует рамку. Перетаскивание работает так: Rust опрашивает позицию курсора через IPC-сокет Hyprland и двигает отступы поверхности. Нужна системная библиотека `gtk-layer-shell`.

Достаточно одного правила, чтобы не было анимации появления:

```lua
hl.layer_rule({match = {namespace = "^(femmesoul)$" }, no_anim = true})
```

`FEMMESOUL_NO_LAYER=1` запускает оверлей обычным окном. На других композиторах это происходит само. Для этого случая на Hyprland есть правила окна:

```lua
hl.window_rule({match = {class = "^(femmesoul)$", title = "^(femmeSoul)$" }, float = true})
hl.window_rule({match = {class = "^(femmesoul)$", title = "^(femmeSoul)$" }, pin = true})
hl.window_rule({match = {class = "^(femmesoul)$", title = "^(femmeSoul)$" }, size = { 260, 320 }})
hl.window_rule({match = {class = "^(femmesoul)$", title = "^(femmeSoul)$" }, border_size = 0})
hl.window_rule({match = {class = "^(femmesoul)$", title = "^(femmeSoul)$" }, no_shadow = true})
hl.window_rule({match = {class = "^(femmesoul)$", title = "^(femmeSoul)$" }, no_blur = true})
hl.window_rule({match = {class = "^(femmesoul)$", title = "^(femmeSoul)$" }, no_follow_mouse = true})
hl.window_rule({match = {class = "^(femmesoul)$", title = "^(femmeSoul)$" }, no_initial_focus = true})
hl.window_rule({match = {class = "^(femmesoul)$", title = "^(femmeSoul)$" }, no_anim = true})
hl.window_rule({match = {class = "^(femmesoul)$", title = "^(femmeSoul)$" }, no_dim = true})
hl.window_rule({match = {class = "^(femmesoul)$", title = "^(femmeSoul)$" }, opacity = "1.0 override 1.0 override"})
```

`no_focus` не ставь: с ним Hyprland совсем не передаёт окну мышь, и перетащить его будет нельзя.

## Окно настроек

Открывается из трея («Settings…», по-русски «Настройки…») или командой `curl -X POST 127.0.0.1:47821/settings`, её удобно повесить на бинд. Всё применяется сразу и сохраняется в `~/.config/femmesoul/settings.json`:

- **Вид:** язык интерфейса (по умолчанию английский; ещё русский, украинский, немецкий, французский, испанский, португальский, итальянский, польский, японский, китайский, корейский — переводится и окно настроек, и меню трея), размер (40–300%, низ персонажа остаётся на месте), непрозрачность, кнопка «вернуть в угол экрана».
- **Эмоции:** для каждой эмоции превью, выбор файла из папки спрайтов и кнопка «Показать», которая выводит эмоцию на оверлей на 4 секунды. Тут же кнопки «открыть папку» и «обновить список файлов».
- **Поведение:** минимальное время эмоции, сколько держится ошибка, через сколько «готово» сменяется на «отдыхает», а «отдыхает» на «засыпает».

## Переменные окружения

- `FEMMESOUL_PORT` — порт (по умолчанию 47821). Задать его нужно и оверлею, и в окружении Claude Code.
