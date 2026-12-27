
<script lang="ts">
  import { onMount } from "svelte";
  import {
    getConfig,
    saveConfig,
    detectSteam,
    type PlayleConfig
  } from "$lib/api";
  import {
    setConfigState,
    language,
    setLanguage,
    type Language,
    currency,
    setCurrency,
    type Currency
  } from "$lib/store";
  import { t } from "$lib/i18n";
  import { getVersion } from "@tauri-apps/api/app";
  import { check } from "@tauri-apps/plugin-updater";
  import { relaunch } from "@tauri-apps/plugin-process";

  const tr = (key: Parameters<typeof t>[0]) => t(key, $language);

  type Theme =
    | "dark" | "light" | "system" | "midnight" | "oled"
    | "dracula" | "nord" | "tokyo-night" | "catppuccin"
    | "forest" | "crimson" | "sunset";

  type ThemeOption = {
    id: Theme;
    name: string;
    description: string;
    colors: [string, string, string];
  };

  const themes: ThemeOption[] = [
    { id: "dark", name: "Dark", description: "theme.dark", colors: ["#0f0f13", "#18181f", "#7c6cff"] },
    { id: "light", name: "Light", description: "theme.light", colors: ["#f5f5f8", "#ffffff", "#6b5cff"] },
    { id: "system", name: "System", description: "theme.system", colors: ["#30303a", "#eeeeee", "#7c6cff"] },
    { id: "midnight", name: "Midnight", description: "theme.midnight", colors: ["#080811", "#131326", "#8b5cf6"] },
    { id: "oled", name: "OLED Black", description: "theme.oled", colors: ["#000000", "#080808", "#3b82f6"] },
    { id: "dracula", name: "Dracula", description: "theme.dracula", colors: ["#282a36", "#343746", "#bd93f9"] },
    { id: "nord", name: "Nord", description: "theme.nord", colors: ["#2e3440", "#3b4252", "#88c0d0"] },
    { id: "tokyo-night", name: "Tokyo Night", description: "theme.tokyoNight", colors: ["#1a1b26", "#24283b", "#7aa2f7"] },
    { id: "catppuccin", name: "Catppuccin", description: "theme.catppuccin", colors: ["#1e1e2e", "#313244", "#cba6f7"] },
    { id: "forest", name: "Forest", description: "theme.forest", colors: ["#101914", "#19251d", "#4ade80"] },
    { id: "crimson", name: "Crimson", description: "theme.crimson", colors: ["#140c0e", "#251418", "#ef4444"] },
    { id: "sunset", name: "Sunset", description: "theme.sunset", colors: ["#1b1118", "#2d1b29", "#fb923c"] }
  ];

  const accentPresets = [
    "#7c6cff", "#3b82f6", "#06b6d4", "#14b8a6",
    "#22c55e", "#84cc16", "#eab308", "#f97316",
    "#ef4444", "#ec4899", "#d946ef", "#a855f7"
  ];

  const currencies: { id: Currency; name: string; symbol: string }[] = [
    { id: "PLN", name: "Polish Złoty", symbol: "zł" },
    { id: "EUR", name: "Euro", symbol: "€" },
    { id: "USD", name: "US Dollar", symbol: "$" },
    { id: "GBP", name: "British Pound", symbol: "£" },
    { id: "BYN", name: "Belarusian Ruble", symbol: "Br" }
  ];

  let config = $state<PlayleConfig>({
    steam_api_key: null,
    steam_id64: null,
    steam_install_path: null,
    experimental_tray: true,
    experimental_session_tracking: true
  });

  let saving = $state(false);
  let saved = $state(false);
  let loading = $state(true);
  let detected = $state<string | null>(null);
  let errorMessage = $state("");

  let theme = $state<Theme>("dark");
  let accentColor = $state("#7c6cff");

  let activeTab = $state("general");
    // --- App updater ---

  let currentVersion = $state("0.3.5");

  let updateStatus = $state<
    "idle" | "checking" | "latest" | "available" |
    "downloading" | "installed" | "error"
  >("idle");

  let availableUpdate = $state<Awaited<ReturnType<typeof check>>>(null);

  let updateError = $state("");
  let downloadProgress = $state(0);
  let downloadedBytes = $state(0);
  let totalBytes = $state(0);

  const updateText = (ru: string, en: string) =>
    $language === "ru" ? ru : en;

  const sections = [
    { id: "general", icon: "⚙", title: "settings.navGeneral", description: "settings.navGeneralDescription" },
    { id: "steam", icon: "🎮", title: "settings.navSteam", description: "settings.navSteamDescription" },
    { id: "appearance", icon: "✦", title: "settings.navAppearance", description: "settings.navAppearanceDescription" },
    { id: "experimental", icon: "⚗", title: "settings.navExperimental", description: "settings.navExperimentalDescription" },
    { id: "about", icon: "ⓘ", title: "settings.navAbout", description: "settings.navAboutDescription" }
  ] as const;

  onMount(async () => {
    try {
      currentVersion = await getVersion();
    } catch (error) {
      console.error("Failed to get application version:", error);
    }
    const savedTheme = localStorage.getItem("playle-theme") as Theme | null;

    theme = savedTheme && themes.some((item) => item.id === savedTheme)
      ? savedTheme
      : "dark";

    const savedAccent = localStorage.getItem("playle-accent");
    accentColor = savedAccent ?? themes.find((item) => item.id === theme)!.colors[2];

    applyTheme();

    if (savedAccent) applyAccent();
    else clearAccentOverride();

    try {
      const loaded = await getConfig();

      config = {
        ...loaded,
        experimental_tray: loaded.experimental_tray ?? true,
        experimental_session_tracking: loaded.experimental_session_tracking ?? true
      };

      detected = await detectSteam();
    } catch (error) {
      console.error("Failed to load settings:", error);
      errorMessage = tr("settings.loadError");
    } finally {
      loading = false;
    }
  });

  function changeLanguage(value: Language) {
    setLanguage(value);
  }

  function changeCurrency(value: Currency) {
    setCurrency(value);
  }

  function applyTheme() {
    document.documentElement.dataset.theme = theme;
    localStorage.setItem("playle-theme", theme);
  }

  function lighten(hex: string, amount: number): string {
    const clean = hex.replace("#", "");
    const r = parseInt(clean.substring(0, 2), 16);
    const g = parseInt(clean.substring(2, 4), 16);
    const b = parseInt(clean.substring(4, 6), 16);

    const adjust = (value: number) =>
      Math.min(255, Math.round(value + (255 - value) * amount / 100))
        .toString(16)
        .padStart(2, "0");

    return `#${adjust(r)}${adjust(g)}${adjust(b)}`;
  }

  function applyAccent() {
    const root = document.documentElement;

    root.style.setProperty("--accent", accentColor);
    root.style.setProperty("--accent-hover", lighten(accentColor, 15));
    root.style.setProperty("--accent-soft", `${accentColor}26`);
    root.style.setProperty("--accent-text", lighten(accentColor, 25));

    localStorage.setItem("playle-accent", accentColor);
  }

  function clearAccentOverride() {
    const root = document.documentElement;

    root.style.removeProperty("--accent");
    root.style.removeProperty("--accent-hover");
    root.style.removeProperty("--accent-soft");
    root.style.removeProperty("--accent-text");

    localStorage.removeItem("playle-accent");
  }

  function changeAccent(value: string) {
    accentColor = value;
    applyAccent();
  }

  function changeTheme(value: Theme) {
    theme = value;
    applyTheme();

    if (!localStorage.getItem("playle-accent")) {
      accentColor = themes.find((item) => item.id === theme)!.colors[2];
      clearAccentOverride();
    }
  }

  function resetAccent() {
    accentColor = themes.find((item) => item.id === theme)!.colors[2];
    clearAccentOverride();
  }

  function useDetected() {
    if (detected) config.steam_install_path = detected;
  }

    async function checkForUpdates() {
    if (updateStatus === "checking" || updateStatus === "downloading") return;

    updateStatus = "checking";
    updateError = "";
    downloadProgress = 0;

    try {
      if (availableUpdate) {
        await availableUpdate.close();
        availableUpdate = null;
      }

      const update = await check();

      if (!update) {
        updateStatus = "latest";
        return;
      }

      availableUpdate = update;
      updateStatus = "available";
    } catch (error) {
      console.error("Update check failed:", error);
      updateError = String(error);
      updateStatus = "error";
    }
  }

  async function installUpdate() {
    if (!availableUpdate || updateStatus === "downloading") return;

    updateStatus = "downloading";
    updateError = "";
    downloadedBytes = 0;
    totalBytes = 0;
    downloadProgress = 0;

    try {
      await availableUpdate.downloadAndInstall((event) => {
        switch (event.event) {
          case "Started":
            totalBytes = event.data.contentLength ?? 0;
            downloadedBytes = 0;
            break;

          case "Progress":
            downloadedBytes += event.data.chunkLength;

            if (totalBytes > 0) {
              downloadProgress = Math.min(
                100,
                Math.round((downloadedBytes / totalBytes) * 100)
              );
            }
            break;

          case "Finished":
            downloadProgress = 100;
            break;
        }
      });

      updateStatus = "installed";
      await relaunch();
    } catch (error) {
      console.error("Update installation failed:", error);
      updateError = String(error);
      updateStatus = "error";
    }
  }

  async function save() {
    saving = true;
    saved = false;
    errorMessage = "";

    try {
      await saveConfig(config);
      setConfigState(config);
      saved = true;
      window.setTimeout(() => (saved = false), 2200);
    } catch (error) {
      console.error("Failed to save settings:", error);
      errorMessage = tr("settings.saveError");
    } finally {
      saving = false;
    }
  }
</script>

<svelte:head>
  <title>{tr("settings.title")} | PLAYLE</title>
  <meta name="description" content={tr("settings.subtitle")} />
</svelte:head>

<div class="settings-page">
  <header class="page-header">
    <div>
      <div class="eyebrow"><span class="eyebrow-dot"></span>{tr("settings.personalization")}</div>
      <h1>{tr("settings.title")}<span>.</span></h1>
      <p>{tr("settings.subtitle")}</p>
    </div>

    <div class="header-icon">⚙</div>
  </header>

  <div class="settings-layout">
    <aside class="settings-sidebar">
      <div class="sidebar-label">{tr("settings.preferences")}</div>

      {#each sections as section}
        <button
          class="nav-item"
          class:active={activeTab === section.id}
          onclick={() => activeTab = section.id}
        >
          <span class="nav-icon">{section.icon}</span>
          <span class="nav-copy">
            <strong>{tr(section.title)}</strong>
            <small>{tr(section.description)}</small>
          </span>
          {#if activeTab === section.id}
            <span class="nav-indicator"></span>
          {/if}
        </button>
      {/each}

      <div class="sidebar-footer">
        <div class="sidebar-version">PLAYLE DESKTOP</div>
        <span>{tr("settings.localSettings")}</span>
      </div>
    </aside>

    <main class="settings-content">
      {#if loading}
        <div class="loading-panel">
          <span class="loader"></span>
          <p>{tr("settings.loadingConfig")}</p>
        </div>
      {:else}
        {#if activeTab === "general"}
          <section class="content-section">
            <div class="section-heading">
              <div>
                <span class="section-kicker">{tr("settings.categoryGeneral")}</span>
                <h2>{tr("settings.generalTitle")}</h2>
                <p>{tr("settings.generalDescription")}</p>
              </div>
              <span class="heading-icon">⚙</span>
            </div>

            <div class="setting-card">
              <div class="setting-card-heading">
                <div>
                  <h3>{tr("settings.languageTitle")}</h3>
                  <p>{tr("settings.languageDescription")}</p>
                </div>
                <span class="setting-symbol">文</span>
              </div>

              <div class="choice-grid two-columns">
                <button class="choice-card" class:selected={$language === "en"} onclick={() => changeLanguage("en")}>
                  <span class="choice-flag">🇬🇧</span>
                  <span><strong>English</strong><small>{tr("settings.englishDescription")}</small></span>
                  {#if $language === "en"}<span class="choice-check">✓</span>{/if}
                </button>

                <button class="choice-card" class:selected={$language === "ru"} onclick={() => changeLanguage("ru")}>
                  <span class="choice-flag">🇷🇺</span>
                  <span><strong>Русский</strong><small>{tr("settings.russianDescription")}</small></span>
                  {#if $language === "ru"}<span class="choice-check">✓</span>{/if}
                </button>
              </div>
            </div>

            <div class="setting-card">
              <div class="setting-card-heading">
                <div>
                  <h3>{tr("settings.currencyTitle")}</h3>
                  <p>{tr("settings.currencyDescription")}</p>
                </div>
                <span class="setting-symbol">¤</span>
              </div>

              <div class="currency-grid">
                {#each currencies as item}
                  <button
                    class="currency-option"
                    class:selected={$currency === item.id}
                    onclick={() => changeCurrency(item.id)}
                  >
                    <strong>{item.id}</strong>
                    <span>{item.name}</span>
                    <small>{item.symbol}</small>
                    {#if $currency === item.id}<span class="currency-check">✓</span>{/if}
                  </button>
                {/each}
              </div>

              <p class="inline-hint">{tr("settings.currencyHint")}</p>
            </div>
          </section>
        {:else if activeTab === "steam"}
          <section class="content-section">
            <div class="section-heading">
              <div>
                <span class="section-kicker">{tr("settings.categorySteam")}</span>
                <h2>{tr("settings.steamTitle")}</h2>
                <p>{tr("settings.steamDescription")}</p>
              </div>
              <span class="heading-icon">🎮</span>
            </div>

            <div class="connection-status" class:connected={!!config.steam_id64}>
              <span class="connection-indicator"></span>
              <div>
                <strong>{config.steam_id64 ? tr("settings.steamConnected") : tr("settings.steamNotConnected")}</strong>
                <p>{config.steam_id64 ? tr("settings.steamConnectedDescription") : tr("settings.steamNotConnectedDescription")}</p>
              </div>
              <span class="connection-tag">{config.steam_id64 ? tr("settings.connected") : tr("settings.setup")}</span>
            </div>

            <div class="setting-card">
              <div class="setting-card-heading">
                <div>
                  <h3>{tr("settings.accountConfiguration")}</h3>
                  <p>{tr("settings.connectSteam")}</p>
                </div>
                <span class="setting-symbol">◎</span>
              </div>

              <div class="field">
                <label for="api-key">{tr("settings.apiKey")} <span>{tr("settings.optional")}</span></label>
                <input
                  id="api-key"
                  type="password"
                  placeholder={tr("settings.apiKeyPlaceholder")}
                  bind:value={config.steam_api_key}
                />
                <p class="field-hint">
                  {tr("settings.apiKeyHint")}
                  <a href="https://steamcommunity.com/dev/apikey" target="_blank" rel="noopener noreferrer">Steam Developer Portal ↗</a>
                </p>
              </div>

              <div class="field">
                <label for="steam-id">{tr("settings.steamId")}</label>
                <input id="steam-id" type="text" placeholder="76561198XXXXXXXXX" bind:value={config.steam_id64} />
                <p class="field-hint">
                  {tr("settings.findSteamId")}
                  <a href="https://steamid.io" target="_blank" rel="noopener noreferrer">steamid.io ↗</a>
                </p>
              </div>

              <div class="field last-field">
                <label for="steam-path">{tr("settings.installPath")}</label>
                <div class="path-control">
                  <input id="steam-path" type="text" placeholder={tr("settings.selectSteamFolder")} bind:value={config.steam_install_path} />
                  {#if detected}
                    <button class="secondary-button" onclick={useDetected}>{tr("settings.useDetected")}</button>
                  {/if}
                </div>

                {#if detected}
                  <p class="detected-path"><span></span>{tr("settings.autoDetected")} <strong>{detected}</strong></p>
                {:else}
                  <p class="field-hint">{tr("settings.notDetected")}</p>
                {/if}
              </div>
            </div>
          </section>
        {:else if activeTab === "appearance"}
          <section class="content-section">
            <div class="section-heading">
              <div>
                <span class="section-kicker">{tr("settings.categoryAppearance")}</span>
                <h2>{tr("settings.appearanceTitle")}</h2>
                <p>{tr("settings.appearanceDescription")}</p>
              </div>
              <span class="heading-icon">✦</span>
            </div>

            <div class="setting-card">
              <div class="setting-card-heading">
                <div>
                  <h3>{tr("settings.interfaceTheme")}</h3>
                  <p>{tr("settings.themeDescription")}</p>
                </div>
                <span class="current-value">{themes.find((item) => item.id === theme)?.name}</span>
              </div>

              <div class="theme-grid">
                {#each themes as item}
                  <button class="theme-option" class:selected={theme === item.id} onclick={() => changeTheme(item.id)} aria-pressed={theme === item.id}>
                    <div class="theme-preview" style={`--preview-bg:${item.colors[0]};--preview-card:${item.colors[1]};--preview-accent:${item.colors[2]}`}>
                      <div class="preview-sidebar">
                        <div class="preview-logo"></div>
                        <div class="preview-line active"></div>
                        <div class="preview-line"></div>
                        <div class="preview-line"></div>
                      </div>
                      <div class="preview-content">
                        <div class="preview-topbar"></div>
                        <div class="preview-cards"><i></i><i></i><i></i></div>
                        <div class="preview-button"></div>
                      </div>
                      {#if theme === item.id}<span class="preview-check">✓</span>{/if}
                    </div>
                    <span class="theme-name">{item.name}</span>
                    <span class="theme-description">{tr(item.description as Parameters<typeof t>[0])}</span>
                  </button>
                {/each}
              </div>
            </div>

            <div class="setting-card">
              <div class="setting-card-heading">
                <div>
                  <h3>{tr("settings.accentTitle")}</h3>
                  <p>{tr("settings.accentDescription")}</p>
                </div>
                <button class="text-button" onclick={resetAccent}>↺ {tr("settings.reset")}</button>
              </div>

              <div class="accent-current">
                <span class="accent-current-dot" style={`background:${accentColor}`}></span>
                <div><strong>{tr("settings.currentAccent")}</strong><small>{accentColor.toUpperCase()}</small></div>
                <div class="accent-sample"><span></span><span></span><span></span></div>
              </div>

              <div class="color-grid">
                {#each accentPresets as color}
                  <button
                    class="color-swatch"
                    class:selected={accentColor.toLowerCase() === color.toLowerCase()}
                    style={`--swatch:${color}`}
                    title={color}
                    aria-label={`${tr("settings.setAccent")} ${color}`}
                    onclick={() => changeAccent(color)}
                  >
                    {#if accentColor.toLowerCase() === color.toLowerCase()}✓{/if}
                  </button>
                {/each}
              </div>

              <div class="custom-color-row">
                <div><strong>{tr("settings.customColor")}</strong><small>{tr("settings.hexHint")}</small></div>
                <div class="custom-color-controls">
                  <input class="color-picker" type="color" bind:value={accentColor} oninput={applyAccent} aria-label={tr("settings.customColor")} />
                  <input class="hex-input" type="text" maxlength="7" bind:value={accentColor} onchange={() => {
                    if (/^#[0-9a-fA-F]{6}$/.test(accentColor)) applyAccent();
                  }} />
                </div>
              </div>
            </div>
          </section>
        {:else if activeTab === "experimental"}
          <section class="content-section">
            <div class="section-heading">
              <div>
                <span class="section-kicker">{tr("settings.categoryExperimental")}</span>
                <h2>{tr("settings.experimentalTitle")}</h2>
                <p>{tr("settings.experimentalDescription")}</p>
              </div>
              <span class="heading-icon">⚗</span>
            </div>

            <div class="experimental-notice">
              <span class="notice-icon">⚠</span>
              <p>{tr("settings.experimentalNotice")}</p>
            </div>

            <div class="setting-card">
              <div class="toggle-setting">
                <div class="toggle-icon">▣</div>
                <div class="toggle-copy">
                  <h3>{tr("settings.systemTray")}</h3>
                  <p>{tr("settings.systemTrayDescription")}</p>
                  <span class="toggle-detail">{tr("settings.systemTrayDetail")}</span>
                </div>
                <label class="switch">
                  <input type="checkbox" bind:checked={config.experimental_tray} />
                  <span class="switch-track"></span>
                </label>
              </div>

              <div class="card-divider"></div>

              <div class="toggle-setting">
                <div class="toggle-icon">◷</div>
                <div class="toggle-copy">
                  <h3>{tr("settings.sessionTracking")}</h3>
                  <p>{tr("settings.sessionTrackingDescription")}</p>
                  <span class="toggle-detail">{tr("settings.sessionTrackingDetail")}</span>
                </div>
                <label class="switch">
                  <input type="checkbox" bind:checked={config.experimental_session_tracking} />
                  <span class="switch-track"></span>
                </label>
              </div>
            </div>

            <div class="experimental-footnote">
              <span>ⓘ</span>
              <p>{tr("settings.experimentalLocalNote")}</p>
            </div>
          </section>
        {:else if activeTab === "about"}
          <section class="content-section">
            <div class="section-heading">
              <div>
                <span class="section-kicker">{tr("settings.categoryAbout")}</span>
                <h2>{tr("settings.aboutTitle")}</h2>
                <p>{tr("settings.aboutDescription")}</p>
              </div>
              <span class="heading-icon">ⓘ</span>
            </div>

            <div class="about-hero">
              <div class="about-logo">P</div>
              <div class="about-brand">
                <h3>PLAYLE<span>DESKTOP</span></h3>
                <p>{tr("settings.tagline")}</p>
                <span class="about-creator">by nonamehiq</span>
              </div>
              <div class="about-version">v{currentVersion}</div>
            </div>
            <div class="setting-card update-card">
              <div class="setting-card-heading">
                <div>
                  <h3>
                    {updateText("Обновления PLAYLE", "PLAYLE Updates")}
                  </h3>
                  <p>
                    {updateText(
                      "Проверяй наличие новых версий приложения.",
                      "Check for new versions of the application."
                    )}
                  </p>
                </div>

                <span class="setting-symbol">↻</span>
              </div>

              <div class="update-version-row">
                <div>
                  <span class="update-label">
                    {updateText("Установленная версия", "Installed version")}
                  </span>
                  <strong>v{currentVersion}</strong>
                </div>

                {#if updateStatus === "available" && availableUpdate}
                  <div class="update-available">
                    <span></span>
                    {updateText("Доступна новая версия", "New version available")}
                  </div>
                {:else if updateStatus === "latest"}
                  <div class="update-current">
                    <span>✓</span>
                    {updateText("Последняя версия", "Up to date")}
                  </div>
                {/if}
              </div>

              {#if updateStatus === "available" && availableUpdate}
                <div class="update-release">
                  <span>{updateText("Новая версия", "New version")}</span>
                  <strong>v{availableUpdate.version}</strong>
                </div>
              {/if}

              {#if updateStatus === "downloading"}
                <div class="update-progress">
                  <div class="update-progress-info">
                    <span>
                      {updateText("Загрузка обновления...", "Downloading update...")}
                    </span>
                    {#if totalBytes > 0}
                      <strong>{downloadProgress}%</strong>
                    {/if}
                  </div>

                  <div class="update-progress-track">
                    <div
                      class="update-progress-fill"
                      style={`width:${downloadProgress}%`}
                    ></div>
                  </div>

                  {#if totalBytes > 0}
                    <small>
                      {(downloadedBytes / 1048576).toFixed(1)} MB /
                      {(totalBytes / 1048576).toFixed(1)} MB
                    </small>
                  {/if}
                </div>
              {/if}

              {#if updateStatus === "installed"}
                <p class="update-success">
                  ✓ {updateText(
                    "Обновление установлено. Перезапуск приложения...",
                    "Update installed. Restarting application..."
                  )}
                </p>
              {/if}

              {#if updateStatus === "error"}
                <div class="update-error">
                  <strong>
                    {updateText("Не удалось обновить PLAYLE", "Update failed")}
                  </strong>
                  <small>{updateError}</small>
                </div>
              {/if}

              <div class="update-actions">
                {#if updateStatus === "available"}
                  <button
                    class="update-install-button"
                    onclick={installUpdate}
                  >
                    {updateText("Установить обновление", "Install update")}
                    <span>→</span>
                  </button>
                {:else}
                  <button
                    class="update-check-button"
                    onclick={checkForUpdates}
                    disabled={updateStatus === "checking" || updateStatus === "downloading"}
                  >
                    {#if updateStatus === "checking"}
                      <span class="button-spinner"></span>
                      {updateText("Проверка...", "Checking...")}
                    {:else if updateStatus === "downloading"}
                      <span class="button-spinner"></span>
                      {updateText("Загрузка...", "Downloading...")}
                    {:else}
                      ↻ {updateText("Проверить обновления", "Check for updates")}
                    {/if}
                  </button>
                {/if}
              </div>
            </div>
            <div class="setting-card">
              <div class="about-row"><span>{tr("settings.application")}</span><strong>PLAYLE Desktop</strong></div>
              <div class="about-row"><span>{tr("settings.platform")}</span><strong>Windows / Tauri 2</strong></div>
              <div class="about-row"><span>{tr("settings.dataStorage")}</span><strong>{tr("settings.localConfig")}</strong></div>
            </div>

            <div class="privacy-card">
              <span>🔒</span>
              <div><strong>{tr("settings.privacyTitle")}</strong><p>{tr("settings.privacyDescription")} <code>%APPDATA%/playle/config.json</code>. {tr("settings.privacyLocalOnly")}</p></div>
            </div>
          </section>
        {/if}

        {#if errorMessage}
          <div class="error-message"><span>!</span>{errorMessage}</div>
        {/if}
      {/if}
    </main>
  </div>

  <footer class="settings-footer">
    <div class="footer-status">
      <span class="status-dot"></span>
      <span>{tr("settings.changesHint")}</span>
    </div>

    <button class="save-button" onclick={save} disabled={saving || loading}>
      {#if saving}
        <span class="button-spinner"></span>{tr("settings.saving")}
      {:else if saved}
        <span>✓</span>{tr("settings.saved")}
      {:else}
        {tr("settings.saveChanges")} <span>→</span>
      {/if}
    </button>
  </footer>
</div>

<style>
  .settings-page {
    width: 100%;
    max-width: 1120px;
    padding: 8px 0 42px;
    color: var(--text);
  }

  .page-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 30px;
  }

  .eyebrow, .section-kicker {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--accent-text);
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 1.7px;
    text-transform: uppercase;
  }

  .eyebrow { margin-bottom: 9px; }
  .eyebrow-dot, .status-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 12px var(--accent);
  }

  .page-header h1 {
    margin: 0;
    font-size: 35px;
    font-weight: 850;
    letter-spacing: -1.5px;
  }

  .page-header h1 span { color: var(--accent); }
  .page-header p { margin: 7px 0 0; color: var(--text-secondary); font-size: 13px; }

  .header-icon {
    width: 54px;
    height: 54px;
    display: grid;
    place-items: center;
    border: 1px solid var(--border);
    border-radius: 16px;
    background: var(--card-bg);
    color: var(--accent);
    font-size: 25px;
  }

  .settings-layout {
    display: grid;
    grid-template-columns: 230px minmax(0, 1fr);
    align-items: start;
    gap: 20px;
  }

  .settings-sidebar {
    position: sticky;
    top: 18px;
    padding: 12px;
    border: 1px solid var(--border);
    border-radius: 15px;
    background: var(--card-bg);
  }

  .sidebar-label {
    padding: 9px 10px 12px;
    color: var(--text-muted);
    font-size: 9px;
    font-weight: 800;
    letter-spacing: 1.4px;
    text-transform: uppercase;
  }

  .nav-item {
    position: relative;
    display: flex;
    width: 100%;
    align-items: center;
    gap: 11px;
    padding: 11px 10px;
    margin-bottom: 4px;
    border: 1px solid transparent;
    border-radius: 10px;
    background: transparent;
    color: var(--text-secondary);
    text-align: left;
    cursor: pointer;
    transition: .18s ease;
  }

  .nav-item:hover { background: var(--hover-bg); color: var(--text); }
  .nav-item.active {
    border-color: var(--border);
    background: var(--accent-soft);
    color: var(--text);
  }

  .nav-icon {
    display: grid;
    width: 32px;
    height: 32px;
    flex-shrink: 0;
    place-items: center;
    border-radius: 9px;
    background: var(--hover-bg);
    font-size: 15px;
  }

  .nav-item.active .nav-icon { background: var(--accent); color: white; }
  .nav-copy { display: flex; min-width: 0; flex-direction: column; gap: 3px; }
  .nav-copy strong { font-size: 11px; font-weight: 750; }
  .nav-copy small { color: var(--text-muted); font-size: 9px; }
  .nav-indicator { width: 5px; height: 5px; margin-left: auto; border-radius: 50%; background: var(--accent); }

  .sidebar-footer {
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 15px 10px 5px;
    margin-top: 12px;
    border-top: 1px solid var(--border);
  }

  .sidebar-version { color: var(--text-secondary); font-size: 9px; font-weight: 800; letter-spacing: 1px; }
  .sidebar-footer span { color: var(--text-muted); font-size: 10px; }

  .settings-content { min-width: 0; }
  .content-section { display: flex; flex-direction: column; gap: 15px; }

  .section-heading {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 15px;
    padding: 5px 2px 9px;
  }

  .section-heading h2 { margin: 7px 0 5px; font-size: 23px; font-weight: 820; letter-spacing: -.6px; }
  .section-heading p { margin: 0; color: var(--text-secondary); font-size: 12px; line-height: 1.6; }
  .heading-icon {
    display: grid;
    width: 43px;
    height: 43px;
    flex-shrink: 0;
    place-items: center;
    border: 1px solid var(--border);
    border-radius: 13px;
    background: var(--card-bg);
    color: var(--accent);
    font-size: 19px;
  }

  .setting-card {
    padding: 21px;
    border: 1px solid var(--border);
    border-radius: 14px;
    background: var(--card-bg);
  }

  .setting-card-heading {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin-bottom: 18px;
  }

  .setting-card-heading h3, .toggle-copy h3 {
    margin: 0;
    font-size: 13px;
    font-weight: 780;
  }

  .setting-card-heading p, .toggle-copy p {
    margin: 5px 0 0;
    color: var(--text-secondary);
    font-size: 11px;
    line-height: 1.55;
  }

  .setting-symbol {
    display: grid;
    width: 34px;
    height: 34px;
    flex-shrink: 0;
    place-items: center;
    border-radius: 10px;
    background: var(--accent-soft);
    color: var(--accent-text);
    font-size: 16px;
  }

  .choice-grid { display: grid; gap: 10px; }
  .two-columns { grid-template-columns: repeat(2, minmax(0, 1fr)); }

  .choice-card {
    display: flex;
    align-items: center;
    gap: 11px;
    min-width: 0;
    padding: 13px;
    border: 1px solid var(--border);
    border-radius: 10px;
    background: var(--input-bg);
    color: var(--text);
    text-align: left;
    cursor: pointer;
    transition: .18s ease;
  }

  .choice-card:hover, .choice-card.selected { border-color: var(--accent); }
  .choice-card.selected { background: var(--accent-soft); }
  .choice-flag { font-size: 21px; }
  .choice-card > span:nth-child(2) { display: flex; flex: 1; flex-direction: column; gap: 4px; }
  .choice-card strong { font-size: 11px; }
  .choice-card small { color: var(--text-secondary); font-size: 9px; }
  .choice-check { color: var(--accent-text); font-size: 13px; font-weight: 900; }

  .currency-grid { display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: 8px; }
  .currency-option {
    position: relative;
    display: flex;
    min-width: 0;
    flex-direction: column;
    align-items: flex-start;
    gap: 5px;
    padding: 12px 10px;
    border: 1px solid var(--border);
    border-radius: 10px;
    background: var(--input-bg);
    color: var(--text);
    text-align: left;
    cursor: pointer;
    transition: .18s ease;
  }

  .currency-option:hover, .currency-option.selected { border-color: var(--accent); }
  .currency-option.selected { background: var(--accent-soft); }
  .currency-option strong { font-size: 11px; }
  .currency-option span { overflow: hidden; max-width: 100%; color: var(--text-secondary); font-size: 9px; text-overflow: ellipsis; white-space: nowrap; }
  .currency-option small { color: var(--accent-text); font-size: 11px; font-weight: 800; }
  .currency-check { position: absolute; top: 8px; right: 8px; color: var(--accent-text) !important; font-size: 11px !important; }
  .inline-hint { margin: 13px 0 0; color: var(--text-muted); font-size: 10px; line-height: 1.5; }

  .connection-status {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 14px 16px;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: var(--input-bg);
  }

  .connection-indicator { width: 9px; height: 9px; flex-shrink: 0; border-radius: 50%; background: #eab308; box-shadow: 0 0 10px #eab30866; }
  .connection-status.connected .connection-indicator { background: #22c55e; box-shadow: 0 0 10px #22c55e66; }
  .connection-status > div { flex: 1; min-width: 0; }
  .connection-status strong { font-size: 11px; }
  .connection-status p { margin: 4px 0 0; color: var(--text-secondary); font-size: 10px; }
  .connection-tag { padding: 5px 8px; border: 1px solid var(--border); border-radius: 6px; color: var(--text-secondary); font-size: 8px; font-weight: 800; letter-spacing: .8px; }

  .field { margin-bottom: 20px; }
  .last-field { margin-bottom: 0; }
  .field label { display: block; margin-bottom: 8px; font-size: 11px; font-weight: 750; }
  .field label span { color: var(--text-muted); font-size: 9px; font-weight: 500; }

  .field input:not(.color-picker), .hex-input {
    box-sizing: border-box;
    width: 100%;
    padding: 11px 13px;
    border: 1px solid var(--border);
    border-radius: 9px;
    outline: none;
    background: var(--input-bg);
    color: var(--text);
    font-size: 12px;
    transition: border-color .2s, box-shadow .2s;
  }

  .field input:focus, .hex-input:focus { border-color: var(--accent); box-shadow: 0 0 0 3px var(--accent-soft); }
  input::placeholder { color: var(--text-muted); opacity: .8; }
  .field-hint { margin: 7px 0 0; color: var(--text-muted); font-size: 10px; line-height: 1.6; }
  .field-hint a { color: var(--accent-text); text-decoration: none; }
  .field-hint a:hover { text-decoration: underline; }

  .path-control { display: flex; gap: 9px; }
  .path-control input { min-width: 0; flex: 1; }
  .secondary-button {
    flex-shrink: 0;
    padding: 0 13px;
    border: 1px solid var(--border);
    border-radius: 9px;
    background: var(--hover-bg);
    color: var(--text);
    font-size: 10px;
    font-weight: 750;
    cursor: pointer;
  }
  .secondary-button:hover { border-color: var(--accent); color: var(--accent-text); }
  .detected-path { display: flex; flex-wrap: wrap; align-items: center; gap: 7px; margin: 9px 0 0; color: var(--text-muted); font-size: 10px; }
  .detected-path span { width: 6px; height: 6px; border-radius: 50%; background: #22c55e; }
  .detected-path strong { color: var(--text); font-weight: 600; overflow-wrap: anywhere; }

  .current-value { padding: 6px 9px; border-radius: 7px; background: var(--accent-soft); color: var(--accent-text); font-size: 10px; font-weight: 750; }

  .theme-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 11px; }
  .theme-option {
    min-width: 0;
    padding: 7px;
    border: 1px solid var(--border);
    border-radius: 11px;
    background: transparent;
    text-align: left;
    cursor: pointer;
    transition: .18s ease;
  }
  .theme-option:hover { transform: translateY(-2px); border-color: var(--accent); background: var(--hover-bg); }
  .theme-option.selected { border-color: var(--accent); background: var(--accent-soft); box-shadow: 0 0 0 1px var(--accent); }
  .theme-preview { position: relative; display: flex; height: 86px; overflow: hidden; border: 1px solid #ffffff12; border-radius: 7px; background: var(--preview-bg); }
  .preview-sidebar { width: 24%; padding: 7px 5px; background: color-mix(in srgb, var(--preview-bg), black 10%); border-right: 1px solid #ffffff12; }
  .preview-logo { width: 60%; height: 6px; margin-bottom: 9px; border-radius: 2px; background: var(--preview-accent); }
  .preview-line { width: 80%; height: 4px; margin: 6px 0; border-radius: 2px; background: color-mix(in srgb, var(--preview-card), white 20%); }
  .preview-line.active { background: var(--preview-accent); }
  .preview-content { flex: 1; padding: 8px; }
  .preview-topbar { width: 40%; height: 5px; margin-bottom: 8px; border-radius: 2px; background: color-mix(in srgb, var(--preview-card), white 20%); }
  .preview-cards { display: flex; gap: 4px; }
  .preview-cards i { flex: 1; height: 27px; border-radius: 3px; border-bottom: 3px solid var(--preview-accent); background: var(--preview-card); }
  .preview-button { width: 28%; height: 6px; margin-top: 7px; border-radius: 2px; background: var(--preview-accent); }
  .preview-check { position: absolute; top: 5px; right: 5px; display: grid; width: 18px; height: 18px; place-items: center; border-radius: 50%; background: var(--preview-accent); color: white; font-size: 10px; font-weight: 900; }
  .theme-name, .theme-description { display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .theme-name { margin: 8px 2px 3px; font-size: 10px; font-weight: 800; }
  .theme-description { margin: 0 2px 3px; color: var(--text-muted); font-size: 9px; }

  .text-button { padding: 7px 10px; border: 1px solid var(--border); border-radius: 7px; background: var(--hover-bg); color: var(--text-secondary); font-size: 10px; font-weight: 750; cursor: pointer; }
  .text-button:hover { border-color: var(--accent); color: var(--accent-text); }

  .accent-current { display: flex; align-items: center; gap: 11px; padding: 13px; margin-bottom: 15px; border: 1px solid var(--border); border-radius: 10px; background: var(--input-bg); }
  .accent-current-dot { width: 32px; height: 32px; flex-shrink: 0; border-radius: 9px; box-shadow: 0 0 18px var(--accent-soft); }
  .accent-current > div:nth-child(2) { display: flex; flex: 1; flex-direction: column; gap: 4px; }
  .accent-current strong { font-size: 10px; }
  .accent-current small { color: var(--text-muted); font-family: monospace; font-size: 9px; }
  .accent-sample { display: flex; gap: 5px; }
  .accent-sample span { width: 18px; height: 18px; border-radius: 5px; background: var(--accent); }
  .accent-sample span:nth-child(2) { opacity: .55; }
  .accent-sample span:nth-child(3) { opacity: .25; }

  .color-grid { display: grid; grid-template-columns: repeat(12, minmax(0, 1fr)); gap: 8px; margin-bottom: 20px; }
  .color-swatch { display: grid; width: 100%; aspect-ratio: 1; place-items: center; border: 2px solid transparent; border-radius: 8px; background: var(--swatch); color: white; font-size: 12px; font-weight: 900; cursor: pointer; transition: transform .15s; }
  .color-swatch:hover { transform: scale(1.1); }
  .color-swatch.selected { border-color: var(--text); box-shadow: 0 0 0 2px var(--card-bg); }

  .custom-color-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding-top: 15px; border-top: 1px solid var(--border); }
  .custom-color-row > div:first-child { display: flex; flex-direction: column; gap: 4px; }
  .custom-color-row strong { font-size: 10px; }
  .custom-color-row small { color: var(--text-muted); font-size: 9px; }
  .custom-color-controls { display: flex; align-items: center; gap: 8px; }
  .color-picker { width: 38px; height: 34px; padding: 2px; border: 1px solid var(--border); border-radius: 7px; background: var(--input-bg); cursor: pointer; }
  .hex-input { width: 88px; padding: 8px !important; font-family: monospace; font-size: 10px !important; }

  .experimental-notice { display: flex; align-items: flex-start; gap: 11px; padding: 13px 15px; border: 1px solid rgba(234,179,8,.25); border-radius: 10px; background: rgba(234,179,8,.07); }
  .notice-icon { color: #eab308; font-size: 15px; }
  .experimental-notice p { margin: 0; color: var(--text-secondary); font-size: 10px; line-height: 1.6; }

  .toggle-setting { display: flex; align-items: flex-start; gap: 13px; }
  .toggle-icon { display: grid; width: 36px; height: 36px; flex-shrink: 0; place-items: center; border-radius: 10px; background: var(--accent-soft); color: var(--accent-text); font-size: 17px; }
  .toggle-copy { flex: 1; min-width: 0; }
  .toggle-copy p { max-width: 470px; }
  .toggle-detail { display: block; margin-top: 8px; color: var(--text-muted); font-size: 9px; line-height: 1.5; }
  .card-divider { height: 1px; margin: 20px 0; background: var(--border); }

  .switch { position: relative; display: inline-flex; width: 42px; height: 24px; flex-shrink: 0; cursor: pointer; }
  .switch input { position: absolute; width: 1px; height: 1px; opacity: 0; }
  .switch-track { position: absolute; inset: 0; border: 1px solid var(--border); border-radius: 20px; background: var(--hover-bg); transition: .2s; }
  .switch-track::before { position: absolute; top: 3px; left: 3px; width: 16px; height: 16px; border-radius: 50%; background: var(--text-muted); content: ""; transition: .2s; }
  .switch input:checked + .switch-track { border-color: var(--accent); background: var(--accent); }
  .switch input:checked + .switch-track::before { transform: translateX(18px); background: white; }
  .switch input:focus-visible + .switch-track { outline: 3px solid var(--accent-soft); outline-offset: 3px; }

  .experimental-footnote { display: flex; align-items: flex-start; gap: 9px; padding: 0 3px; color: var(--text-muted); }
  .experimental-footnote span { color: var(--accent-text); }
  .experimental-footnote p { margin: 0; font-size: 10px; line-height: 1.6; }

  .about-hero { display: flex; align-items: center; gap: 14px; padding: 20px; border: 1px solid var(--border); border-radius: 14px; background: var(--card-bg); }
  .about-logo { display: grid; width: 49px; height: 49px; flex-shrink: 0; place-items: center; border-radius: 14px; background: var(--accent); color: white; font-size: 24px; font-weight: 900; box-shadow: 0 5px 22px var(--accent-soft); }
  .about-hero h3 { margin: 0; font-size: 17px; font-weight: 900; letter-spacing: 1px; }
  .about-hero h3 span { margin-left: 8px; color: var(--text-muted); font-size: 8px; letter-spacing: 1.2px; }
  .about-hero p { margin: 5px 0 0; color: var(--text-secondary); font-size: 10px; }
  .about-version { margin-left: auto; padding: 6px 9px; border: 1px solid var(--border); border-radius: 7px; color: var(--text-secondary); font-family: monospace; font-size: 10px; }

  .about-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 12px 0; border-bottom: 1px solid var(--border); }
  .about-row:first-child { padding-top: 0; }
  .about-row:last-child { padding-bottom: 0; border-bottom: 0; }
  .about-row span { color: var(--text-secondary); font-size: 10px; }
  .about-row strong { font-size: 10px; font-weight: 750; text-align: right; }

  .privacy-card { display: flex; align-items: flex-start; gap: 12px; padding: 15px; border: 1px solid var(--border); border-radius: 11px; background: var(--hover-bg); }
  .privacy-card > span { font-size: 18px; }
  .privacy-card strong { font-size: 11px; }
  .privacy-card p { margin: 6px 0 0; color: var(--text-secondary); font-size: 10px; line-height: 1.7; }
  code { padding: 2px 5px; border-radius: 4px; background: var(--input-bg); color: var(--accent-text); font-size: 9px; overflow-wrap: anywhere; }

  .loading-panel { display: flex; min-height: 300px; flex-direction: column; align-items: center; justify-content: center; gap: 13px; border: 1px solid var(--border); border-radius: 14px; background: var(--card-bg); }
  .loading-panel p { margin: 0; color: var(--text-secondary); font-size: 11px; }
  .loader, .button-spinner { width: 16px; height: 16px; border: 2px solid var(--border); border-top-color: var(--accent); border-radius: 50%; animation: spin .7s linear infinite; }
  .error-message { display: flex; align-items: center; gap: 8px; padding: 11px 13px; margin-top: 13px; border: 1px solid rgba(239,68,68,.25); border-radius: 9px; background: rgba(239,68,68,.07); color: #ef7777; font-size: 10px; }
  .error-message span { display: grid; width: 17px; height: 17px; place-items: center; border-radius: 50%; background: rgba(239,68,68,.15); font-weight: 900; }

  .settings-footer { display: flex; align-items: center; justify-content: space-between; gap: 15px; padding-top: 20px; }
  .footer-status { display: flex; align-items: center; gap: 9px; color: var(--text-secondary); font-size: 10px; }
  .status-dot { width: 6px; height: 6px; }
  .save-button { display: flex; min-width: 155px; align-items: center; justify-content: center; gap: 9px; padding: 12px 18px; border: 0; border-radius: 9px; background: var(--accent); color: white; font-size: 11px; font-weight: 800; cursor: pointer; transition: .2s; }
  .save-button:hover:not(:disabled) { transform: translateY(-1px); background: var(--accent-hover); box-shadow: 0 6px 18px var(--accent-soft); }
  .save-button:disabled { opacity: .55; cursor: not-allowed; }
  .button-spinner { width: 12px; height: 12px; border-color: #ffffff55; border-top-color: white; }

  @keyframes spin { to { transform: rotate(360deg); } }

  @media (max-width: 850px) {
    .settings-layout { grid-template-columns: 190px minmax(0, 1fr); gap: 13px; }
    .currency-grid { grid-template-columns: repeat(3, minmax(0, 1fr)); }
    .theme-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    .color-grid { grid-template-columns: repeat(6, minmax(0, 1fr)); }
  }

  @media (max-width: 620px) {
    .settings-layout { grid-template-columns: 1fr; }
    .settings-sidebar { position: static; display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 5px; padding: 9px; }
    .sidebar-label, .sidebar-footer { display: none; }
    .nav-item { margin: 0; padding: 9px 7px; }
    .nav-copy small { display: none; }
    .nav-icon { width: 29px; height: 29px; }
    .section-heading h2 { font-size: 20px; }
  }

  @media (max-width: 460px) {
    .page-header h1 { font-size: 29px; }
    .header-icon { width: 44px; height: 44px; }
    .two-columns { grid-template-columns: 1fr; }
    .currency-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    .theme-grid { gap: 8px; }
    .theme-preview { height: 75px; }
    .setting-card { padding: 15px; }
    .toggle-setting { gap: 9px; }
    .toggle-icon { width: 31px; height: 31px; }
    .path-control { flex-direction: column; }
    .secondary-button { min-height: 36px; }
    .settings-footer { align-items: stretch; flex-direction: column; }
    .save-button { width: 100%; }
    .about-hero { padding: 15px; }
  }

  @media (prefers-reduced-motion: reduce) {
      *, *::before, *::after { animation-duration: .01ms !important; transition-duration: .01ms !important; }
    }
    .about-brand {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
  }

  .about-creator {
    margin-top: 7px;
    color: var(--accent-text);
    font-size: 9px;
    font-weight: 750;
    letter-spacing: 1.1px;
    text-transform: uppercase;
    opacity: .85;
  }

  .update-card {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .update-card .setting-card-heading {
    margin-bottom: 0;
  }

  .update-version-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 12px;
    padding: 13px;
    border: 1px solid var(--border);
    border-radius: 10px;
    background: var(--input-bg);
  }

  .update-version-row > div:first-child {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .update-label {
    color: var(--text-muted);
    font-size: 9px;
  }

  .update-version-row strong {
    font-family: monospace;
    font-size: 13px;
  }

  .update-current,
  .update-available {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 9px;
    font-weight: 750;
  }

  .update-current {
    color: #22c55e;
  }

  .update-available {
    color: var(--accent-text);
  }

  .update-available span {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 9px var(--accent);
  }

  .update-release {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0 3px;
  }

  .update-release span {
    color: var(--text-secondary);
    font-size: 10px;
  }

  .update-release strong {
    color: var(--accent-text);
    font-family: monospace;
    font-size: 12px;
  }

  .update-progress {
    display: flex;
    flex-direction: column;
    gap: 9px;
  }

  .update-progress-info {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    color: var(--text-secondary);
    font-size: 10px;
  }

  .update-progress-info strong {
    color: var(--accent-text);
  }

  .update-progress-track {
    height: 6px;
    overflow: hidden;
    border-radius: 10px;
    background: var(--hover-bg);
  }

  .update-progress-fill {
    height: 100%;
    border-radius: inherit;
    background: var(--accent);
    box-shadow: 0 0 12px var(--accent-soft);
    transition: width .2s ease;
  }

  .update-progress small {
    color: var(--text-muted);
    font-size: 9px;
    text-align: right;
  }

  .update-success {
    margin: 0;
    color: #22c55e;
    font-size: 10px;
  }

  .update-error {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 11px 13px;
    border: 1px solid rgba(239,68,68,.25);
    border-radius: 9px;
    background: rgba(239,68,68,.07);
  }

  .update-error strong {
    color: #ef7777;
    font-size: 10px;
  }

  .update-error small {
    overflow-wrap: anywhere;
    color: var(--text-secondary);
    font-size: 9px;
  }

  .update-actions {
    display: flex;
    justify-content: flex-end;
  }

  .update-check-button,
  .update-install-button {
    display: flex;
    min-height: 36px;
    align-items: center;
    justify-content: center;
    gap: 9px;
    padding: 0 14px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--hover-bg);
    color: var(--text);
    font-size: 10px;
    font-weight: 750;
    cursor: pointer;
    transition: .18s ease;
  }

  .update-check-button:hover:not(:disabled) {
    border-color: var(--accent);
    color: var(--accent-text);
  }

  .update-install-button {
    border-color: var(--accent);
    background: var(--accent);
    color: white;
  }

  .update-install-button:hover {
    background: var(--accent-hover);
    transform: translateY(-1px);
  }

  .update-check-button:disabled {
    opacity: .55;
    cursor: not-allowed;
  }

  @media (max-width: 460px) {
    .update-actions {
      justify-content: stretch;
    }

    .update-check-button,
    .update-install-button {
      width: 100%;
    }
  }
</style>
