# PLAYLE

A desktop app for managing your gaming library, discovering games and keeping track of what you play.

PLAYLE brings your Steam library and game discovery tools into one place, with a lightweight desktop interface built using Tauri.

## Features

- **Library** — browse your Steam games, playtime and recently played titles.
- **Game discovery** — search games, explore top sellers and view game details.
- **Arcade** — a random game picker for when you can't decide what to play.
- **Achievements** — view achievement progress for supported games.
- **Wishlist** — keep track of games you want to play.
- **Themes** — customize the interface with different themes and accent colors.
- **Localization** — English, Polish and Russian languages.
- **Game launching** — launch installed Steam games directly from the app.

## Releases

### [0.4.1 - newest release](https://github.com/nonamehiq/playle/releases/v0.4.1)
- Linux support on top of Windows (Tested on: Ubuntu 26.04, Arch 30.12.2026)
- Added polish language option
- Daily gamemode added

To get a fully working executable see [releases page](https://github.com/nonamehiq/playle/releases)

## Tech stack

- **Tauri 2** — desktop framework
- **Rust** — native functionality and Steam integration
- **SvelteKit** — frontend
- **TypeScript** — frontend logic
- **FastAPI** — backend API
- **Steam Web API** — game and profile data

## Development

### Requirements

- Node.js
- Rust
- Tauri 2 prerequisites

### Setup

```bash
git clone https://github.com/nonamehiq/playle.git
cd playle
npm install
```

Run the development version:

```bash
npm run tauri dev
```

Build the application:

```bash
npm run tauri build
```

Build files are generated in:

```text
src-tauri/target/release/bundle/
```

## Steam configuration

PLAYLE uses your SteamID64 to retrieve your library and playtime.

You can configure it in **Settings**.

A personal Steam Web API key is optional. The application can use the PLAYLE API service instead.

## Roadmap

- [x] Steam library
- [x] Local game detection
- [x] Game launching
- [x] Playtime tracking
- [x] Game search and discovery
- [x] Achievement tracking
- [x] Wishlist
- [x] Themes and accent colors
- [x] Localization
- [x] Arcade game picker
- [x] Improved Linux support
- [ ] Additional platform integrations
- [ ] More recommendation features

## License

MIT License. See [LICENSE](LICENSE).
