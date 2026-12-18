# Linux: где что лежит (на 2026-12-18)

Ветка `notes` — только заметки, не для PR. Код лежит в ветках ниже.

## Открытые PR в gelenmedya/rustyfiles (все от `main`, независимы)

| PR | ветка | что |
|---|---|---|
| #3734 | см. PR | пакеты deb / rpm / AppImage |
| #3735 | см. PR | Copy / Cut / Paste внутри rustyfiles |
| #3751 | см. PR | сетевые места: SMB через GVfs, SFTP |
| #3755 | см. PR | открытие файлов, Open with |
| #3758 | см. PR | Home и боковая панель |
| #3777 | см. PR | поиск в подпапках |
| #3778 | см. PR | переименование и его отмена |
| #3779 | см. PR | картинки в PDF, Send to, Extract to |
| #3789 | `linux-disk-usage` | Disk usage |
| #3798 | `linux-document-preview` | превью документов (общий код с rf-win через `#[path]`) |
| #3809 | `linux-media-props` | сведения о картинках и звуке в панели предпросмотра |

#3802 (SQLite в превью не падает и не съедает память) уже смержен.

Скриншоты, которые надо перетащить в PR (если ещё не), лежат в `screenshots/`:
- #3789: `pr-du-home.png`, `pr-du-root.png`
- #3798: `pr-docs-docx.png`, `pr-docs-xlsx.png`, `pr-docs-sqlite.png`
- #3809: `pr-props-photo.png`, `pr-props-mp3.png`

## Готово, но не открыто

- `linux-duplicates`: вкладка Duplicates. Собрана поверх `linux-disk-usage` (первый коммит — коммит #3789).
  Открыть после того, как смержат #3789: смержить `upstream/main` в ветку, текст PR — `pr-bodies/pr-linux-duplicates.md`,
  скриншоты `pr-dupes-found.png`, `pr-dupes-moved.png`.

## Прочие ветки в форке

- `linux-integ`: интеграционная ветка с ноута, в ней смержены Linux-ветки (clipboard, network places, home/sidebar,
  open files, search) поверх main. Удобно, чтобы запустить «всё вместе».
- `linux-preview`, `addons-linux-try`, `pkg-test-on-fix`: ветки с ноута от 17–18 декабря, рабочие/пробные.
- `fix/linux-*`, `fix/active-tab-title-colour`, `fix/addons-linux-builds`, `fix/hyperdownload-linux-browsers`:
  локальные ветки с этого ПК от 17 декабря. Часть из них уже вошла в открытые PR под другими именами — перед
  работой сравнить с PR.

## Ноут (Ubuntu 25.04, ssh `rf-ubuntu`)

- Репозиторий `~/dev/rustyfiles`, worktree `~/dev/rf-linux-*`, общая папка сборки `CARGO_TARGET_DIR=~/dev/rustyfiles/target`.
- Сборка для проверки: `cargo build --profile fast -p rf-app --bin rustyfiles --bin directlook`.
  **Собирать оба бинарника**: Look (пробел) — отдельная программа `directlook`; если собрать только `rustyfiles`,
  Look запустит старый `directlook` из другой ветки.
- Worktree делят артефакты: перед сборкой `touch` изменённых файлов и смотреть, что в выводе
  `Compiling rf-linux (<нужный worktree>)`.
- GUI без своего рабочего стола: `laptop-bin/hx` и `laptop-bin/rfrun` (лежат в `~/bin`). `rfrun <папка>` поднимает Xvfb `:99`
  и запускает приложение с чистым конфигом `~/dev/run-cfg`; `hx click X Y`, `hx key space`, `hx shot out.png`, `hx wins`.
  `hx stop` гасит и Xvfb — после него `hx start` перед `hx run`.
- Wi-Fi ноута часто пропадает (энергосбережение выключено в `/etc/NetworkManager/conf.d/wifi-powersave-off.conf`);
  кабель надёжнее.

## Известное, что не работает на Linux

- Карточка при наведении не открылась на Xvfb ни разу, причину не искал.
- Wayland не проверялся, всё пробовалось на X11 (Xvfb).
- Разрешение видео, теги музыки, OGG/HEIC/RAW в сведениях — не читаются.

## Dock для Linux — план

Решено: «везде, где получится» (Wayland layer-shell и X11).

- В rf-app модуль `dock` закрыт `#[cfg(windows)]` (`crates/rf-app/src/lib.rs:66`, 74 файла, ~45 тыс. строк). На Linux вместо него
  `crates/rf-app/src/linux_stubs.rs` (`pub mod dock`), поэтому процесс дока не стартует вообще (`control::sync_process` — пустая).
  Прямые вызовы Windows в rf-app/dock только в 7 файлах (`start_drag.rs`, `hyperisland/view.rs`, `host.rs`, `control.rs`:
  `start_process` с `CommandExt` и др.).
- В `rf-win/src/dock` 65 файлов (~35 тыс. строк). Без вызовов Windows 25 из них — их можно собрать в rf-linux через `#[path]`
  (как docs в #3798; сначала проверить их `crate::`-зависимости): appmenu band empty_spot grow_panels hover hyperisland
  icon_shadow iconpick linkicon magnify ownpins pinorder preview recents resample size size_live spring startkeys startlist
  startpage startpane status_order tray_order tray_tip. Остальные 40 — писать под Linux.
- rf-gpui (rev 554c317) умеет `WindowKind::LayerShell` → KDE, Hyprland, sway. GNOME на Wayland сторонний док не пустит
  (только расширением Shell). X11: тип окна `_NET_WM_WINDOW_TYPE_DOCK` + struts через x11rb — он уже в Cargo.lock, но для
  rf-linux это новая зависимость, по AGENTS.md её сначала спросить в issue.
- Этапы: 1) док стартует, закреплённые программы + часы, запуск программ; 2) открытые окна и переключение
  (X11 EWMH, wlr-foreign-toplevel / KDE); 3) трей (StatusNotifierItem), звук/питание/сеть, меню «Пуск» из `.desktop`.
- Перед началом проверить, нет ли уже PR с Linux-доком, и судьбу #2869.
