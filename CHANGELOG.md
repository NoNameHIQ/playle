# Changelog

All notable changes to **PLAYLE** will be documented in this file.

## [0.4.7] - 2027-01-02

### Added
  - Fortnite support on the Epic game page: a Fortnite panel with Stats and Shop tabs.
  - Fortnite Stats tab: overall, solo, duo, and squad stats, plus battle pass level and progress.
  - Fortnite Shop tab: the current daily shop with item names, rarities, prices, and images.
  - FastAPI backend (`backend/`) with Fortnite endpoints for stats and shop. The backend holds the Fortnite API key, so app users do not need a key.
  - Fortnite username field in Settings (Integrations tab).
  - Settings Integrations tab with Riot and Fortnite cards.
  - A unique accent color for each of these themes: Deep Ocean, Slate Aurora, Midnight, Velvet Plum, Material Dark, OLED Black, Arctic Frost, Cobalt Sand, and Solarized Dark.
  - A separate blob (plasma background) palette for every theme.
### Changed
  - Text on accent buttons, badges, and icons now picks dark or white color by accent brightness. This fixes unreadable white text on light accents such as OLED Black and Midnight.
  - Custom accent on light themes now uses a darker text color.
  - Arctic Frost accent text is darker for better readability on white.
### Fixed
  - White text on light accents in buttons, play overlays, wave controls, arcade wheel, and settings buttons.
  - Removed an old backup file from the library page.

## [0.4.6] - 2027-01-01

### Added
  - Local Epic Games support: detection, launch, cover art, and session tracking, read directly from launcher manifests and drive folders without `reg.exe` or `cmd`.
  - Epic Games filter, cards, favorites, playtime, and last-played stats in the Library, plus a dedicated Epic game page.
  - Epic games in My Wave, shown with playtime and last-played data from session history.
  - Shared session artwork module so the Session page and the sidebar LIVE item show the Epic game banner and logo.
  - Panorama mode side arrows with `←`/`A` and `→`/`D` keybind labels.
### Changed
  - Panorama hero top row is compact, more transparent, and stays above the side arrows.
  - Cherry Blossom and Arctic Frost are now treated as light themes for the plasma background and light-only styling.
  - Epic catalog art is cached by file modification time to avoid re-parsing on every detection.
### Fixed
  - Type errors in My Wave when building Epic game lists.
  - Library accessibility and deprecated `class:` directive warnings.
  - Session tracking for Epic games (90 second launch timeout).