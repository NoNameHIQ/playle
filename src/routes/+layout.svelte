<script lang="ts">
  import { onMount } from "svelte";
  import { page } from "$app/stores";
  import { getConfig, getWishlist } from "$lib/api";
  import { getVersion } from "@tauri-apps/api/app";
  import {
    setConfigState,
    setWishlistState,
    initLanguage,
    initCurrency,
    initAccent,
    language
  } from "$lib/store";
  import {
    steamBrowserOpen,
    backSteamBrowser,
    forwardSteamBrowser,
    reloadSteamBrowser,
    closeSteamBrowser
  } from "$lib/steamBrowser";

  import { t } from "$lib/i18n";

  let { children } = $props();
  let appVersion = $state("...");

  onMount(async () => {
    initLanguage();
    initCurrency();

    const savedTheme = localStorage.getItem("playle-theme") ?? "dark";
    document.documentElement.dataset.theme = savedTheme;

    initAccent();

    try {
      appVersion = await getVersion();
    } catch {
      appVersion = "Unknown";
    }
  });

  $effect(() => {
    getConfig().then(setConfigState).catch(() => {});
    getWishlist().then(setWishlistState).catch(() => {});
  });

  const icons = {
    search: "M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM20 20l-4-4",
    library: "M4 4h6v16H4zM14 4h6v16h-6z",
    heart: "M12 20S4 15 4 9a4 4 0 0 1 8-1 4 4 0 0 1 8 1c0 6-8 11-8 11z",
    wave: "M3 9c3-4 6 4 9 0s6-4 9 0M3 16c3-4 6 4 9 0s6-4 9 0",
    wheel: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 3v18M3 12h18",
    settings: "M4 7h10M18 7h2M4 17h2M10 17h10M16 5v4M8 15v4",
  };

  const nav = [
    { href: "/", key: "nav.discover", icon: icons.search },
    { href: "/library", key: "nav.library", icon: icons.library },
    { href: "/wishlist", key: "nav.wishlist", icon: icons.heart },
    { href: "/myWave", key: "nav.myWave", icon: icons.wave },
    { href: "/wheel", key: "nav.wheel", icon: icons.wheel },
    { href: "/settings", key: "nav.settings", icon: icons.settings },
  ] as const;
</script>

<div class="app">
  <aside class="sidebar">
    <div class="logo">
      <span class="mark">▶</span>
      <span class="label">Playle</span>
    </div>

    <div class="nav-caption label">{t("nav.menu", $language)}</div>

    <nav>
      {#each nav as item}
        <a
          href={item.href}
          title={t(item.key, $language)}
          class="nav-item"
          class:active={$page.url.pathname === item.href}
          class:bottom={item.href === "/settings"}
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d={item.icon} />
          </svg>
          <span class="label">{t(item.key, $language)}</span>
        </a>
      {/each}
    </nav>

    <div class="sidebar-footer">
      <div class="version label">PLAYLE DESKTOP</div>
      <div class="version-number label">{appVersion}</div>
    </div>
  </aside>
  {#if $steamBrowserOpen}
    <div class="steam-toolbar">
      <div class="browser-controls">
        <button onclick={backSteamBrowser} title="Back">←</button>
        <button onclick={forwardSteamBrowser} title="Forward">→</button>
        <button onclick={reloadSteamBrowser} title="Reload">↻</button>
      </div>

      <div class="browser-address">
        <span>🔒</span>
        store.steampowered.com
      </div>

      <button
        class="browser-close"
        onclick={closeSteamBrowser}
        title="Close Steam Store"
      >
        ✕
      </button>
    </div>
  {/if}
  <main class="content">
    <div class="inner">
      {@render children()}
    </div>
  </main>
</div>

<style>
  :global(*) {
    box-sizing: border-box;
  }

  /* DEFAULT DARK */
  :global(:root) {
    color-scheme: dark;

    --bg: #0f0f13;
    --sidebar-bg: #141419;
    --card-bg: #18181f;
    --input-bg: #111116;
    --hover-bg: #22222b;

    --border: #2a2a35;
    --border-subtle: #22222b;

    --text: #e8e8ec;
    --text-secondary: #9a9aa5;
    --text-muted: #666672;

    --accent: #7c6cff;
    --accent-hover: #9182ff;
    --accent-soft: #7c6cff24;
    --accent-text: #b3abff;

    --radius: 12px;
  }

  /* LIGHT */
  :global(:root[data-theme="light"]) {
    color-scheme: light;

    --bg: #f5f5f8;
    --sidebar-bg: #ffffff;
    --card-bg: #ffffff;
    --input-bg: #f5f5f8;
    --hover-bg: #ebebf2;

    --border: #dedee8;
    --border-subtle: #e8e8ef;

    --text: #202027;
    --text-secondary: #666675;
    --text-muted: #9292a0;

    --accent: #6b5cff;
    --accent-hover: #5948ed;
    --accent-soft: #6b5cff18;
    --accent-text: #5948ed;
  }

  /* MIDNIGHT */
  :global(:root[data-theme="midnight"]) {
    --bg: #080811;
    --sidebar-bg: #0d0d1b;
    --card-bg: #131326;
    --input-bg: #0b0b17;
    --hover-bg: #20203a;

    --border: #292945;
    --border-subtle: #1d1d35;

    --text: #e8e8ff;
    --text-secondary: #9999c2;
    --text-muted: #62628c;

    --accent: #8b5cf6;
    --accent-hover: #a78bfa;
    --accent-soft: #8b5cf626;
    --accent-text: #c4b5fd;
  }

  /* OLED */
  :global(:root[data-theme="oled"]) {
    --bg: #000000;
    --sidebar-bg: #000000;
    --card-bg: #080808;
    --input-bg: #000000;
    --hover-bg: #171717;

    --border: #252525;
    --border-subtle: #171717;

    --text: #f5f5f5;
    --text-secondary: #a0a0a0;
    --text-muted: #666666;

    --accent: #3b82f6;
    --accent-hover: #60a5fa;
    --accent-soft: #3b82f625;
    --accent-text: #93c5fd;
  }

  /* DRACULA */
  :global(:root[data-theme="dracula"]) {
    --bg: #282a36;
    --sidebar-bg: #21222c;
    --card-bg: #343746;
    --input-bg: #21222c;
    --hover-bg: #44475a;

    --border: #44475a;
    --border-subtle: #343746;

    --text: #f8f8f2;
    --text-secondary: #bdc0d0;
    --text-muted: #6272a4;

    --accent: #bd93f9;
    --accent-hover: #d0aaff;
    --accent-soft: #bd93f926;
    --accent-text: #ff79c6;
  }

  /* NORD */
  :global(:root[data-theme="nord"]) {
    --bg: #2e3440;
    --sidebar-bg: #272c36;
    --card-bg: #3b4252;
    --input-bg: #2e3440;
    --hover-bg: #434c5e;

    --border: #4c566a;
    --border-subtle: #3b4252;

    --text: #eceff4;
    --text-secondary: #d8dee9;
    --text-muted: #7b88a1;

    --accent: #88c0d0;
    --accent-hover: #8fdae8;
    --accent-soft: #88c0d026;
    --accent-text: #8fdae8;
  }

  /* TOKYO NIGHT */
  :global(:root[data-theme="tokyo-night"]) {
    --bg: #1a1b26;
    --sidebar-bg: #16161e;
    --card-bg: #24283b;
    --input-bg: #16161e;
    --hover-bg: #292e42;

    --border: #343b58;
    --border-subtle: #24283b;

    --text: #c0caf5;
    --text-secondary: #a9b1d6;
    --text-muted: #565f89;

    --accent: #7aa2f7;
    --accent-hover: #89b4fa;
    --accent-soft: #7aa2f726;
    --accent-text: #bb9af7;
  }

  /* CATPPUCCIN MOCHA */
  :global(:root[data-theme="catppuccin"]) {
    --bg: #1e1e2e;
    --sidebar-bg: #181825;
    --card-bg: #313244;
    --input-bg: #181825;
    --hover-bg: #45475a;

    --border: #45475a;
    --border-subtle: #313244;

    --text: #cdd6f4;
    --text-secondary: #bac2de;
    --text-muted: #6c7086;

    --accent: #cba6f7;
    --accent-hover: #d8b4fe;
    --accent-soft: #cba6f726;
    --accent-text: #f5c2e7;
  }

  /* FOREST */
  :global(:root[data-theme="forest"]) {
    --bg: #101914;
    --sidebar-bg: #0c1510;
    --card-bg: #19251d;
    --input-bg: #0c1510;
    --hover-bg: #263b2c;

    --border: #304635;
    --border-subtle: #233528;

    --text: #e1f0e4;
    --text-secondary: #a4c0aa;
    --text-muted: #637d69;

    --accent: #4ade80;
    --accent-hover: #86efac;
    --accent-soft: #4ade8026;
    --accent-text: #86efac;
  }

  /* CRIMSON */
  :global(:root[data-theme="crimson"]) {
    --bg: #140c0e;
    --sidebar-bg: #1a0e11;
    --card-bg: #251418;
    --input-bg: #150c0f;
    --hover-bg: #382027;

    --border: #492832;
    --border-subtle: #321b22;

    --text: #f8e8ec;
    --text-secondary: #c9a2ad;
    --text-muted: #80515e;

    --accent: #ef4444;
    --accent-hover: #f87171;
    --accent-soft: #ef444426;
    --accent-text: #fca5a5;
  }

  /* SUNSET */
  :global(:root[data-theme="sunset"]) {
    --bg: #1b1118;
    --sidebar-bg: #21131d;
    --card-bg: #2d1b29;
    --input-bg: #1b1118;
    --hover-bg: #422638;

    --border: #533149;
    --border-subtle: #3a2436;

    --text: #ffedf5;
    --text-secondary: #d8aec8;
    --text-muted: #946c88;

    --accent: #fb923c;
    --accent-hover: #fdba74;
    --accent-soft: #fb923c26;
    --accent-text: #f9a8d4;
  }

  /* SYSTEM */
  :global(:root[data-theme="system"]) {
    color-scheme: dark;
  }

  @media (prefers-color-scheme: light) {
    :global(:root[data-theme="system"]) {
      color-scheme: light;

      --bg: #f5f5f8;
      --sidebar-bg: #ffffff;
      --card-bg: #ffffff;
      --input-bg: #f5f5f8;
      --hover-bg: #ebebf2;

      --border: #dedee8;
      --border-subtle: #e8e8ef;

      --text: #202027;
      --text-secondary: #666675;
      --text-muted: #9292a0;

      --accent: #6b5cff;
      --accent-hover: #5948ed;
      --accent-soft: #6b5cff18;
      --accent-text: #5948ed;
    }
  }

  /* BODY */
  :global(body) {
    margin: 0;
    font-family: "Segoe UI", Inter, system-ui, -apple-system, sans-serif;
    background: var(--bg);
    color: var(--text);
    overflow: hidden;
    transition: background 0.25s ease, color 0.25s ease;
  }

  :global(::selection) {
    background: var(--accent-soft);
    color: var(--accent-text);
  }

  /* APP */
  .app {
    display: flex;
    width: 100%;
    height: 100dvh;
    overflow: hidden;
    background:
      radial-gradient(ellipse at 85% 0%, var(--accent-soft), transparent 38%),
      var(--bg);
  }

  /* SIDEBAR */
  .sidebar {
    width: 248px;
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    padding: 24px 14px 16px;
    background: var(--sidebar-bg);
    border-right: 1px solid var(--border-subtle);
    position: relative;
    z-index: 5;
    transition: width 0.25s ease, background 0.25s ease, border-color 0.25s ease;
  }

  .logo {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 10px 32px;
    font-size: 21px;
    font-weight: 800;
    letter-spacing: -0.8px;
    color: var(--text);
  }

  .mark {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    flex-shrink: 0;
    border-radius: 12px;
    background: linear-gradient(135deg, var(--accent), var(--accent-hover));
    color: #ffffff;
    font-size: 14px;
    box-shadow: 0 4px 18px var(--accent-soft);
    transition: transform 0.2s ease, box-shadow 0.2s ease;
  }

  .logo:hover .mark {
    transform: scale(1.06);
  }

  .nav-caption {
    padding: 0 14px 12px;
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 1.5px;
    color: var(--text-muted);
  }

  nav {
    display: flex;
    flex-direction: column;
    gap: 5px;
    flex: 1;
    min-height: 0;
  }

  .nav-item {
    position: relative;
    display: flex;
    align-items: center;
    gap: 13px;
    height: 46px;
    padding: 0 14px;
    border-radius: 12px;
    color: var(--text-secondary);
    text-decoration: none;
    font-size: 13.5px;
    font-weight: 550;
    white-space: nowrap;
    overflow: hidden;
    transition: background 0.18s ease, color 0.18s ease, transform 0.18s ease;
  }

  .nav-item:hover {
    background: var(--hover-bg);
    color: var(--text);
    transform: translateX(2px);
  }

  .nav-item.active {
    background: var(--accent-soft);
    color: var(--accent-text);
    font-weight: 650;
  }

  .nav-item.active::before {
    content: "";
    position: absolute;
    left: 0;
    top: 10px;
    bottom: 10px;
    width: 3px;
    border-radius: 0 4px 4px 0;
    background: var(--accent);
    box-shadow: 0 0 12px var(--accent);
  }

  .nav-item.bottom {
    margin-top: auto;
  }

  svg {
    width: 19px;
    height: 19px;
    flex-shrink: 0;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
    transition: transform 0.18s ease;
  }

  .nav-item:hover svg {
    transform: scale(1.08);
  }

  .sidebar-footer {
    margin-top: 12px;
    padding: 16px 14px;
    border-top: 1px solid var(--border-subtle);
    margin-bottom: 12px;
  }

  .version {
    font-size: 10px;
    font-weight: 600;
    letter-spacing: 1px;
    color: var(--text-muted);
  }

  .version-number {
    margin-top: 5px;
    font-size: 11px;
    font-weight: 500;
    letter-spacing: 0;
    color: var(--text-secondary);
  }

  /* CONTENT */
  .content {
    flex: 1;
    min-width: 0;
    min-height: 0;
    overflow: auto;
    scrollbar-gutter: stable;
    padding: 32px clamp(22px, 4vw, 52px);
    scroll-behavior: smooth;
  }

  .inner {
    width: 100%;
    max-width: 1400px;
    margin: 0 auto;
    animation: contentEnter 0.25s ease;
  }

  @keyframes contentEnter {
    from {
      opacity: 0;
      transform: translateY(5px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  /* SCROLLBAR */
  :global(*::-webkit-scrollbar) {
    width: 7px;
    height: 7px;
  }

  :global(*::-webkit-scrollbar-track) {
    background: transparent;
  }

  :global(*::-webkit-scrollbar-thumb) {
    background: var(--border);
    border-radius: 10px;
  }

  :global(*::-webkit-scrollbar-thumb:hover) {
    background: var(--text-muted);
  }

  /* RESPONSIVE */
  @media (max-width: 900px) {
    .sidebar {
      width: 76px;
      padding: 20px 10px 14px;
    }

    .logo {
      justify-content: center;
      padding: 0 0 28px;
    }

    .label,
    .nav-caption {
      display: none;
    }

    .nav-item {
      justify-content: center;
      padding: 0;
    }

    .sidebar-footer {
      text-align: center;
      padding: 14px 0 4px;
    }

    .content {
      padding: 24px;
    }
  }

  @media (max-width: 560px) {
    .sidebar {
      width: 62px;
      padding: 14px 7px;
    }

    .mark {
      width: 34px;
      height: 34px;
    }

    .logo {
      padding-bottom: 20px;
    }

    .nav-item {
      height: 42px;
    }

    .content {
      padding: 18px 14px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    *,
    *::before,
    *::after {
      animation-duration: 0.01ms !important;
      transition-duration: 0.01ms !important;
    }
  }
  .steam-toolbar {
    position: fixed;
    top: 0;
    left: 248px;
    right: 0;
    height: 56px;
    z-index: 20;

    display: flex;
    align-items: center;
    gap: 14px;
    padding: 0 18px;

    background: var(--sidebar-bg);
    border-bottom: 1px solid var(--border);
  }

  .browser-controls {
    display: flex;
    gap: 6px;
  }

  .steam-toolbar button {
    width: 34px;
    height: 34px;
    border: 1px solid var(--border);
    border-radius: 9px;
    background: var(--card-bg);
    color: var(--text);
    font-size: 18px;
    cursor: pointer;
  }

  .steam-toolbar button:hover {
    background: var(--hover-bg);
  }

  .browser-address {
    flex: 1;
    padding: 8px 14px;
    border: 1px solid var(--border);
    border-radius: 9px;
    color: var(--text-secondary);
    font-size: 12px;
  }

  .browser-close {
    color: #ef4444 !important;
  }

  @media (max-width: 900px) {
    .steam-toolbar {
      left: 76px;
    }
  }

  @media (max-width: 560px) {
    .steam-toolbar {
      left: 62px;
    }
  }
</style>
