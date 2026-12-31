# PLAYLE

**Your Game Companion.**

PLAYLE is a desktop companion for your Steam library. Discover games, manage your collection, track your gaming sessions and customize your entire experience — all in one lightweight application.

Built with **Tauri 2, Rust and Svelte 5**, PLAYLE combines native desktop functionality with a modern, customizable interface.

## Screenshots

### PLAYLE Daily
![PLAYLE Daily](assets/dailymode.png)

### Customization
![PLAYLE Customization](assets/playlecustomizationgimmick.png)

### Game Library
![PLAYLE Library](assets/playlelib.png)

### PLAYLE Wave
![PLAYLE Wave](assets/playlewave.png)

### Fortune Wheel
![PLAYLE Fortune Wheel](assets/playlewheel.png)

## Features

### Game Library
- Browse your Steam game collection.
- Track playtime and recently played games.
- Detect locally installed Steam games.
- Filter, sort and search your library.
- Manage favorite games and view DLC.

### Discover
- Search the Steam game catalog.
- Explore popular games and top sellers.
- View game details.
- Browse the Steam Store directly inside PLAYLE.

### My Wave
- Discover games based on your Steam profile.
- Explore personalized game recommendations.
- Separate recommendations for your installed games and overall library.

### Arcade
- **Fortune Wheel** — randomly pick a game from your collection.
- Launch installed games or open installation options for games you haven't installed.

### PLAYLE Daily
- A daily game-guessing experience.
- Test your knowledge of games through daily challenges.

### Gaming Features
- Steam achievement tracking.
- Wishlist management.
- Live Session tracking for games launched through PLAYLE.
- Direct launching of installed Steam games.

### Customization
- Multiple built-in themes.
- Custom accent colors.
- Different interface materials:
  - Liquid Glass
  - Acrylic
  - Solid
  - Glow
- Animated Plasma Wave background.
- Adjustable material appearance.
- English, Polish and Russian localization.

## Platforms

PLAYLE supports:

- **Windows** — desktop builds.
- **Linux** — desktop builds.

Linux builds have been tested on Ubuntu 26.04 and Arch Linux.

## Releases

**Current development version: 0.4.3**

Download available builds and installers from the [GitHub Releases](https://github.com/NoNameHIQ/playle/releases) page.

For development changes and version history, see [CHANGELOG.md](CHANGELOG.md).

## Tech Stack

| Technology | Purpose |
|---|---|
| Tauri 2 | Desktop application framework |
| Rust | Native functionality and Steam integration |
| Svelte 5 | Frontend framework |
| SvelteKit | Application structure |
| TypeScript | Frontend logic and type safety |
| FastAPI | Backend API |
| Steam Web API | Steam profile and game data |

## Getting Started

### Requirements

- Node.js 22+
- Rust stable
- npm
- Tauri 2 platform prerequisites

For Linux, install the required Tauri system dependencies for your distribution.

### Installation

Clone the repository:

```bash
git clone https://github.com/NoNameHIQ/playle.git
cd playle
```

Install dependencies:

```bash
npm ci
```

### Development

Start the application in development mode:

```bash
npm run tauri dev
```

### Production Build

Build the desktop application:

```bash
npm run tauri build
```

Build artifacts are generated in:

```text
src-tauri/target/release/bundle/
```

## Steam Configuration

PLAYLE uses your **SteamID64** to retrieve your Steam library and playtime.

You can configure your Steam details in **Settings**.

A personal Steam Web API key is optional. PLAYLE can use its shared API service instead.

Local Steam game detection is available independently of Steam account configuration, while full library access requires a SteamID64.

## Roadmap

- [x] Steam library integration
- [x] Local game detection
- [x] Game launching
- [x] Playtime tracking
- [x] Game discovery
- [x] Achievement tracking
- [x] Wishlist
- [x] My Wave recommendations
- [x] Fortune Wheel
- [x] PLAYLE Daily
- [x] Themes and accent customization
- [x] Custom UI materials
- [x] Animated background effects
- [x] Live Session tracking
- [x] Windows support
- [x] Linux support
- [ ] Additional platform integrations
- [ ] More recommendation features

## License

PLAYLE is released under the [MIT License](LICENSE).