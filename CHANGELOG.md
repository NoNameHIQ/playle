# Changelog

All notable changes to **PLAYLE** will be documented in this file.

## [0.4.4] - 2026-12-31


### Changed
- Refined the global UI material system.
- Improved visual consistency across application components.
- Enhanced integration between Liquid Glass and PLAYLE themes.
- Improved background and interface layer composition.

### Fixed
- Fixed visual layering and transparency issues.
- Improved text and UI element visibility over animated backgrounds.
- Fixed several layout and styling inconsistencies.
- Drastically improved performance of liquid Glass
- PLAYLE daily now uses local pricing
- Contrast issues with dark and light themes on glass fixed

### Notes
- The Liquid Glass Overhaul is still in beta.
- Performance overhead is currently high and may affect application responsiveness.
- Enable it at your own risk. It is recommended for experimentation rather than everyday use.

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