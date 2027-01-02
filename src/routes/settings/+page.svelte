<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import LiquidGlass from "$lib/uix/LiquidGlass.svelte";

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
    type Currency,
    setInteractiveBackground,
    material as materialStore
  } from "$lib/store";

  import { t } from "$lib/i18n";
  import { getVersion } from "@tauri-apps/api/app";
  import { check } from "@tauri-apps/plugin-updater";
  import { relaunch } from "@tauri-apps/plugin-process";

  import "$lib/styles/settings/layout.css";
  import "$lib/styles/settings/controls.css";
  import "$lib/styles/settings/appearance.css";
  import "$lib/styles/settings/about.css";
  import "$lib/styles/settings/responsive.css";

  let cachedAppVersion: string | null = null;
  let cachedDetectedSteam: string | null | undefined = undefined;
  let steamDetectPromise: Promise<string | null> | null = null;

  const tr = (key: Parameters<typeof t>[0]) => t(key, $language);

  type Theme =
    | "dark" | "light" | "system" | "midnight" | "oled" | "cherry"
    | "dracula" | "nord" | "tokyo-night" | "catppuccin" | "forest"
    | "crimson" | "sunset" | "cyberpunk" | "rose-pine" | "gruvbox"
    | "deep-ocean" | "ember" | "vaporwave" | "solarized-dark"
    | "material-dark" | "slate-aurora" | "velvet-plum" | "arctic-frost"
    | "copper-dusk" | "jade-noir" | "cobalt-sand";

  type Material = "liquid-glass" | "acrylic" | "solid" | "glow";

  type MaterialOption = {
    id: Material;
    nameKey: string;
    descriptionKey: string;
    blur: number;
    opacity: number;
  };

  const materials: MaterialOption[] = [
    {
      id: "liquid-glass",
      nameKey: "settings.materialLiquidGlass",
      descriptionKey: "settings.materialLiquidGlassDescription",
      blur: 18,
      opacity: 72
    },
    {
      id: "acrylic",
      nameKey: "settings.materialAcrylic",
      descriptionKey: "settings.materialAcrylicDescription",
      blur: 24,
      opacity: 82
    },
    {
      id: "solid",
      nameKey: "settings.materialSolid",
      descriptionKey: "settings.materialSolidDescription",
      blur: 0,
      opacity: 100
    },
    {
      id: "glow",
      nameKey: "settings.materialGlow",
      descriptionKey: "settings.materialGlowDescription",
      blur: 12,
      opacity: 68
    }
  ];

  const materialMap = new Map<Material, MaterialOption>(
    materials.map((item) => [item.id, item])
  );

  type ThemeOption = {
    id: Theme;
    name: string;
    description: string;
    colors: [string, string, string];
  };

  const themes: ThemeOption[] = [
    { id: "dark", name: "Dark", description: "theme.dark", colors: ["#0f0f13", "#18181f", "#7c6cff"] },
    { id: "light", name: "Light", description: "theme.light", colors: ["#f5f5f8", "#ffffff", "#6b5cff"] },
    { id: "cherry", name: "Cherry Blossom", description: "theme.cherry", colors: ["#fff1f5", "#ffffff", "#e11d48"] },
    { id: "system", name: "System", description: "theme.system", colors: ["#30303a", "#eeeeee", "#7c6cff"] },
    { id: "midnight", name: "Midnight", description: "theme.midnight", colors: ["#080811", "#131326", "#c7d2fe"] },
    { id: "oled", name: "OLED Black", description: "theme.oled", colors: ["#000000", "#080808", "#f5f5f5"] },
    { id: "dracula", name: "Dracula", description: "theme.dracula", colors: ["#282a36", "#343746", "#bd93f9"] },
    { id: "nord", name: "Nord", description: "theme.nord", colors: ["#2e3440", "#3b4252", "#88c0d0"] },
    { id: "tokyo-night", name: "Tokyo Night", description: "theme.tokyoNight", colors: ["#1a1b26", "#24283b", "#7aa2f7"] },
    { id: "catppuccin", name: "Catppuccin", description: "theme.catppuccin", colors: ["#1e1e2e", "#313244", "#cba6f7"] },
    { id: "forest", name: "Forest", description: "theme.forest", colors: ["#101914", "#19251d", "#4ade80"] },
    { id: "crimson", name: "Crimson", description: "theme.crimson", colors: ["#140c0e", "#251418", "#ef4444"] },
    { id: "sunset", name: "Sunset", description: "theme.sunset", colors: ["#1b1118", "#2d1b29", "#fb923c"] },
    { id: "cyberpunk", name: "Cyberpunk", description: "theme.cyberpunk", colors: ["#101827", "#182338", "#00e5ff"] },
    { id: "rose-pine", name: "Rose Pine", description: "theme.rosePine", colors: ["#191724", "#26233a", "#ebbcba"] },
    { id: "gruvbox", name: "Gruvbox", description: "theme.gruvbox", colors: ["#282828", "#3c3836", "#fe8019"] },
    { id: "deep-ocean", name: "Deep Ocean", description: "theme.deepOcean", colors: ["#0b1926", "#13283a", "#0ea5e9"] },
    { id: "ember", name: "Ember", description: "theme.ember", colors: ["#1a1010", "#2b1717", "#ff4d4d"] },
    { id: "vaporwave", name: "Vaporwave", description: "theme.vaporwave", colors: ["#201329", "#2e1b3d", "#f472b6"] },
    { id: "solarized-dark", name: "Solarized Dark", description: "theme.solarizedDark", colors: ["#002b36", "#073642", "#b58900"] },
    { id: "material-dark", name: "Material Dark", description: "theme.materialDark", colors: ["#121212", "#1e1e1e", "#facc15"] },
    { id: "slate-aurora", name: "Slate Aurora", description: "theme.slateAurora", colors: ["#0c1218", "#131c26", "#10b981"] },
    { id: "velvet-plum", name: "Velvet Plum", description: "theme.velvetPlum", colors: ["#140f1d", "#1f172d", "#e879f9"] },
    { id: "arctic-frost", name: "Arctic Frost", description: "theme.arcticFrost", colors: ["#eef4f8", "#ffffff", "#0369a1"] },
    { id: "copper-dusk", name: "Copper Dusk", description: "theme.copperDusk", colors: ["#181210", "#251c19", "#e07a5f"] },
    { id: "jade-noir", name: "Jade Noir", description: "theme.jadeNoir", colors: ["#0b1412", "#12201d", "#2dd4bf"] },
    { id: "cobalt-sand", name: "Cobalt Sand", description: "theme.cobaltSand", colors: ["#14161f", "#1e212e", "#2563eb"] }
  ];

  const themeMap = new Map<Theme, ThemeOption>(
    themes.map((item) => [item.id, item])
  );

  const accentPresets = [
    "#7c6cff", "#3b82f6", "#06b6d4", "#14b8a6",
    "#22c55e", "#84cc16", "#eab308", "#f97316",
    "#ef4444", "#ec4899", "#d946ef", "#a855f7"
  ];

  const currencies: { id: Currency; nameKey: string; symbol: string }[] = [
    { id: "PLN", nameKey: "settings.currencyPLN", symbol: "zł" },
    { id: "EUR", nameKey: "settings.currencyEUR", symbol: "€" },
    { id: "USD", nameKey: "settings.currencyUSD", symbol: "$" },
    { id: "GBP", nameKey: "settings.currencyGBP", symbol: "£" },
    { id: "BYN", nameKey: "settings.currencyBYN", symbol: "Br" }
  ];

  const riotRegions = [
    { id: "eun1", name: "Europe Nordic & East (EUNE)" },
    { id: "euw1", name: "Europe West (EUW)" },
    { id: "na1", name: "North America (NA)" },
    { id: "kr", name: "Korea (KR)" },
    { id: "br1", name: "Brazil (BR)" },
    { id: "jp1", name: "Japan (JP)" },
    { id: "la1", name: "Latin America North (LAN)" },
    { id: "la2", name: "Latin America South (LAS)" },
    { id: "oc1", name: "Oceania (OCE)" },
    { id: "tr1", name: "Turkey (TR)" },
    { id: "ru", name: "Russia (RU)" }
  ];

  const sections = [
    { id: "general", icon: "⚙", title: "settings.navGeneral", description: "settings.navGeneralDescription" },
    { id: "steam", icon: "🎮", title: "settings.navSteam", description: "settings.navSteamDescription" },
    { id: "integrations", icon: "🔗", title: "settings.navIntegrations", description: "settings.navIntegrationsDescription" },
    { id: "appearance", icon: "✦", title: "settings.navAppearance", description: "settings.navAppearanceDescription" },
    { id: "experimental", icon: "⚗", title: "settings.navExperimental", description: "settings.navExperimentalDescription" },
    { id: "about", icon: "ⓘ", title: "settings.navAbout", description: "settings.navAboutDescription" }
  ] as const;

  let config = $state<PlayleConfig>({
    steam_api_key: null,
    steam_id64: null,
    steam_install_path: null,
    riot_user_name: null,
    riot_tag_line: null,
    riot_region: "eun1",
    fortnite_username: null,
    experimental_tray: true,
    experimental_session_tracking: true
  });

  let saving = $state(false);
  let saved = $state(false);
  let loading = $state(true);
  let configLoaded = $state(false);
  let saveTimeout: ReturnType<typeof setTimeout> | null = null;
  let detected = $state<string | null>(cachedDetectedSteam ?? null);
  let errorMessage = $state("");

  let theme = $state<Theme>("dark");
  let accentColor = $state("#7c6cff");
  let material = $state<Material>("liquid-glass");
  let materialIntensity = $state(72);

  let appliedTheme = $state<Theme>("dark");
  let appliedAccent = $state("#7c6cff");
  let appliedMaterial = $state<Material>("liquid-glass");
  let appliedMaterialIntensity = $state(72);

  let activeTab = $state<(typeof sections)[number]["id"]>("general");
  let interactiveBackgroundEnabled = $state(true);
  let appliedInteractiveBackground = $state(true);
  let isScrolling = $state(false);
  let scrollTimeout: ReturnType<typeof setTimeout> | null = null;

  let currentVersion = $state(cachedAppVersion ?? "0.4.5");

  let updateStatus = $state<
    "idle" | "checking" | "latest" | "available" |
    "downloading" | "installed" | "error"
  >("idle");

  let availableUpdate = $state<Awaited<ReturnType<typeof check>>>(null);
  let updateError = $state("");
  let downloadProgress = $state(0);
  let downloadedBytes = $state(0);
  let totalBytes = $state(0);

  const selectedThemeOption = $derived(themeMap.get(theme) ?? themes[0]);
  const selectedMaterialOption = $derived(materialMap.get(material) ?? materials[0]);

  const riotConfigured = $derived(
    Boolean(config.riot_user_name?.trim() && config.riot_tag_line?.trim())
  );
  const riotTagPreview = $derived(
    riotConfigured ? `${config.riot_user_name!.trim()}#${config.riot_tag_line!.trim()}` : ""
  );
  const fortniteConfigured = $derived(Boolean(config.fortnite_username?.trim()));

  const systemThemeQuery =
    typeof window !== "undefined"
      ? window.matchMedia("(prefers-color-scheme: light)")
      : null;

  const handleSystemThemeChange = () => {
    if (appliedTheme === "system") applyTheme(appliedTheme);
  };

  function handleScroll() {
    if (!isScrolling) isScrolling = true;
    if (scrollTimeout) clearTimeout(scrollTimeout);
    scrollTimeout = setTimeout(() => {
      isScrolling = false;
      scrollTimeout = null;
    }, 120);
  }

  async function resolveDetectedSteam(force = false) {
    if (!force && cachedDetectedSteam !== undefined) {
      detected = cachedDetectedSteam;
      return;
    }

    try {
      if (!steamDetectPromise || force) {
        steamDetectPromise = detectSteam().then((result) => {
          cachedDetectedSteam = result ?? null;
          return cachedDetectedSteam;
        });
      }
      detected = await steamDetectPromise;
    } catch (error) {
      steamDetectPromise = null;
      console.warn("Steam detection failed:", error);
    }
  }

  onMount(async () => {
    systemThemeQuery?.addEventListener("change", handleSystemThemeChange);

    const savedTheme = localStorage.getItem("playle-theme") as Theme | null;
    theme = savedTheme && themeMap.has(savedTheme) ? savedTheme : "dark";

    const themeDefaultAccent = (themeMap.get(theme) ?? themes[0]).colors[2];
    const savedAccent = localStorage.getItem("playle-accent");
    const hasCustomAccent = Boolean(savedAccent && /^#[0-9a-fA-F]{6}$/.test(savedAccent));
    accentColor = hasCustomAccent ? savedAccent! : themeDefaultAccent;

    const savedMaterial = localStorage.getItem("playle-material") as Material | null;
    material = savedMaterial && materialMap.has(savedMaterial) ? savedMaterial : "liquid-glass";

    const savedIntensityRaw = localStorage.getItem("playle-material-intensity");
    const savedIntensity = savedIntensityRaw === null ? NaN : Number(savedIntensityRaw);
    materialIntensity =
      Number.isFinite(savedIntensity) && savedIntensity >= 0 && savedIntensity <= 100
        ? savedIntensity
        : (materialMap.get(material) ?? materials[0]).opacity;

    const savedInteractiveBackground = localStorage.getItem("playle-interactive-background");
    interactiveBackgroundEnabled =
      savedInteractiveBackground === null ? true : savedInteractiveBackground === "true";

    appliedTheme = theme;
    appliedAccent = accentColor;
    appliedMaterial = material;
    appliedMaterialIntensity = materialIntensity;
    appliedInteractiveBackground = interactiveBackgroundEnabled;

    applyTheme(theme);
    if (hasCustomAccent) {
      applyAccent();
    } else {
      clearAccentOverride();
    }
    applyMaterial();
    setInteractiveBackground(interactiveBackgroundEnabled);

    const versionPromise = cachedAppVersion
      ? Promise.resolve(cachedAppVersion)
      : getVersion().then((v) => {
          cachedAppVersion = v;
          return v;
        });

    const [versionRes, configRes] = await Promise.allSettled([
      versionPromise,
      getConfig()
    ]);

    if (versionRes.status === "fulfilled") {
      currentVersion = versionRes.value;
    } else {
      console.error("Failed to get application version:", versionRes.reason);
    }

    if (configRes.status === "fulfilled") {
      const loaded = configRes.value;
      config = {
        ...loaded,
        experimental_tray: loaded.experimental_tray ?? true,
        experimental_session_tracking: loaded.experimental_session_tracking ?? true
      };
      configLoaded = true;
    } else {
      console.error("Failed to load settings:", configRes.reason);
      errorMessage = tr("settings.loadError");
    }

    loading = false;

    if (configLoaded && !config.steam_install_path) {
      void resolveDetectedSteam();
    }
  });

  onDestroy(() => {
    systemThemeQuery?.removeEventListener("change", handleSystemThemeChange);
    if (saveTimeout) clearTimeout(saveTimeout);
    if (scrollTimeout) clearTimeout(scrollTimeout);
    if (availableUpdate) {
      void availableUpdate.close();
      availableUpdate = null;
    }
  });

  function selectTab(id: (typeof sections)[number]["id"]) {
    activeTab = id;
    if (id === "steam" && configLoaded && !detected) {
      void resolveDetectedSteam();
    }
  }

  function changeLanguage(value: Language) {
    setLanguage(value);
  }

  function changeCurrency(value: Currency) {
    setCurrency(value);
  }

  function applyTheme(value: Theme) {
    const root = document.documentElement;
    const effectiveTheme =
      value === "system"
        ? systemThemeQuery?.matches
          ? "light"
          : "dark"
        : value;

    root.dataset.theme = effectiveTheme;
    root.dataset.themePreference = value;
    localStorage.setItem("playle-theme", value);
  }

  function applyMaterial() {
    const selected = materialMap.get(material) ?? materials[0];
    const root = document.documentElement;

    materialStore.set(material);
    root.dataset.material = material;

    root.style.setProperty(
      "--playle-material-blur",
      `${material === "solid" ? 0 : Math.round((selected.blur * materialIntensity) / 72)}px`
    );

    root.style.setProperty(
      "--playle-material-opacity",
      `${material === "solid" ? 100 : Math.max(35, materialIntensity)}%`
    );

    root.style.setProperty(
      "--playle-material-intensity",
      `${materialIntensity / 100}`
    );

    localStorage.setItem("playle-material", material);
    localStorage.setItem("playle-material-intensity", String(materialIntensity));
  }

  function changeMaterial(value: Material) {
    material = value;
    materialIntensity = (materialMap.get(value) ?? materials[0]).opacity;
  }

  function lighten(hex: string, amount: number): string {
    const clean = hex.replace("#", "");
    const r = parseInt(clean.substring(0, 2), 16);
    const g = parseInt(clean.substring(2, 4), 16);
    const b = parseInt(clean.substring(4, 6), 16);

    const adjust = (value: number) =>
      Math.min(255, Math.round(value + ((255 - value) * amount) / 100))
        .toString(16)
        .padStart(2, "0");

    return `#${adjust(r)}${adjust(g)}${adjust(b)}`;
  }

  function darken(hex: string, amount: number): string {
    const clean = hex.replace("#", "");
    const r = parseInt(clean.substring(0, 2), 16);
    const g = parseInt(clean.substring(2, 4), 16);
    const b = parseInt(clean.substring(4, 6), 16);

    const adjust = (value: number) =>
      Math.max(0, Math.round(value * (1 - amount / 100)))
        .toString(16)
        .padStart(2, "0");

    return `#${adjust(r)}${adjust(g)}${adjust(b)}`;
  }

  function accentContrast(hex: string): string {
    const clean = hex.replace("#", "");
    if (!/^[0-9a-fA-F]{6}$/.test(clean)) return "#ffffff";

    const [r, g, b] = [0, 2, 4].map((i) => {
      const v = parseInt(clean.slice(i, i + 2), 16) / 255;
      return v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4);
    });
    const luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;

    return luminance > 0.22 ? "#101014" : "#ffffff";
  }

  function isLightTheme(value: Theme): boolean {
    if (value === "light" || value === "cherry" || value === "arctic-frost") return true;
    if (value === "system") {
      return typeof window !== "undefined" && window.matchMedia("(prefers-color-scheme: light)").matches;
    }
    return false;
  }

  function applyAccent() {
    const root = document.documentElement;

    root.style.setProperty("--accent", accentColor);
    root.style.setProperty("--accent-hover", lighten(accentColor, 15));
    root.style.setProperty("--accent-soft", `${accentColor}26`);
    root.style.setProperty(
      "--accent-text",
      isLightTheme(theme) ? darken(accentColor, 15) : lighten(accentColor, 25)
    );
    root.style.setProperty("--accent-contrast", accentContrast(accentColor));

    localStorage.setItem("playle-accent", accentColor);
  }

  function clearAccentOverride() {
    const root = document.documentElement;

    root.style.removeProperty("--accent");
    root.style.removeProperty("--accent-hover");
    root.style.removeProperty("--accent-soft");
    root.style.removeProperty("--accent-text");
    root.style.removeProperty("--accent-contrast");

    localStorage.removeItem("playle-accent");
  }

  function changeAccent(value: string) {
    if (!/^#[0-9a-fA-F]{6}$/.test(value)) return;
    accentColor = value;
  }

  function changeTheme(value: Theme) {
    theme = value;
    if (!localStorage.getItem("playle-accent")) {
      accentColor = (themeMap.get(theme) ?? themes[0]).colors[2];
    }
  }

  function resetAccent() {
    accentColor = (themeMap.get(theme) ?? themes[0]).colors[2];
  }

  function appearanceDirty() {
    return (
      theme !== appliedTheme ||
      accentColor.toLowerCase() !== appliedAccent.toLowerCase() ||
      material !== appliedMaterial ||
      materialIntensity !== appliedMaterialIntensity ||
      interactiveBackgroundEnabled !== appliedInteractiveBackground
    );
  }

  function applyAppearance() {
    appliedTheme = theme;
    appliedAccent = accentColor;
    appliedMaterial = material;
    appliedMaterialIntensity = materialIntensity;
    appliedInteractiveBackground = interactiveBackgroundEnabled;

    setInteractiveBackground(interactiveBackgroundEnabled);
    applyTheme(theme);

    if (
      accentColor.toLowerCase() ===
      (themeMap.get(theme) ?? themes[0]).colors[2].toLowerCase()
    ) {
      clearAccentOverride();
    } else {
      applyAccent();
    }

    applyMaterial();
  }

  function resetAppearanceDraft() {
    theme = appliedTheme;
    accentColor = appliedAccent;
    material = appliedMaterial;
    materialIntensity = appliedMaterialIntensity;
    interactiveBackgroundEnabled = appliedInteractiveBackground;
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
    if (!configLoaded || loading || saving) return;

    saving = true;
    saved = false;
    errorMessage = "";

    try {
      await saveConfig(config);
      setConfigState(config);
      saved = true;

      if (saveTimeout) clearTimeout(saveTimeout);
      saveTimeout = setTimeout(() => {
        saved = false;
        saveTimeout = null;
      }, 2200);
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

{#snippet sidebarBody()}
  <div class="sidebar-label">{tr("settings.preferences")}</div>

  {#each sections as section (section.id)}
    <button
      type="button"
      class={{ "nav-item": true, active: activeTab === section.id }}
      onclick={() => selectTab(section.id)}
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
{/snippet}

<div class={{ "settings-page": true, "is-scrolling": isScrolling }}>
  <header class="page-header">
    <div>
      <div class="eyebrow">
        <span class="eyebrow-dot"></span>
        {tr("settings.personalization")}
      </div>
      <h1>{tr("settings.title")}<span>.</span></h1>
      <p>{tr("settings.subtitle")}</p>
    </div>
    <div class="header-icon">⚙</div>
  </header>

  <div class="settings-layout">
    {#if appliedMaterial === "liquid-glass"}
      <LiquidGlass
        border={0.025}
        radius={16}
        aberration={5}
        dim={0.07}
        frost={0.025}
        containerClass="settings-sidebar glass-settings-surface"
        class="settings-glass-content"
      >
        {@render sidebarBody()}
      </LiquidGlass>
    {:else}
      <aside class="settings-sidebar glass-settings-surface">
        {@render sidebarBody()}
      </aside>
    {/if}

    <main class="settings-content" onscroll={handleScroll}>
      {#if loading}
        <div class="loading-panel">
          <span class="loader"></span>
          <p>{tr("settings.loadingConfig")}</p>
        </div>
      {:else if activeTab === "general"}
        <section class="content-section">
          <div class="section-heading">
            <div>
              <span class="section-kicker">{tr("settings.categoryGeneral")}</span>
              <h2>{tr("settings.generalTitle")}</h2>
              <p>{tr("settings.generalDescription")}</p>
            </div>
            <span class="heading-icon">⚙</span>
          </div>

          <div class="setting-card glass-setting-surface">
            <div class="setting-card-heading">
              <div>
                <h3>{tr("settings.languageTitle")}</h3>
                <p>{tr("settings.languageDescription")}</p>
              </div>
              <span class="setting-symbol">文</span>
            </div>

            <div class="choice-grid three-columns">
              <button type="button" class={{ "choice-card": true, selected: $language === "en" }} onclick={() => changeLanguage("en")}>
                <span class="choice-flag">🇬🇧</span>
                <span><strong>English</strong><small>{tr("settings.englishDescription")}</small></span>
                {#if $language === "en"}<span class="choice-check">✓</span>{/if}
              </button>

              <button type="button" class={{ "choice-card": true, selected: $language === "ru" }} onclick={() => changeLanguage("ru")}>
                <span class="choice-flag">🇷🇺</span>
                <span><strong>Русский</strong><small>{tr("settings.russianDescription")}</small></span>
                {#if $language === "ru"}<span class="choice-check">✓</span>{/if}
              </button>

              <button type="button" class={{ "choice-card": true, selected: $language === "pl" }} onclick={() => changeLanguage("pl")}>
                <span class="choice-flag">🇵🇱</span>
                <span><strong>Polski</strong><small>{tr("settings.polishDescription")}</small></span>
                {#if $language === "pl"}<span class="choice-check">✓</span>{/if}
              </button>
            </div>
          </div>

          <div class="setting-card glass-setting-surface">
            <div class="setting-card-heading">
              <div>
                <h3>{tr("settings.currencyTitle")}</h3>
                <p>{tr("settings.currencyDescription")}</p>
              </div>
              <span class="setting-symbol">¤</span>
            </div>

            <div class="currency-grid">
              {#each currencies as item (item.id)}
                <button type="button" class={{ "currency-option": true, selected: $currency === item.id }} onclick={() => changeCurrency(item.id)}>
                  <strong>{item.id}</strong>
                  <span>{tr(item.nameKey as Parameters<typeof t>[0])}</span>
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

          <div class={{ "connection-status": true, connected: Boolean(config.steam_id64) }}>
            <span class="connection-indicator"></span>
            <div>
              <strong>{config.steam_id64 ? tr("settings.steamConnected") : tr("settings.steamNotConnected")}</strong>
              <p>{config.steam_id64 ? tr("settings.steamConnectedDescription") : tr("settings.steamNotConnectedDescription")}</p>
            </div>
            <span class="connection-tag">{config.steam_id64 ? tr("settings.connected") : tr("settings.setup")}</span>
          </div>

          <div class="setting-card glass-setting-surface">
            <div class="setting-card-heading">
              <div>
                <h3>{tr("settings.accountConfiguration")}</h3>
                <p>{tr("settings.connectSteam")}</p>
              </div>
              <span class="setting-symbol">◎</span>
            </div>

            <div class="field">
              <label for="api-key">{tr("settings.apiKey")}<span>{tr("settings.optional")}</span></label>
              <input id="api-key" type="password" placeholder={tr("settings.apiKeyPlaceholder")} bind:value={config.steam_api_key} />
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
                  <button type="button" class="secondary-button" onclick={useDetected}>{tr("settings.useDetected")}</button>
                {/if}
              </div>
              {#if detected}
                <p class="detected-path"><span></span>{tr("settings.autoDetected")}<strong>{detected}</strong></p>
              {:else}
                <p class="field-hint">{tr("settings.notDetected")}</p>
              {/if}
            </div>
          </div>
        </section>

      {:else if activeTab === "integrations"}
        <section class="content-section">
          <div class="section-heading">
            <div>
              <span class="section-kicker">{tr("settings.categoryIntegrations")}</span>
              <h2>{tr("settings.integrationsTitle")}</h2>
              <p>{tr("settings.integrationsDescription")}</p>
            </div>
            <span class="heading-icon">🔗</span>
          </div>

          <div class="setting-card glass-setting-surface">
            <div class="setting-card-heading">
              <div>
                <h3>{tr("settings.riotTitle")}</h3>
                <p>{tr("settings.riotDescription")}</p>
              </div>
              <span class="setting-symbol">⚔</span>
            </div>

            <div class={{ "connection-status": true, connected: riotConfigured }}>
              <span class="connection-indicator"></span>
              <div>
                <strong>{riotConfigured ? tr("settings.riotConnected") : tr("settings.riotNotConnected")}</strong>
                <p>{riotConfigured ? riotTagPreview : tr("settings.riotSetupHint")}</p>
              </div>
              <span class="connection-tag">{riotConfigured ? tr("settings.riotReady") : "SETUP"}</span>
            </div>

            <div class="field">
              <label for="riot-username">{tr("settings.riotId")}</label>
              <input id="riot-username" type="text" placeholder={tr("settings.riotUsernamePlaceholder")} bind:value={config.riot_user_name} maxlength="64" />
              <p class="field-hint">{tr("settings.riotUsernameHint")}</p>
            </div>

            <div class="field">
              <label for="riot-tagline">{tr("settings.riotTagline")}</label>
              <input id="riot-tagline" type="text" placeholder="EUW" bind:value={config.riot_tag_line} maxlength="16" />
              <p class="field-hint">{tr("settings.riotTaglineHint")}</p>
            </div>

            <div class="field last-field">
              <label for="riot-region">{tr("settings.riotRegion")}</label>
              <select id="riot-region" bind:value={config.riot_region}>
                {#each riotRegions as region (region.id)}
                  <option value={region.id}>{region.name}</option>
                {/each}
              </select>
              <p class="field-hint">{tr("settings.riotRegionHint")}</p>
            </div>
          </div>

          <div class="card-divider"></div>

          <div class="setting-card glass-setting-surface">
            <div class="setting-card-heading">
              <div>
                <h3>{tr("settings.fortniteTitle")}</h3>
                <p>{tr("settings.fortniteDescription")}</p>
              </div>
              <span class="setting-symbol">🎯</span>
            </div>

            <div class={{ "connection-status": true, connected: fortniteConfigured }}>
              <span class="connection-indicator"></span>
              <div>
                <strong>{fortniteConfigured ? tr("settings.fortniteConnected") : tr("settings.fortniteNotConnected")}</strong>
                <p>{fortniteConfigured ? tr("settings.fortniteConnectedHint") : tr("settings.fortniteSetupHint")}</p>
              </div>
              <span class="connection-tag">{fortniteConfigured ? tr("settings.riotReady") : "SETUP"}</span>
            </div>

            <div class="field last-field">
              <label for="fortnite-username">{tr("settings.fortniteUsername")}</label>
              <input id="fortnite-username" type="text" placeholder={tr("settings.fortniteUsernamePlaceholder")} bind:value={config.fortnite_username} maxlength="64" autocomplete="off" />
              <p class="field-hint">{tr("settings.fortniteUsernameHint")}</p>
            </div>
          </div>

          <div class="experimental-footnote">
            <span>ⓘ</span>
            <p>{tr("settings.integrationsFootnote")}</p>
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

          <div class="setting-card glass-setting-surface">
            <div class="setting-card-heading">
              <div>
                <h3>{tr("settings.interfaceTheme")}</h3>
                <p>{tr("settings.themeDescription")}</p>
              </div>
              <span class="current-value">{selectedThemeOption.name}</span>
            </div>

            <div class="theme-grid">
              {#each themes as item (item.id)}
                <button
                  type="button"
                  class={{ "theme-option": true, selected: theme === item.id }}
                  onclick={() => changeTheme(item.id)}
                  aria-pressed={theme === item.id}
                >
                  <div
                    class="theme-preview"
                    style={`--preview-bg:${item.colors[0]};--preview-card:${item.colors[1]};--preview-accent:${item.colors[2]}`}
                  >
                    <div class="preview-sidebar"><div class={{ "preview-line": true, active: theme === item.id }}></div></div>
                    <div class="preview-content">
                      <div class="preview-topbar"></div>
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

          <div class="setting-card material-card glass-setting-surface">
            <div class="setting-card-heading">
              <div>
                <h3>{tr("settings.surfaceMaterial")}</h3>
                <p>{tr("settings.surfaceMaterialDescription")}</p>
              </div>
              <span class="current-value">{tr(selectedMaterialOption.nameKey as Parameters<typeof t>[0])}</span>
            </div>

            <div class="material-grid">
              {#each materials as item (item.id)}
                <button
                  type="button"
                  class={{ "material-option": true, selected: material === item.id }}
                  aria-pressed={material === item.id}
                  onclick={() => changeMaterial(item.id)}
                >
                  <div
                    class={{
                      "material-preview": true,
                      "liquid-glass": item.id === "liquid-glass",
                      acrylic: item.id === "acrylic",
                      solid: item.id === "solid",
                      glow: item.id === "glow"
                    }}
                  >
                    <div class="material-preview-top"></div>
                    <span class="material-preview-pill"></span>
                  </div>
                  <strong>{tr(item.nameKey as Parameters<typeof t>[0])}</strong>
                  <small>{tr(item.descriptionKey as Parameters<typeof t>[0])}</small>
                  {#if material === item.id}<span class="material-selected">✓ {tr("settings.materialSelected")}</span>{/if}
                </button>
              {/each}
            </div>

            <div class="card-divider"></div>

            <div class="toggle-setting">
              <div class="toggle-icon">✦</div>
              <div class="toggle-copy">
                <h3>
                  {#if $language === "ru"}Интерактивный фон
                  {:else if $language === "pl"}Interaktywne tło
                  {:else}Interactive Background{/if}
                </h3>
                <p>
                  {#if $language === "ru"}Реакция PlasmaWave на движение курсора.
                  {:else if $language === "pl"}Reakcja PlasmaWave na ruch kursora.
                  {:else}Make PlasmaWave react to your cursor movement.{/if}
                </p>
                <span class="toggle-detail">
                  {#if $language === "ru"}Работает только с материалом Liquid Glass.
                  {:else if $language === "pl"}Działa tylko z materiałem Liquid Glass.
                  {:else}Only works with the Liquid Glass material.{/if}
                </span>
              </div>
              <label class="switch">
                <input type="checkbox" bind:checked={interactiveBackgroundEnabled} aria-label="Interactive Background" />
                <span class="switch-track"></span>
              </label>
            </div>

            <div class="range-setting">
              <div class="range-label">
                <strong>{tr("settings.materialIntensity")}</strong>
                <span>{materialIntensity}%</span>
              </div>
              <input
                type="range"
                min="0"
                max="100"
                step="1"
                bind:value={materialIntensity}
                disabled={material === "solid"}
                aria-label={tr("settings.materialIntensity")}
              />
              <div class="range-ends">
                <span>{tr("settings.materialSubtle")}</span>
                <span>{tr("settings.materialStrong")}</span>
              </div>
            </div>
          </div>

          <div class="setting-card glass-setting-surface">
            <div class="setting-card-heading">
              <div>
                <h3>{tr("settings.accentTitle")}</h3>
                <p>{tr("settings.accentDescription")}</p>
              </div>
              <button type="button" class="text-button" onclick={resetAccent}>↺ {tr("settings.reset")}</button>
            </div>

            <div class="accent-current">
              <span class="accent-current-dot" style={`background:${accentColor}`}></span>
              <div><strong>{tr("settings.currentAccent")}</strong><small>{accentColor.toUpperCase()}</small></div>
              <div class="accent-sample"><span></span><span></span><span></span></div>
            </div>

            <div class="color-grid">
              {#each accentPresets as color (color)}
                <button
                  type="button"
                  class={{ "color-swatch": true, selected: accentColor.toLowerCase() === color.toLowerCase() }}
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
                <input class="color-picker" type="color" bind:value={accentColor} oninput={() => changeAccent(accentColor)} aria-label={tr("settings.customColor")} />
                <input class="hex-input" type="text" maxlength="7" bind:value={accentColor} onchange={() => {
                  if (/^#[0-9a-fA-F]{6}$/.test(accentColor)) changeAccent(accentColor);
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

          <div class="setting-card glass-setting-surface">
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

          <div class="card-divider"></div>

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

          <div class="about-hero glass-setting-surface">
            <div class="about-logo">P</div>
            <div class="about-brand">
              <h3>PLAYLE<span>DESKTOP</span></h3>
              <p>{tr("settings.tagline")}</p>
              <span class="about-creator">by nonamehiq</span>
            </div>
            <div class="about-version">v{currentVersion}</div>
          </div>

          <div class="setting-card glass-setting-surface">
            <div class="update-card">
              <div class="setting-card-heading">
                <div>
                  <h3>{tr("settings.updatesTitle")}</h3>
                  <p>{tr("settings.updatesDescription")}</p>
                </div>
                <span class="setting-symbol">↻</span>
              </div>

              <div class="update-version-row">
                <div>
                  <span class="update-label">{tr("settings.installedVersion")}</span>
                  <strong>v{currentVersion}</strong>
                </div>
                {#if updateStatus === "available" && availableUpdate}
                  <div class="update-available"><span></span>{tr("settings.newVersionAvailable")}</div>
                {:else if updateStatus === "latest"}
                  <div class="update-current"><span>✓</span>{tr("settings.upToDate")}</div>
                {/if}
              </div>

              {#if updateStatus === "available" && availableUpdate}
                <div class="update-release">
                  <span>{tr("settings.newVersion")}</span>
                  <strong>v{availableUpdate.version}</strong>
                </div>
              {/if}

              {#if updateStatus === "downloading"}
                <div class="update-progress">
                  <div class="update-progress-info">
                    <span>{tr("settings.downloadingUpdate")}</span>
                    {#if totalBytes > 0}<strong>{downloadProgress}%</strong>{/if}
                  </div>
                  <div class="update-progress-track">
                    <div class="update-progress-fill" style={`width:${downloadProgress}%`}></div>
                  </div>
                  {#if totalBytes > 0}
                    <small>{(downloadedBytes / 1048576).toFixed(1)} MB / {(totalBytes / 1048576).toFixed(1)} MB</small>
                  {/if}
                </div>
              {/if}

              {#if updateStatus === "installed"}
                <p class="update-success">✓ {tr("settings.updateInstalledRestarting")}</p>
              {/if}

              {#if updateStatus === "error"}
                <div class="update-error">
                  <strong>{tr("settings.updateFailed")}</strong>
                  <small>{updateError}</small>
                </div>
              {/if}

              <div class="update-actions">
                {#if updateStatus === "available"}
                  <button type="button" class="update-install-button" onclick={installUpdate}>
                    {tr("settings.installUpdate")}<span>→</span>
                  </button>
                {:else}
                  <button
                    type="button"
                    class="update-check-button"
                    onclick={checkForUpdates}
                    disabled={updateStatus === "checking" || updateStatus === "downloading"}
                  >
                    {#if updateStatus === "checking"}
                      <span class="button-spinner"></span>{tr("settings.checkingUpdates")}
                    {:else if updateStatus === "downloading"}
                      <span class="button-spinner"></span>{tr("settings.downloading")}
                    {:else}
                      ↻ {tr("settings.checkUpdates")}
                    {/if}
                  </button>
                {/if}
              </div>
            </div>
          </div>

          <div class="setting-card glass-setting-surface">
            <div class="about-row"><span>{tr("settings.application")}</span><strong>PLAYLE Desktop</strong></div>
            <div class="about-row"><span>{tr("settings.platform")}</span><strong>Windows / Tauri 2</strong></div>
            <div class="about-row"><span>{tr("settings.dataStorage")}</span><strong>{tr("settings.localConfig")}</strong></div>
          </div>

          <div class="privacy-card">
            <span>🔒</span>
            <div>
              <strong>{tr("settings.privacyTitle")}</strong>
              <p>
                {tr("settings.privacyDescription")}
                <code>%APPDATA%/playle/config.json</code>.
                {tr("settings.privacyLocalOnly")}
              </p>
            </div>
          </div>
        </section>
      {/if}

      {#if errorMessage}
        <div class="error-message"><span>!</span>{errorMessage}</div>
      {/if}
    </main>
  </div>

  <footer class="settings-footer">
    <div class="footer-status">
      <span class="status-dot"></span>
      <span>{tr("settings.changesHint")}</span>
    </div>

    <div class="footer-actions">
      {#if activeTab === "appearance"}
        <button type="button" class="reset-button" onclick={resetAppearanceDraft} disabled={!appearanceDirty()}>
          {tr("settings.discard")}
        </button>
        <button type="button" class="apply-button" onclick={applyAppearance} disabled={!appearanceDirty()}>
          {tr("settings.applyChanges")}<span>✓</span>
        </button>
      {/if}

      <button type="button" class="save-button" onclick={save} disabled={saving || loading || !configLoaded}>
        {#if saving}
          <span class="button-spinner"></span>{tr("settings.saving")}
        {:else if saved}
          <span>✓</span>{tr("settings.saved")}
        {:else}
          {tr("settings.saveChanges")}<span>→</span>
        {/if}
      </button>
    </div>
  </footer>
</div>