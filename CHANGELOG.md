# Changelog

All notable changes to **PLAYLE** will be documented in this file.

## [0.4.5] - 2026-12-31

### Added
  - Riot Games local games support and laund
  - U.gg in launcher - integrated profile summary + match interface
  - Segmented platform filter (`All`, `Steam`, `Riot`) in the library module with `localStorage` state restoration.
  - Material theme overrides for the platform bar and DLC switch.
  - Cached config resolution (`getCachedConfig`) for region fallback in `MatchModal`.
### Changed
  - Kept the primary library toolbar focused on `All`, `Installed`, `Favorites`, search, and sort controls.
  - Synchronized `filtered`, `filteredRiot`, `filteredCount`, and Riot game card badges/hover behavior.
  - Replaced `{@const}` inside `MatchModal.svelte` loops with `$derived` collections (`spellRows`, `runeStyleRows`, team rosters).
### Fixed
  - Resetting empty-state filters now clears `platformFilter` back to `"all"` in both glass and standard surfaces.