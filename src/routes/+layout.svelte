<script lang="ts">
  import PlasmaWave from "$lib/uix/PlasmaWave.svelte";
  import LiquidGlass from "$lib/uix/LiquidGlass.svelte";
  import Titlebar from "$lib/components/Titlebar.svelte";

  import { onMount } from "svelte";
  import { page } from "$app/stores";
  import { getVersion } from "@tauri-apps/api/app";

  import {
    getConfig,
    getWishlist,
    getActiveSession,
    type ActiveSession,
    type GameSession
  } from "$lib/api";

  import {
    epicArt,
    getSessionThumb,
    loadEpicArt
  } from "$lib/sessionArt";

  import "$lib/styles/global.css";
  import "$lib/styles/themes.css";
  import "$lib/styles/materials.css";
  import "$lib/styles/components.css";
  import "$lib/styles/animations.css";
  import "$lib/styles/layout.css";

  import {
    setConfigState,
    setWishlistState,
    initLanguage,
    initCurrency,
    initAccent,
    initTheme,
    initMaterial,
    language,
    material,
    interactiveBackground,
    initInteractiveBackground,
    panoramaActive,
    setPanoramaMode
  } from "$lib/store";

  import {
    steamBrowserOpen,
    steamBrowserFrameBounds,
    backSteamBrowser,
    forwardSteamBrowser,
    reloadSteamBrowser,
    closeSteamBrowser
  } from "$lib/steamBrowser";

  import { t } from "$lib/i18n";

  let { children } = $props();

  let appVersion = $state("...");
  let activeSession = $state<ActiveSession | null>(null);

  let plasmaColors = $state<[string, string]>(["#7657ff", "#287bff"]);
  let isLightTheme = $state(false);

  function resolveLightTheme(root: HTMLElement, systemLight: boolean): boolean {
    const themeName = root.dataset.theme ?? "";
    if (
      themeName === "light" ||
      themeName === "cherry" ||
      themeName === "arctic-frost"
    ) {
      return true;
    }
    if (themeName === "system") return systemLight;
    return false;
  }

  function formatSessionTime(seconds: number): string {
    const hours = Math.floor(seconds / 3600);
    const minutes = Math.floor((seconds % 3600) / 60);
    const secs = seconds % 60;

    return [hours, minutes, secs]
      .map((value) => String(value).padStart(2, "0"))
      .join(":");
  }

  function hideSessionImage(event: Event) {
    if (event.currentTarget instanceof HTMLImageElement) {
      event.currentTarget.style.display = "none";
    }
  }

  function getCover(session: ActiveSession | GameSession): string {
    if (session.platform === "epic") {
      void loadEpicArt();
    }

    return getSessionThumb(session, $epicArt);
  }

  onMount(() => {
    initLanguage();
    initCurrency();
    initTheme();
    initMaterial();
    initAccent();
    initInteractiveBackground();

    const root = document.documentElement;
    const systemTheme = window.matchMedia("(prefers-color-scheme: light)");
    let rafId: number | null = null;

    const syncPlasmaColors = () => {
      rafId = null;
      const styles = getComputedStyle(root);
      const nextLight = resolveLightTheme(root, systemTheme.matches);
      const primary = styles.getPropertyValue("--blob-primary").trim() || "#7657ff";
      const secondary = styles.getPropertyValue("--blob-secondary").trim() || "#287bff";

      if (nextLight !== isLightTheme) isLightTheme = nextLight;
      if (plasmaColors[0] !== primary || plasmaColors[1] !== secondary) {
        plasmaColors = [primary, secondary];
      }
    };

    const scheduleSync = () => {
      if (rafId !== null) return;
      rafId = requestAnimationFrame(syncPlasmaColors);
    };

    syncPlasmaColors();

    const themeObserver = new MutationObserver(scheduleSync);
    themeObserver.observe(root, {
      attributes: true,
      attributeFilter: ["data-theme"]
    });

    systemTheme.addEventListener("change", scheduleSync);

    void Promise.allSettled([
      getConfig().then(setConfigState),
      getWishlist().then(setWishlistState),
      getVersion()
        .then((v) => (appVersion = v))
        .catch(() => (appVersion = "Unknown"))
    ]);

    let disposed = false;
    let sessionInFlight = false;

    const checkActiveSession = async () => {
      if (disposed || sessionInFlight || document.hidden) return;
      sessionInFlight = true;
      try {
        const next = await getActiveSession();
        if (!disposed) {
          activeSession = next;

          if (next?.platform === "epic") {
            void loadEpicArt();
          }
        }
      } catch {
        if (!disposed) activeSession = null;
      } finally {
        sessionInFlight = false;
      }
    };

    const handleVisibilityChange = () => {
      if (!document.hidden) void checkActiveSession();
    };

    void checkActiveSession();
    const sessionCheckInterval = setInterval(checkActiveSession, 2500);
    document.addEventListener("visibilitychange", handleVisibilityChange);

    return () => {
      disposed = true;
      clearInterval(sessionCheckInterval);
      document.removeEventListener("visibilitychange", handleVisibilityChange);
      if (rafId !== null) cancelAnimationFrame(rafId);
      themeObserver.disconnect();
      systemTheme.removeEventListener("change", scheduleSync);
    };
  });

  const icons = {
    search: "M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM20 20l-4-4",
    library: "M4 4h6v16H4zM14 4h6v16h-6z",
    heart: "M12 20S4 15 4 9a4 4 0 0 1 8-1 4 4 0 0 1 8 1c0 6-8 11-8 11z",
    wave: "M3 9c3-4 6 4 9 0s6-4 9 0M3 16c3-4 6 4 9 0s6-4 9 0",
    daily: "M12 3v18M3 12h18M5.6 5.6l12.8 12.8M18.4 5.6L5.6 18.4",
    wheel: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 3v18M3 12h18",
    settings: "M4 7h10M18 7h2M4 17h2M10 17h10M16 5v4M8 15v4"
  };

  const nav = [
    { href: "/", key: "nav.discover", icon: icons.search },
    { href: "/library", key: "nav.library", icon: icons.library },
    { href: "/wishlist", key: "nav.wishlist", icon: icons.heart },
    { href: "/myWave", key: "nav.myWave", icon: icons.wave },
    { href: "/daily", key: "nav.daily", icon: icons.daily },
    { href: "/wheel", key: "nav.wheel", icon: icons.wheel },
    { href: "/settings", key: "nav.settings", icon: icons.settings }
  ] as const;

  const isLiquidGlass = $derived($material === "liquid-glass");
  const currentPath = $derived($page.url.pathname);

  $effect(() => {
    if (!currentPath.startsWith("/library")) {
      setPanoramaMode(false);
    }
  });
</script>

<div class="app">
  <div class="app-root">
    <Titlebar />

    <div class={{"app-shell":true, "panorama-active":$panoramaActive}}>
      {#if isLiquidGlass}
        <div class="plasma-background">
          <PlasmaWave
            colors={plasmaColors}
            speed={0.8}
            brightness={isLightTheme ? 0.56 : 0.3}
            glow={isLightTheme ? 0.80 : 0.5}
            core={0.22}
            opacity={isLightTheme ? 0.8 : 0.42}
            quality={0.65}
            mouseInteraction={$interactiveBackground}
            thickness={0.3}
            intro={true}
            lightMode={isLightTheme}
          />
        </div>
      {/if}

      <aside class={{ sidebar: true, collapsed: $panoramaActive,  "panorama-acrylic": $panoramaActive }}>
      {#if isLiquidGlass && !$panoramaActive}
        <LiquidGlass
          containerClass="sidebar-glass-layer"
          radius={22}
          border={0.055}
          dim={0.045}
          aberration={30}
          frost={0.025}
          blur={3}
          scale={-95}
          rOffset={-4}
          gOffset={0}
          bOffset={6}
        />
      {/if}

        <div class="sidebar-content">
          <div class="logo">
            <div class="logo-mark">
              <span class="play-icon">▶</span>
            </div>

            <div class="logo-info label">
              <span class="logo-title">PLAYLE</span>
              <span class="logo-subtitle">YOUR GAME COMPANION</span>
            </div>
          </div>

          <div class="nav-caption label">
            {t("nav.menu", $language)}
          </div>

          <nav>
            {#each nav as item (item.href)}
              {#if item.href === "/settings" && activeSession}
                <a
                  href="/session"
                  title={`${activeSession.gameName} · ${formatSessionTime(activeSession.elapsedSeconds)}`}
                  class={{
                    "nav-item": true,
                    "session-nav": true,
                    active: currentPath === "/session"
                  }}
                >
                  <div class="session-game-cover">
                    <img
                      src={getCover(activeSession)}
                      alt=""
                      onerror={hideSessionImage}
                    />
                    <span class="session-cover-fallback">▶</span>
                  </div>

                  <div class="session-game-info label">
                    <span class="session-game-name">{activeSession.gameName}</span>
                    <span class="session-game-meta">
                      <span class="session-live-dot"></span>
                      <span>LIVE</span>
                      <span class="session-time">{formatSessionTime(activeSession.elapsedSeconds)}</span>
                    </span>
                  </div>
                </a>
              {/if}

              <a
                href={item.href}
                title={t(item.key, $language)}
                class={{
                  "nav-item": true,
                  active: currentPath === item.href,
                  bottom: item.href === "/settings"
                }}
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
        </div>
      </aside>

      {#if $steamBrowserOpen}
        <div class="steam-toolbar">
          <div class="browser-controls">
            <button type="button" onclick={backSteamBrowser} title="Back">←</button>
            <button type="button" onclick={forwardSteamBrowser} title="Forward">→</button>
            <button type="button" onclick={reloadSteamBrowser} title="Reload">↻</button>
          </div>

          <div class="browser-address">
            <span>🔒</span>
            store.steampowered.com
          </div>

          <button
            type="button"
            class="browser-close"
            onclick={closeSteamBrowser}
            title="Close Steam Store"
          >
            ✕
          </button>
        </div>
      {/if}

      {#if $steamBrowserOpen && $steamBrowserFrameBounds}
        <div
          class="steam-browser-frame"
          style:left={`${$steamBrowserFrameBounds.x}px`}
          style:top={`${$steamBrowserFrameBounds.y}px`}
          style:width={`${$steamBrowserFrameBounds.width}px`}
          style:height={`${$steamBrowserFrameBounds.height}px`}
        ></div>
      {/if}

      <main class="content">
        <div class="inner">
          {@render children()}
        </div>
      </main>
    </div>
  </div>
</div>