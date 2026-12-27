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
    { id: "dark", name: "Dark", description: "Classic Playle", colors: ["#0f0f13", "#18181f", "#7c6cff"] },
    { id: "light", name: "Light", description: "Clean and bright", colors: ["#f5f5f8", "#ffffff", "#6b5cff"] },
    { id: "system", name: "System", description: "Follow Windows", colors: ["#30303a", "#eeeeee", "#7c6cff"] },
    { id: "midnight", name: "Midnight", description: "Deep purple", colors: ["#080811", "#131326", "#8b5cf6"] },
    { id: "oled", name: "OLED Black", description: "Pure black", colors: ["#000000", "#080808", "#3b82f6"] },
    { id: "dracula", name: "Dracula", description: "Purple and pink", colors: ["#282a36", "#343746", "#bd93f9"] },
    { id: "nord", name: "Nord", description: "Cool arctic blue", colors: ["#2e3440", "#3b4252", "#88c0d0"] },
    { id: "tokyo-night", name: "Tokyo Night", description: "Neon city", colors: ["#1a1b26", "#24283b", "#7aa2f7"] },
    { id: "catppuccin", name: "Catppuccin", description: "Soft pastel mocha", colors: ["#1e1e2e", "#313244", "#cba6f7"] },
    { id: "forest", name: "Forest", description: "Natural green", colors: ["#101914", "#19251d", "#4ade80"] },
    { id: "crimson", name: "Crimson", description: "Blood red", colors: ["#140c0e", "#251418", "#ef4444"] },
    { id: "sunset", name: "Sunset", description: "Warm orange", colors: ["#1b1118", "#2d1b29", "#fb923c"] }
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
    steam_install_path: null
  });

  let saving = $state(false);
  let saved = $state(false);
  let detected = $state<string | null>(null);
  let loading = $state(true);

  let theme = $state<Theme>("dark");
  let accentColor = $state("#7c6cff");
  let openSections = $state<string[]>([]);

  function toggleSection(section: string) {
    openSections = openSections.includes(section)
      ? openSections.filter((item) => item !== section)
      : [...openSections, section];
  }

  function isOpen(section: string) {
    return openSections.includes(section);
  }

  onMount(async () => {
    const savedTheme = localStorage.getItem("playle-theme") as Theme | null;

    theme = themes.some((item) => item.id === savedTheme) && savedTheme
      ? savedTheme
      : "dark";

    const savedAccent = localStorage.getItem("playle-accent");

    accentColor =
      savedAccent ??
      themes.find((item) => item.id === theme)?.colors[2] ??
      "#7c6cff";

    applyTheme();

    if (savedAccent) {
      applyAccent();
    } else {
      clearAccentOverride();
    }

    try {
      config = await getConfig();
      detected = await detectSteam();
    } catch (error) {
      console.error("Failed to load settings:", error);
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

  function changeAccent(value: string) {
    accentColor = value;
    applyAccent();
  }

  function changeTheme(value: Theme) {
    theme = value;
    applyTheme();

    const savedAccent = localStorage.getItem("playle-accent");

    if (!savedAccent) {
      accentColor =
        themes.find((item) => item.id === theme)?.colors[2] ?? "#7c6cff";

      clearAccentOverride();
    }
  }

  function resetAccent() {
    accentColor =
      themes.find((item) => item.id === theme)?.colors[2] ?? "#7c6cff";

    clearAccentOverride();
  }

  async function save() {
    saving = true;
    saved = false;

    try {
      await saveConfig(config);
      setConfigState(config);
      saved = true;
      setTimeout(() => (saved = false), 2000);
    } catch (error) {
      console.error("Failed to save settings:", error);
    } finally {
      saving = false;
    }
  }

  function useDetected() {
    if (detected) {
      config.steam_install_path = detected;
    }
  }
</script>

<svelte:head>
  <title>{tr("settings.title")} | PLAYLE</title>
  <meta name="description" content={tr("settings.subtitle")} />
</svelte:head>

<div class="settings">
  <header class="page-header">
    <div>
      <div class="eyebrow">
        <span class="eyebrow-dot"></span>
        {tr("settings.personalization")}
      </div>
      <h1>{tr("settings.title")}<span>.</span></h1>
      <p class="subtitle">{tr("settings.subtitle")}</p>
    </div>
    <div class="header-mark">⚙</div>
  </header>

  <div class="settings-overview">
    <div class="overview-item">
      <span class="overview-icon">◈</span>
      <div>
        <span class="overview-label">{tr("settings.activeTheme")}</span>
        <strong>{themes.find((item) => item.id === theme)?.name}</strong>
      </div>
    </div>

    <div class="overview-divider"></div>

    <div class="overview-item">
      <span class="overview-icon accent-mark">●</span>
      <div>
        <span class="overview-label">{tr("settings.accentColor")}</span>
        <strong>{accentColor.toUpperCase()}</strong>
      </div>
    </div>

    <div class="overview-divider"></div>

    <div class="overview-item">
      <span class="overview-icon">🎮</span>
      <div>
        <span class="overview-label">{tr("settings.steam")}</span>
        <strong>
          {config.steam_id64
            ? tr("settings.configured")
            : tr("settings.notConfigured")}
        </strong>
      </div>
    </div>
  </div>

  <div class="accordion">
    <!-- STEAM -->
    <section class="accordion-item" class:expanded={isOpen("steam")}>
      <button
        class="accordion-trigger"
        onclick={() => toggleSection("steam")}
        aria-expanded={isOpen("steam")}
      >
        <div class="trigger-left">
          <div class="section-icon steam-icon">🎮</div>
          <div class="trigger-info">
            <h2>{tr("settings.steamConnection")}</h2>
            <p>{tr("settings.steamDescription")}</p>
          </div>
        </div>

        <div class="trigger-right">
          <span
            class="section-status"
            class:configured={!!config.steam_id64}
          >
            {config.steam_id64
              ? tr("settings.connected")
              : tr("settings.setup")}
          </span>
          <span class="chevron">⌄</span>
        </div>
      </button>

      {#if isOpen("steam")}
        <div class="accordion-content">
          <div class="content-inner">
            <div class="section-intro">
              <span class="content-eyebrow">{tr("settings.accountConfiguration")}</span>
              <p>{tr("settings.connectSteam")}</p>
            </div>

            {#if loading}
              <div class="loading-state">{tr("settings.loadingConfig")}</div>
            {:else}
              <div class="field">
                <label for="api-key">
                  {tr("settings.apiKey")}
                  <span class="optional-label">
                    ({$language === "en" ? "Optional" : "Необязательно"})
                  </span>
                </label>

                <input
                  id="api-key"
                  type="password"
                  placeholder={$language === "en"
                    ? "Leave empty to use PLAYLE API"
                    : "Оставьте пустым для использования PLAYLE API"}
                  bind:value={config.steam_api_key}
                />

                <span class="hint">
                  {$language === "en"
                    ? "PLAYLE provides a shared API key. You only need your own if you prefer to use it."
                    : "PLAYLE предоставляет общий API Key. Собственный ключ нужен только если вы хотите использовать его вместо общего."}
                  <a href="https://steamcommunity.com/dev/apikey" target="_blank" rel="noopener noreferrer">
                    Steam Developer Portal ↗
                  </a>
                </span>
              </div>

              <div class="field">
                <label for="steam-id">{tr("settings.steamId")}</label>
                <input
                  id="steam-id"
                  type="text"
                  placeholder="76561198XXXXXXXXX"
                  bind:value={config.steam_id64}
                />
                <span class="hint">
                  {tr("settings.findSteamId")}
                  <a href="https://steamid.io" target="_blank" rel="noopener noreferrer">
                    steamid.io ↗
                  </a>
                </span>
              </div>

              <div class="field">
                <label for="steam-path">{tr("settings.installPath")}</label>
                <div class="path-row">
                  <input
                    id="steam-path"
                    type="text"
                    placeholder={tr("settings.selectSteamFolder")}
                    bind:value={config.steam_install_path}
                  />
                  {#if detected}
                    <button class="secondary-btn" onclick={useDetected}>
                      {tr("settings.useDetected")}
                    </button>
                  {/if}
                </div>

                {#if detected}
                  <div class="detected-info">
                    <span class="detected-dot"></span>
                    {tr("settings.autoDetected")}
                    <strong>{detected}</strong>
                  </div>
                {:else}
                  <span class="hint">{tr("settings.notDetected")}</span>
                {/if}
              </div>
            {/if}
          </div>
        </div>
      {/if}
    </section>

  <!-- GENERAL -->
  <section class="accordion-item" class:expanded={isOpen("general")}>
    <button
      class="accordion-trigger"
      onclick={() => toggleSection("general")}
      aria-expanded={isOpen("general")}
    >
      <div class="trigger-left">
        <div class="section-icon language-icon">⚙</div>
        <div class="trigger-info">
          <h2>{$language === "en" ? "General" : "Общие"}</h2>
          <p>
            {$language === "en"
              ? "Language and regional preferences"
              : "Язык и региональные настройки"}
          </p>
        </div>
      </div>

      <div class="trigger-right">
        <span class="section-status">
          {$language === "en" ? "PREFERENCES" : "НАСТРОЙКИ"}
        </span>
        <span class="chevron">⌄</span>
      </div>
    </button>

    {#if isOpen("general")}
      <div class="accordion-content">
        <div class="content-inner">

          <!-- LANGUAGE -->
          <div class="subsection-heading">
            <div>
              <span class="content-eyebrow">
                {$language === "en" ? "LOCALIZATION" : "ЛОКАЛИЗАЦИЯ"}
              </span>
              <h3>
                {$language === "en" ? "Interface language" : "Язык интерфейса"}
              </h3>
              <p class="subsection-desc">
                {$language === "en"
                  ? "Choose the language used throughout PLAYLE."
                  : "Выберите язык интерфейса PLAYLE."}
              </p>
            </div>

            <span class="selection-label">
              {$language === "en" ? "English" : "Русский"}
            </span>
          </div>

          <div class="language-select-wrapper">
            <select
              class="language-select"
              value={$language}
              onchange={(event) =>
                changeLanguage(event.currentTarget.value as Language)}
              aria-label="Interface language"
            >
              <option value="en">🇬🇧 English</option>
              <option value="ru">🇷🇺 Русский</option>
            </select>
            <span class="language-select-arrow">⌄</span>
          </div>

          <div class="subsection-divider"></div>

          <!-- CURRENCY -->
          <div class="subsection-heading">
            <div>
              <span class="content-eyebrow">
                {$language === "en" ? "REGIONAL SETTINGS" : "РЕГИОНАЛЬНЫЕ НАСТРОЙКИ"}
              </span>
              <h3>
                {$language === "en" ? "Display currency" : "Валюта отображения"}
              </h3>
              <p class="subsection-desc">
                {$language === "en"
                  ? "Choose the currency used to display game prices."
                  : "Выберите валюту для отображения цен на игры."}
              </p>
            </div>

            <span class="selection-label">
              {$currency}
            </span>
          </div>

          <div class="language-select-wrapper">
            <select
              class="language-select"
              value={$currency}
              onchange={(event) =>
                changeCurrency(event.currentTarget.value as Currency)}
              aria-label="Display currency"
            >
              {#each currencies as item}
                <option value={item.id}>
                  {item.id} — {item.name} ({item.symbol})
                </option>
              {/each}
            </select>
            <span class="language-select-arrow">⌄</span>
          </div>

          <p class="hint" style="margin-top: 10px;">
            {$language === "en"
              ? "Currency changes are applied globally wherever supported."
              : "Выбранная валюта применяется глобально там, где поддерживается."}
          </p>

        </div>
      </div>
    {/if}
  </section>

    <!-- APPEARANCE -->
    <section class="accordion-item" class:expanded={isOpen("appearance")}>
      <button
        class="accordion-trigger"
        onclick={() => toggleSection("appearance")}
        aria-expanded={isOpen("appearance")}
      >
        <div class="trigger-left">
          <div class="section-icon appearance-icon">✦</div>
          <div class="trigger-info">
            <h2>{tr("settings.appearance")}</h2>
            <p>{tr("settings.appearanceDescription")}</p>
          </div>
        </div>

        <div class="trigger-right">
          <span class="section-status active-status">{tr("settings.customized")}</span>
          <span class="chevron">⌄</span>
        </div>
      </button>

      {#if isOpen("appearance")}
        <div class="accordion-content">
          <div class="content-inner">
            <div class="subsection-heading">
              <div>
                <span class="content-eyebrow">{tr("settings.interfaceTheme")}</span>
                <h3>{tr("settings.chooseAtmosphere")}</h3>
                <p class="subsection-desc">{tr("settings.themeDescription")}</p>
              </div>
              <span class="selection-label">{themes.find((item) => item.id === theme)?.name}</span>
            </div>

            <div class="theme-grid">
              {#each themes as item}
                <button
                  class="theme-option"
                  class:selected={theme === item.id}
                  onclick={() => changeTheme(item.id)}
                  aria-pressed={theme === item.id}
                >
                  <div
                    class="theme-preview"
                    style={`--preview-bg:${item.colors[0]};--preview-card:${item.colors[1]};--preview-accent:${item.colors[2]}`}
                  >
                    <div class="preview-sidebar">
                      <div class="preview-logo"></div>
                      <div class="preview-line active"></div>
                      <div class="preview-line"></div>
                      <div class="preview-line"></div>
                    </div>

                    <div class="preview-content">
                      <div class="preview-topbar"></div>
                      <div class="preview-cards">
                        <div class="preview-game"></div>
                        <div class="preview-game"></div>
                        <div class="preview-game"></div>
                      </div>
                      <div class="preview-button"></div>
                    </div>

                    {#if theme === item.id}
                      <div class="preview-check">✓</div>
                    {/if}
                  </div>

                  <div class="theme-info">
                    <span class="theme-name">{item.name}</span>
                    <span class="theme-description">{item.description}</span>
                  </div>
                </button>
              {/each}
            </div>

            <div class="subsection-divider"></div>

            <div class="subsection-heading">
              <div>
                <span class="content-eyebrow">{tr("settings.colorSystem")}</span>
                <h3>{tr("settings.primaryAccent")}</h3>
                <p class="subsection-desc">{tr("settings.accentDescription")}</p>
              </div>
              <button class="reset-btn" onclick={resetAccent}>↺ {tr("settings.reset")}</button>
            </div>

            <div class="accent-preview">
              <div class="accent-preview-left">
                <div class="accent-dot" style={`background:${accentColor}`}></div>
                <div>
                  <span class="accent-name">{tr("settings.currentAccent")}</span>
                  <span class="accent-hex">{accentColor.toUpperCase()}</span>
                </div>
              </div>

              <div class="accent-demo">
                <button class="demo-primary">{tr("settings.primary")}</button>
                <button class="demo-secondary">{tr("settings.secondary")}</button>
              </div>
            </div>

            <div class="color-grid">
              {#each accentPresets as color}
                <button
                  class="color-swatch"
                  class:selected={accentColor.toLowerCase() === color.toLowerCase()}
                  style={`--swatch:${color}`}
                  title={color}
                  aria-label={`Set primary color to ${color}`}
                  aria-pressed={accentColor.toLowerCase() === color.toLowerCase()}
                  onclick={() => changeAccent(color)}
                >
                  {#if accentColor.toLowerCase() === color.toLowerCase()}
                    <span>✓</span>
                  {/if}
                </button>
              {/each}
            </div>

            <div class="custom-color-row">
              <div>
                <label for="custom-color">{tr("settings.customColor")}</label>
                <span class="hint">{tr("settings.hexHint")}</span>
              </div>
              <div class="custom-color-controls">
                <input
                  id="custom-color"
                  class="color-picker"
                  type="color"
                  bind:value={accentColor}
                  oninput={applyAccent}
                />
                <input
                  class="hex-input"
                  type="text"
                  maxlength="7"
                  bind:value={accentColor}
                  onchange={() => {
                    if (/^#[0-9a-fA-F]{6}$/.test(accentColor)) {
                      applyAccent();
                    }
                  }}
                />
              </div>
            </div>
          </div>
        </div>
      {/if}
    </section>

    <!-- ABOUT -->
    <section class="accordion-item" class:expanded={isOpen("about")}>
      <button
        class="accordion-trigger"
        onclick={() => toggleSection("about")}
        aria-expanded={isOpen("about")}
      >
        <div class="trigger-left">
          <div class="section-icon about-icon">ⓘ</div>
          <div class="trigger-info">
            <h2>{tr("settings.about")}</h2>
            <p>{tr("settings.aboutDescription")}</p>
          </div>
        </div>

        <div class="trigger-right">
          <span class="section-status">{tr("settings.information")}</span>
          <span class="chevron">⌄</span>
        </div>
      </button>

      {#if isOpen("about")}
        <div class="accordion-content">
          <div class="content-inner">
            <div class="about-brand">
              <div class="about-logo">P</div>
              <div>
                <h3>PLAYLE</h3>
                <span>{tr("settings.tagline")}</span>
              </div>
            </div>

            <p class="about-description">
              {tr("settings.aboutText")}
            </p>

            <div class="about-details">
              <div>
                <span>{tr("settings.application")}</span>
                <strong>PLAYLE Desktop</strong>
              </div>
              <div>
                <span>{tr("settings.platform")}</span>
                <strong>Windows / Tauri</strong>
              </div>
              <div>
                <span>{tr("settings.dataStorage")}</span>
                <strong>{tr("settings.localConfig")}</strong>
              </div>
            </div>

            <div class="privacy-note">
              <span>🔒</span>
              <p>
                {tr("settings.privacy")}
                <code>%APPDATA%/playle/config.json</code>.
                {tr("settings.notSent")}
              </p>
            </div>
          </div>
        </div>
      {/if}
    </section>
  </div>

  <footer class="settings-footer">
    <div class="footer-note">
      <span class="footer-dot"></span>
      {tr("settings.instantChanges")}
    </div>

    <button class="save-btn" onclick={save} disabled={saving || loading}>
      {#if saving}
        <span class="button-spinner"></span>
        {tr("settings.saving")}
      {:else if saved}
        ✓ {tr("settings.saved")}
      {:else}
        {tr("settings.save")} <span>→</span>
      {/if}
    </button>
  </footer>
</div>

<style>
  .settings {
    width: 100%;
    max-width: 1000px;
    padding: 8px 0 42px;
    color: var(--text);
  }

  .page-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 28px;
  }

  .eyebrow,
  .content-eyebrow {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--accent-text);
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 1.8px;
  }

  .eyebrow { margin-bottom: 10px; }

  .eyebrow-dot,
  .footer-dot,
  .detected-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 12px var(--accent);
  }

  h1 {
    margin: 0;
    font-size: 36px;
    font-weight: 850;
    letter-spacing: -1.5px;
  }

  h1 span { color: var(--accent); }

  .subtitle {
    margin: 6px 0 0;
    color: var(--text-secondary);
    font-size: 14px;
  }

  .header-mark {
    width: 56px;
    height: 56px;
    display: grid;
    place-items: center;
    border-radius: 17px;
    border: 1px solid var(--border);
    background: var(--card-bg);
    color: var(--accent);
    font-size: 27px;
    box-shadow: 0 8px 30px rgba(0,0,0,.12);
  }

  .settings-overview {
    display: flex;
    align-items: center;
    gap: 24px;
    padding: 18px 22px;
    margin-bottom: 22px;
    border: 1px solid var(--border);
    border-radius: 15px;
    background: var(--card-bg);
  }

  .overview-item {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
  }

  .overview-icon {
    width: 36px;
    height: 36px;
    display: grid;
    place-items: center;
    flex-shrink: 0;
    border-radius: 10px;
    background: var(--hover-bg);
    color: var(--text-secondary);
    font-size: 17px;
  }

  .accent-mark { color: var(--accent); }

  .overview-label,
  .overview-item strong { display: block; }

  .overview-label {
    color: var(--text-secondary);
    font-size: 9px;
    font-weight: 800;
    letter-spacing: 1px;
    margin-bottom: 4px;
  }

  .overview-item strong {
    font-size: 12px;
    font-weight: 750;
  }

  .overview-divider {
    width: 1px;
    height: 30px;
    background: var(--border);
  }

  .accordion {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .accordion-item {
    overflow: hidden;
    border: 1px solid var(--border);
    border-radius: 16px;
    background: var(--card-bg);
    transition: border-color .2s, box-shadow .2s;
  }

  .accordion-item:hover {
    border-color: color-mix(in srgb, var(--accent) 35%, var(--border));
  }

  .accordion-item.expanded {
    border-color: color-mix(in srgb, var(--accent) 45%, var(--border));
    box-shadow: 0 8px 35px rgba(0,0,0,.08);
  }

  .accordion-trigger {
    display: flex;
    width: 100%;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 20px 22px;
    border: none;
    background: transparent;
    color: var(--text);
    text-align: left;
    cursor: pointer;
  }

  .trigger-left,
  .trigger-right {
    display: flex;
    align-items: center;
  }

  .trigger-left {
    gap: 15px;
    min-width: 0;
  }

  .trigger-right {
    gap: 16px;
    flex-shrink: 0;
  }

  .section-icon {
    width: 43px;
    height: 43px;
    display: grid;
    place-items: center;
    flex-shrink: 0;
    border-radius: 13px;
    font-size: 19px;
  }

  .steam-icon { background: rgba(59,130,246,.12); }

  .language-icon {
    background: var(--accent-soft);
    color: var(--accent-text);
  }

  .appearance-icon {
    background: var(--accent-soft);
    color: var(--accent-text);
  }

  .about-icon {
    background: rgba(20,184,166,.12);
    color: #14b8a6;
  }

  .trigger-info h2 {
    margin: 0 0 5px;
    font-size: 15px;
    font-weight: 750;
  }

  .trigger-info p {
    margin: 0;
    color: var(--text-secondary);
    font-size: 12px;
  }

  .section-status {
    padding: 6px 9px;
    border: 1px solid var(--border);
    border-radius: 6px;
    color: var(--text-secondary);
    font-size: 9px;
    font-weight: 800;
    letter-spacing: .8px;
  }

  .section-status.configured {
    border-color: rgba(34,197,94,.25);
    background: rgba(34,197,94,.09);
    color: #4ade80;
  }

  .active-status {
    border-color: var(--accent);
    background: var(--accent-soft);
    color: var(--accent-text);
  }

  .chevron {
    display: inline-block;
    color: var(--text-secondary);
    font-size: 23px;
    line-height: 1;
    transition: transform .25s ease, color .2s;
  }

  .expanded .chevron {
    color: var(--accent);
    transform: rotate(180deg);
  }

  .accordion-content {
    display: grid;
    grid-template-rows: 1fr;
    border-top: 1px solid var(--border);
    animation: reveal .25s ease;
  }

  .content-inner {
    min-height: 0;
    padding: 25px;
  }

  @keyframes reveal {
    from { opacity: 0; transform: translateY(-6px); }
    to { opacity: 1; transform: translateY(0); }
  }

  .section-intro { margin-bottom: 24px; }

  .section-intro p,
  .subsection-desc {
    margin: 7px 0 0;
    color: var(--text-secondary);
    font-size: 12px;
    line-height: 1.6;
  }

  .field { margin-bottom: 22px; }
  .field:last-child { margin-bottom: 0; }

  label {
    display: block;
    margin-bottom: 8px;
    color: var(--text);
    font-size: 12px;
    font-weight: 700;
  }

  input:not(.color-picker) {
    width: 100%;
    box-sizing: border-box;
    padding: 12px 14px;
    border: 1px solid var(--border);
    border-radius: 9px;
    outline: none;
    background: var(--input-bg);
    color: var(--text);
    font-size: 13px;
    transition: border-color .2s, box-shadow .2s;
  }

  input:focus {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }

  input::placeholder {
    color: var(--text-secondary);
    opacity: .65;
  }

  .hint {
    display: block;
    margin-top: 7px;
    color: var(--text-secondary);
    font-size: 11px;
    line-height: 1.5;
  }

  .hint a {
    color: var(--accent-text);
    text-decoration: none;
  }

  .hint a:hover { text-decoration: underline; }

  .path-row {
    display: flex;
    gap: 10px;
  }

  .path-row input { min-width: 0; }

  .secondary-btn,
  .reset-btn {
    flex-shrink: 0;
    padding: 0 15px;
    border: 1px solid var(--border);
    border-radius: 9px;
    background: var(--hover-bg);
    color: var(--text);
    font-size: 11px;
    font-weight: 700;
    cursor: pointer;
    transition: .2s;
  }

  .secondary-btn:hover,
  .reset-btn:hover {
    border-color: var(--accent);
    color: var(--accent-text);
  }

  .detected-info {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 7px;
    margin-top: 9px;
    color: var(--text-secondary);
    font-size: 11px;
  }

  .detected-dot {
    width: 6px;
    height: 6px;
    background: #22c55e;
    box-shadow: 0 0 9px #22c55e;
  }

  .detected-info strong {
    color: var(--text);
    font-weight: 600;
    overflow-wrap: anywhere;
  }

  .loading-state {
    padding: 25px;
    text-align: center;
    color: var(--text-secondary);
    font-size: 12px;
  }

  .subsection-heading {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    margin-bottom: 17px;
  }

  .subsection-heading h3 {
    margin: 8px 0 0;
    font-size: 15px;
    font-weight: 750;
  }

  .selection-label {
    padding: 7px 11px;
    border-radius: 7px;
    color: var(--accent-text);
    background: var(--accent-soft);
    font-size: 11px;
    font-weight: 750;
    white-space: nowrap;
  }

  .language-select-wrapper {
    position: relative;
    width: 100%;
  }

  .language-select {
    width: 100%;
    appearance: none;
    box-sizing: border-box;
    padding: 13px 42px 13px 15px;
    border: 1px solid var(--border);
    border-radius: 9px;
    outline: none;
    background: var(--input-bg);
    color: var(--text);
    font-size: 13px;
    font-weight: 650;
    cursor: pointer;
    transition: border-color .2s, box-shadow .2s;
  }

  .language-select:hover,
  .language-select:focus { border-color: var(--accent); }

  .language-select:focus {
    box-shadow: 0 0 0 3px var(--accent-soft);
  }

  .language-select option {
    background: var(--card-bg);
    color: var(--text);
  }

  .language-select-arrow {
    position: absolute;
    top: 50%;
    right: 15px;
    transform: translateY(-50%);
    color: var(--text-secondary);
    font-size: 17px;
    pointer-events: none;
  }

  .theme-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 13px;
  }

  .theme-option {
    min-width: 0;
    padding: 8px;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: transparent;
    text-align: left;
    cursor: pointer;
    transition: border-color .2s, background .2s, transform .2s;
  }

  .theme-option:hover {
    transform: translateY(-2px);
    border-color: var(--accent);
    background: var(--hover-bg);
  }

  .theme-option.selected {
    border-color: var(--accent);
    background: var(--accent-soft);
    box-shadow: 0 0 0 1px var(--accent);
  }

  .theme-preview {
    position: relative;
    display: flex;
    height: 105px;
    overflow: hidden;
    border: 1px solid rgba(255,255,255,.07);
    border-radius: 8px;
    background: var(--preview-bg);
  }

  .preview-sidebar {
    width: 24%;
    padding: 8px 5px;
    background: color-mix(in srgb, var(--preview-bg), black 10%);
    border-right: 1px solid color-mix(in srgb, var(--preview-card), white 5%);
  }

  .preview-logo {
    width: 55%;
    height: 8px;
    margin-bottom: 10px;
    border-radius: 3px;
    background: var(--preview-accent);
  }

  .preview-line {
    width: 80%;
    height: 4px;
    margin: 7px 0;
    border-radius: 2px;
    background: color-mix(in srgb, var(--preview-card), white 20%);
  }

  .preview-line.active {
    width: 95%;
    background: var(--preview-accent);
  }

  .preview-content { flex: 1; padding: 9px; }

  .preview-topbar {
    width: 40%;
    height: 6px;
    margin-bottom: 10px;
    border-radius: 3px;
    background: color-mix(in srgb, var(--preview-card), white 20%);
  }

  .preview-cards { display: flex; gap: 5px; }

  .preview-game {
    flex: 1;
    height: 34px;
    border-radius: 4px;
    border-bottom: 3px solid var(--preview-accent);
    background: var(--preview-card);
  }

  .preview-button {
    width: 28%;
    height: 7px;
    margin-top: 8px;
    border-radius: 3px;
    background: var(--preview-accent);
  }

  .preview-check {
    position: absolute;
    top: 6px;
    right: 6px;
    display: grid;
    width: 20px;
    height: 20px;
    place-items: center;
    border-radius: 50%;
    background: var(--preview-accent);
    color: white;
    font-size: 11px;
    font-weight: 800;
  }

  .theme-info {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 10px 3px 3px;
  }

  .theme-name {
    color: var(--text);
    font-size: 12px;
    font-weight: 750;
  }

  .theme-description {
    color: var(--text-secondary);
    font-size: 10px;
  }

  .subsection-divider {
    height: 1px;
    margin: 28px 0;
    background: var(--border);
  }

  .reset-btn { padding: 8px 12px; }

  .accent-preview {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    padding: 16px;
    margin-bottom: 18px;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: var(--input-bg);
  }

  .accent-preview-left {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .accent-dot {
    width: 36px;
    height: 36px;
    border-radius: 11px;
    box-shadow: 0 0 22px var(--accent-soft);
  }

  .accent-name,
  .accent-hex { display: block; }

  .accent-name {
    color: var(--text);
    font-size: 12px;
    font-weight: 750;
  }

  .accent-hex {
    margin-top: 3px;
    color: var(--text-secondary);
    font-family: monospace;
    font-size: 10px;
  }

  .accent-demo { display: flex; gap: 8px; }

  .demo-primary,
  .demo-secondary {
    padding: 9px 13px;
    border-radius: 8px;
    font-size: 11px;
    font-weight: 750;
    cursor: default;
  }

  .demo-primary {
    border: none;
    background: var(--accent);
    color: white;
  }

  .demo-secondary {
    border: 1px solid var(--accent);
    background: var(--accent-soft);
    color: var(--accent-text);
  }

  .color-grid {
    display: grid;
    grid-template-columns: repeat(12, minmax(0, 1fr));
    gap: 10px;
    margin-bottom: 22px;
  }

  .color-swatch {
    display: grid;
    width: 100%;
    aspect-ratio: 1;
    place-items: center;
    border: 2px solid transparent;
    border-radius: 9px;
    background: var(--swatch);
    color: white;
    font-size: 14px;
    font-weight: 800;
    cursor: pointer;
    transition: transform .15s, box-shadow .15s;
  }

  .color-swatch:hover { transform: scale(1.12); }

  .color-swatch.selected {
    border-color: var(--text);
    box-shadow: 0 0 0 2px var(--bg);
  }

  .custom-color-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
  }

  .custom-color-row label { margin: 0; }

  .custom-color-controls {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .color-picker {
    width: 42px;
    height: 38px;
    padding: 3px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--input-bg);
    cursor: pointer;
  }

  .hex-input {
    width: 100px !important;
    padding: 9px 10px !important;
    font-family: monospace;
    font-size: 12px !important;
  }

  .about-brand {
    display: flex;
    align-items: center;
    gap: 15px;
    margin-bottom: 20px;
  }

  .about-logo {
    display: grid;
    width: 52px;
    height: 52px;
    place-items: center;
    border-radius: 15px;
    background: var(--accent);
    color: white;
    font-size: 25px;
    font-weight: 900;
    box-shadow: 0 5px 25px var(--accent-soft);
  }

  .about-brand h3 {
    margin: 0 0 5px;
    font-size: 18px;
    font-weight: 850;
    letter-spacing: 1px;
  }

  .about-brand span {
    color: var(--text-secondary);
    font-size: 9px;
    font-weight: 750;
    letter-spacing: 1.2px;
  }

  .about-description {
    max-width: 650px;
    margin: 0 0 22px;
    color: var(--text-secondary);
    font-size: 12px;
    line-height: 1.8;
  }

  .about-details {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 10px;
  }

  .about-details > div {
    padding: 14px;
    border: 1px solid var(--border);
    border-radius: 10px;
    background: var(--input-bg);
  }

  .about-details span,
  .about-details strong { display: block; }

  .about-details span {
    margin-bottom: 7px;
    color: var(--text-secondary);
    font-size: 9px;
    font-weight: 800;
    letter-spacing: .8px;
  }

  .about-details strong {
    font-size: 11px;
    font-weight: 700;
  }

  .privacy-note {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    padding: 14px;
    margin-top: 15px;
    border: 1px solid var(--border);
    border-radius: 10px;
    background: var(--hover-bg);
  }

  .privacy-note > span { font-size: 17px; }

  .privacy-note p {
    margin: 0;
    color: var(--text-secondary);
    font-size: 11px;
    line-height: 1.7;
  }

  code {
    padding: 3px 6px;
    border-radius: 5px;
    background: var(--input-bg);
    color: var(--accent-text);
    font-size: 10px;
    overflow-wrap: anywhere;
  }

  .settings-footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 15px;
    padding-top: 20px;
  }

  .footer-note {
    display: flex;
    align-items: center;
    gap: 9px;
    color: var(--text-secondary);
    font-size: 11px;
  }

  .footer-dot {
    width: 6px;
    height: 6px;
  }

  .save-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 10px;
    min-width: 155px;
    padding: 12px 20px;
    border: none;
    border-radius: 10px;
    background: var(--accent);
    color: white;
    font-size: 12px;
    font-weight: 800;
    cursor: pointer;
    transition: .2s;
  }

  .save-btn:hover:not(:disabled) {
    transform: translateY(-2px);
    background: var(--accent-hover);
    box-shadow: 0 7px 22px var(--accent-soft);
  }

  .save-btn:disabled {
    opacity: .6;
    cursor: not-allowed;
  }

  .save-btn span:not(.button-spinner) { font-size: 16px; }

  .button-spinner {
    width: 12px;
    height: 12px;
    border: 2px solid rgba(255,255,255,.35);
    border-top-color: white;
    border-radius: 50%;
    animation: spin .7s linear infinite;
  }

  @keyframes spin {
    to { transform: rotate(360deg); }
  }

  @media (max-width: 750px) {
    .settings-overview {
      gap: 12px;
      padding: 15px;
    }

    .overview-icon {
      width: 30px;
      height: 30px;
    }

    .overview-label { font-size: 8px; }
    .overview-item strong { font-size: 10px; }

    .theme-grid {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }

    .color-grid {
      grid-template-columns: repeat(6, minmax(0, 1fr));
    }

    .about-details { grid-template-columns: 1fr; }
  }

  @media (max-width: 480px) {
    .settings { padding-top: 0; }
    h1 { font-size: 30px; }

    .header-mark {
      width: 45px;
      height: 45px;
    }

    .settings-overview { flex-wrap: wrap; }
    .overview-divider { display: none; }

    .overview-item { flex: 1 1 40%; }

    .accordion-trigger { padding: 16px; }
    .trigger-left { gap: 10px; }

    .section-icon {
      width: 37px;
      height: 37px;
    }

    .trigger-info h2 { font-size: 13px; }
    .trigger-info p { font-size: 10px; }
    .section-status { display: none; }
    .content-inner { padding: 17px; }
    .theme-grid { gap: 9px; }
    .theme-preview { height: 80px; }
    .theme-description { font-size: 9px; }

    .accent-preview {
      align-items: flex-start;
      flex-direction: column;
    }

    .custom-color-row { align-items: flex-start; }

    .settings-footer {
      align-items: stretch;
      flex-direction: column;
    }

    .save-btn { width: 100%; }
  }

  @media (prefers-reduced-motion: reduce) {
    .accordion-content,
    .button-spinner { animation: none; }

    * { transition-duration: .01ms !important; }
  }
</style>
