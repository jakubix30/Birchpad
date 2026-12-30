# Birchpad — Notepad++ Classic Fork

[English](README.md) · **Polski** · [Upstream: SecurityTrip/Birchpad](https://github.com/SecurityTrip/Birchpad) · [kalstein00/Birchpad](https://github.com/kalstein00/Birchpad)

> **Wersja forka:** `1.0.0-a` (połączony z `SecurityTrip/Birchpad` **`v1.0.0`** + poprawki logów i `Find All` z `kalstein00/Birchpad`)  
> Schemat wersji forka: `<wersja>-a`, `<wersja>-b`, `<wersja>-c`… aby zachować pełną spójność z bazowym `main` autora.

Fork edytora [Birchpad](https://github.com/SecurityTrip/Birchpad) nastawiony na **1:1 wygląd klasycznego Notepad++ Dark Mode Default (Zenburn)** — z ostrymi krawędziami, ikonami Fluent, kompaktowym interfejsem i dokowaniem/odłączaniem paneli. Zawiera też ulepszenia obsługi dużych logów oraz strumieniowego `Find All` z forka `kalstein00/Birchpad`.

![Birchpad Notepad++ Dark Theme](docs/screenshots/notepadpp-theme.png)

## Co zmienia ten fork?

- **Wbudowany motyw `Notepad++`** (`crates/theme/src/themes/notepadpp.toml`) — kolory 1:1 z `DarkModeDefault.xml` i `config.xml` (edytor `#3f3f3f`, bieżąca linia `#101010`, margines `#0c0c0c`, akcent `#80d4b2`, neutralny ciemny pasek menu `#202020`).
- **Ostre rogi (`0px`) i klasyczny układ** — w motywie `Notepad++` wyłącza się tryb *Workbench* (brak lewego paska narzędzi, brak zaokrąglonych kart).
- **Ikony paska narzędzi z Notepad++** — 31 oficjalnych ikon Fluent (`#DEDEDE` + `#4CC2FF`) oraz 3 własne dopasowane ikony w tym samym stylu: **Terminal**, **Clipboard History** i **Character Panel** umieszczone obok pozostałych paneli.
- **Przełącznik ikony aplikacji na żywo** — `Settings > Preferences > Appearance > App icon` (`Notepad++` / `Birchpad`), zmiana przez Win32 `WM_SETICON` bez restartu. Domyślna ikona `.exe` i okna to oficjalna ikona Notepad++.
- **Górny pasek menu** — kompaktowy (`22px`), hover od krawędzi do krawędzi oraz przyciski po prawej: **`+`** (nowy plik), **`▼`** (lista otwartych kart jako rozwijane menu z `✓`), **`×`** (zamknij aktywną kartę).
- **Karty** — wysokość `23px`, grubszy zielony pasek aktywnej karty (`3px`), tło aktywnej karty dopasowane do edytora (`#3f3f3f`), tooltip z pełną ścieżką pliku po najechaniu.
- **`Document List` po prawej stronie** — 3 kolumny (`Name | Ext. | Path`) z **zmianą szerokości przez przeciąganie**, wyrównanymi liniami podziału, ucinaniem `...`, ciemnoszarym aktywnym wierszem i niebieskim hoverem. Reaguje na zmianę motywu w `Style Configurator`.
- **Kompaktowe dolne zakładki ikonowe w panelach bocznych** — zero ucinania nazw w nagłówku; gdy otwartych jest 2+ paneli po jednej stronie, na dole pojawia się wąski pasek `23px` z ikonami i tooltipami.
- **Przeciąganie i odłączanie paneli** — przeciągnij nagłówek lub ikonę panelu na lewy/prawy dock albo na środek (edytor), aby odłączyć go do osobnego, rozszerzalnego okna (albo użyj `↗`, `◧`, `◨`, `×`).
- **Osobne, rozszerzalne okna `Preferences` i `Style Configurator`** — mniejsza czcionka (`text_xs`), kolory w stylu Notepad++ (`#0078d7`), automatyczne zamykanie razem z głównym oknem aplikacji.
- **Poprawka przeciągania suwaka edytora** — przeciąganie scrollbara nie zacina się już przy przejechaniu myszką nad `Document List`.

## Budowanie

```powershell
cargo build -p birchpad
# lub release:
cargo build --release -p birchpad
```

Plik wynikowy: `target/debug/birchpad.exe` (lub `target/release/birchpad.exe`).

Po uruchomieniu wybierz motyw **`Notepad++`** w **`Settings > Style Configurator`**.
