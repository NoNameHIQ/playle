# Changelog

All notable changes to **PLAYLE** will be documented in this file.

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