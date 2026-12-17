# Veilworks Steam Launcher!!!

i love femboys


Spokoloko launcher do gierek. Wymaga zainstalowanego oficjalnego Steam na Windows 10/11.

## Funkcje
- Sklep Steam (otwierany w domyslnej przegladarce).
- Biblioteka i znajomi w oficjalnym Steam.
- Strona gry, instalacja i uruchamianie przez Steam po podaniu numerycznego AppID.
- Dodatkowo lokalna lista skrotow do plikow EXE i instalatorow.
- Brak logowania przez Steam: uzywa sesji oficjalnego klienta.

## Kompilacja na Windows
Zainstaluj Rust z https://rustup.rs/ i Visual Studio Build Tools z workload `Desktop development with C++`.
W PowerShell w folderze projektu: (kiedys to jako exe wrzuce xd)

```powershell
cargo build --release
```

Plik wynikowy: `target\release\veilworks-steam.exe`.
Do testu bez budowania release: `cargo run`.

AppID odczytasz z adresu strony gry, np. `/app/570/` oznacza 570. Steam musi byc zainstalowany i zalogowany, a gra posiadana na koncie, jesli jest platna. Biblioteka skrotow: `%APPDATA%\veilworks-steam\games.json`.

Uwaga: polecenia lokalnych skrotow wykonywane sa przez `cmd /C`. Wprowadzaj tylko zaufane komendy. Sklep nie jest osadzony w aplikacji, nie ma automatycznej synchronizacji biblioteki ani wlasnego pobierania. Nie zweryfikowano kompilacji w tym srodowisku.

## Cholernie fajna ikona kota hakera anonimus opsec

Ikona `assets/veilworks-cat.ico` jest osadzana w pliku EXE podczas kompilacji Windows przez `build.rs` i `winres`. Po wykonaniu `cargo build --release` uruchom w PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -File .\Utworz_skrot_na_pulpicie.ps1
```

Skrypt tworzy na pulpicie skrot `Veilworks Steam.lnk` z ikona kota. Nie uruchamiaj go przed kompilacja. Nie przenos EXE po utworzeniu skrotu, inaczej skrot przestanie dzialac!!!

## Custom UI
Nowy ciemny interfejs z fioletowym akcentem: panel boczny, zakladki Glowna/Biblioteka/Sklep, baner z ronaldo i yuri, przyciski Steam i pasek statusu. Wersja jest zrodlem Rust i wymaga kompilacji Windows.

## Natywny Linux (Arch Linux) nie testowane

Wymaga Rust/Cargo i dzialajacego desktopu X11/Wayland. Bez Wine i bez Protona dla samej aplikacji. Steam na Linux musi byc zainstalowany, aby dzialaly polecenia `steam://`.

```bash
sudo pacman -S --needed rustup base-devel pkgconf libxkbcommon wayland libxcb xdg-utils
rustup default stable
./install-linux.sh
```

Instalator kompiluje aplikacje, kopiuje binarke do `~/.local/bin`, ikone kota do `~/.local/share/icons/hicolor/256x256/apps` i tworzy wpis menu `~/.local/share/applications/veilworks-steam.desktop`. Skroty gier na Linux uruchamiaja polecenia przez `sh -c` (np. `steam -applaunch 570`); windowsowe EXE wymagaja Wine/Proton. Biblioteka: `~/.config/veilworks-steam/games.json` lub `$XDG_CONFIG_HOME/veilworks-steam/games.json`.

Kod Linux nie zostal skompilowany ani uruchomiony w tym srodowisku.

## Automatyczne wykrywanie gier Steam
Po uruchomieniu Veilworks Steam odczytuje lokalne pliki `steamapps/libraryfolders.vdf` i `steamapps/appmanifest_*.acf`. Wykryte gry sa wyswietlane w zakladce Biblioteka bez kopiowania lub reinstalacji. Przycisk **Odswiez biblioteke Steam** ponownie skanuje katalogi. Przycisk **Graj** otwiera `steam://rungameid/<AppID>` w oficjalnym Steam.

Typowe lokalizacje: Windows `%ProgramFiles(x86)%\\Steam`, Linux `~/.local/share/Steam`, `~/.steam/steam`, `~/.steam/root`, Flatpak `~/.var/app/com.valvesoftware.Steam/.local/share/Steam`. Dodatkowe lokalizacje sa odczytywane z `libraryfolders.vdf`. Dla nietypowej instalacji ustaw zmienna srodowiskowa `VEILWORKS_STEAM_PATH` na katalog glowny Steam. Nie wymaga Steam Web API ani hasla. Wykrywa gry z manifestami, nie cala historie zakupow. Wymaga dzialajacego oficjalnego Steam do uruchamiania gier.


