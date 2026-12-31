<script lang="ts">
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import {
    getLibrary,
    getConfig,
    launchGame,
    formatPlaytime,
    getFavorites,
    addToFavorites,
    removeFromFavorites,
    type OwnedGame,
    detectRiotGames,
    type ExternalGame,
    launchRiotGame,
  } from "$lib/api";
  import LiquidGlass from "$lib/uix/LiquidGlass.svelte";
  import { language, material } from "$lib/store";
  import { t } from "$lib/i18n";
  import "$lib/styles/library.css";

  type FilterMode = "all" | "installed" | "favorites";
  type PlatformFilter = "all" | "steam" | "riot";

  const RIOT_FAVORITES_STORAGE_KEY = "playle-riot-favorites";
  const PLATFORM_FILTER_STORAGE_KEY = "playle-platform-filter";
  const FILTER_BY_STORAGE_KEY = "playle-filter-by";

  // Steam system components and compatibility tools
  const NON_GAME_APP_IDS = new Set([
    228980 // Steamworks Common Redistributables
  ]);

  const NON_GAME_NAME_PATTERNS = [
    /^proton(?:\s|$)/i,
    /^steam linux runtime/i,
    /^steamworks common redistributables/i,
    /^steam runtime/i,
    /^pressure-vessel/i,
    /^soldier runtime/i,
    /^sniper runtime/i,
    /^scout runtime/i
  ];

  function isActualGame(game: OwnedGame): boolean {
    if (NON_GAME_APP_IDS.has(game.app_id)) {
      return false;
    }

    const name = game.name.trim();

    return !NON_GAME_NAME_PATTERNS.some((pattern) =>
      pattern.test(name)
    );
  }

  function formatError(e: unknown, fallback: string): string {
    if (typeof e === "string") return e;
    if (e instanceof Error) return e.message;
    return fallback;
  }

  function loadRiotFavorites(): string[] {
    try {
      const raw = localStorage.getItem(RIOT_FAVORITES_STORAGE_KEY);
      if (!raw) return [];
      const parsed = JSON.parse(raw);
      return Array.isArray(parsed)
        ? parsed.filter((item): item is string => typeof item === "string")
        : [];
    } catch {
      return [];
    }
  }

  function saveRiotFavorites(ids: string[]): void {
    try {
      localStorage.setItem(RIOT_FAVORITES_STORAGE_KEY, JSON.stringify(ids));
    } catch {
      // Ignore storage quota / private mode errors
    }
  }

  function loadPlatformFilter(): PlatformFilter {
    try {
      const saved = localStorage.getItem(PLATFORM_FILTER_STORAGE_KEY);
      if (saved === "all" || saved === "steam" || saved === "riot") {
        return saved;
      }
    } catch {
      // Ignore storage errors
    }
    return "all";
  }

  function savePlatformFilter(value: PlatformFilter): void {
    try {
      localStorage.setItem(PLATFORM_FILTER_STORAGE_KEY, value);
    } catch {
      // Ignore storage errors
    }
  }

  function loadFilterBy(): FilterMode {
    try {
      const saved = localStorage.getItem(FILTER_BY_STORAGE_KEY);
      if (
        saved === "all" ||
        saved === "installed" ||
        saved === "favorites"
      ) {
        return saved;
      }
    } catch {
      // Ignore storage errors
    }
    return "all";
  }

  function saveFilterBy(value: FilterMode): void {
    try {
      localStorage.setItem(FILTER_BY_STORAGE_KEY, value);
    } catch {
      // Ignore storage errors
    }
  }

  let games = $state<OwnedGame[]>([]);
  let favorites = $state<number[]>([]);
  let riotFavorites = $state<string[]>([]);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let search = $state("");
  let sortBy = $state<"playtime" | "name" | "recent">("playtime");
  let filterBy = $state<FilterMode>("all");
  let platformFilter = $state<PlatformFilter>("all");
  let needsSteamId = $state(false);
  let favoriteLoading = $state<number[]>([]);
  let actionLoading = $state<number[]>([]);
  let riotActionLoading = $state<string[]>([]);
  let showDlc = $state(false);
  let riotGames = $state<ExternalGame[]>([]);
  let domMaterial = $state<string | undefined>(undefined);

  let libraryRequestId = 0;

  const isLiquidGlass = $derived(($material || domMaterial) === "liquid-glass");

  onMount(() => {
    let active = true;
    domMaterial = document.documentElement.dataset.material;
    riotFavorites = loadRiotFavorites();
    platformFilter = loadPlatformFilter();
    filterBy = loadFilterBy();

    const observer = new MutationObserver(() => {
      domMaterial = document.documentElement.dataset.material;
    });
    observer.observe(document.documentElement, {
      attributes: true,
      attributeFilter: ["data-material"],
    });

    async function loadLibrary() {
      const requestId = ++libraryRequestId;

      try {
        const config = await getConfig();
        if (!active || requestId !== libraryRequestId) return;

        needsSteamId = !config.steam_id64?.trim();
        showDlc = localStorage.getItem("playle-show-dlc") === "true";

        const [library, favoriteIds, detectedRiotGames] = await Promise.all([
          getLibrary(showDlc),
          getFavorites(),
          detectRiotGames()
        ]);

        if (!active || requestId !== libraryRequestId) return;

        games = library.filter(isActualGame);
        favorites = favoriteIds;
        riotGames = detectedRiotGames;
      } catch (e) {
        if (!active || requestId !== libraryRequestId) return;
        error = formatError(e, t("library.loadError", $language));
      } finally {
        if (active && requestId === libraryRequestId) {
          loading = false;
        }
      }
    }

    loadLibrary();

    return () => {
      active = false;
      observer.disconnect();
    };
  });

  $effect(() => {
    savePlatformFilter(platformFilter);
  });

  $effect(() => {
    saveFilterBy(filterBy);
  });

  let favoriteSet = $derived(new Set(favorites));
  let riotFavoriteSet = $derived(new Set(riotFavorites));

  let filtered = $derived.by(() => {
    if (platformFilter === "riot") return [];

    let list = [...games];

    if (filterBy === "installed") {
      list = list.filter((game) => game.installed);
    } else if (filterBy === "favorites") {
      list = list.filter((game) => favoriteSet.has(game.app_id));
    }

    if (search.trim()) {
      const q = search.toLowerCase().trim();
      list = list.filter((g) => g.name.toLowerCase().includes(q));
    }

    if (sortBy === "playtime") {
      list.sort((a, b) => b.playtime_minutes - a.playtime_minutes);
    } else if (sortBy === "name") {
      list.sort((a, b) => a.name.localeCompare(b.name));
    } else if (sortBy === "recent") {
      list.sort((a, b) => (b.last_played ?? 0) - (a.last_played ?? 0));
    }

    return list;
  });

  let filteredRiot = $derived.by(() => {
    if (platformFilter === "steam") return [];

    let list = [...riotGames];

    if (filterBy === "favorites") {
      list = list.filter((game) => riotFavoriteSet.has(game.id));
    }

    if (search.trim()) {
      const q = search.toLowerCase().trim();
      list = list.filter((game) => game.name.toLowerCase().includes(q));
    }

    if (sortBy === "name") {
      list.sort((a, b) => a.name.localeCompare(b.name));
    }

    return list;
  });

  let filteredCount = $derived(filtered.length + filteredRiot.length);

  let totalPlaytime = $derived(
    games.reduce((sum, game) => sum + game.playtime_minutes, 0)
  );

  let totalGamesCount = $derived(games.length + riotGames.length);

  let installedCount = $derived(
    games.filter((game) => game.installed).length + riotGames.length
  );

  let notInstalledCount = $derived(
    games.filter((game) => !game.installed).length
  );

  let favoriteCount = $derived(
    games.filter((game) => favoriteSet.has(game.app_id)).length +
    riotGames.filter((game) => riotFavoriteSet.has(game.id)).length
  );

  async function toggleFavorite(appId: number) {
    if (favoriteLoading.includes(appId)) return;

    favoriteLoading = [...favoriteLoading, appId];

    try {
      favorites = favoriteSet.has(appId)
        ? await removeFromFavorites(appId)
        : await addToFavorites(appId);
    } catch (e) {
      error = formatError(e, t("library.loadError", $language));
    } finally {
      favoriteLoading = favoriteLoading.filter((id) => id !== appId);
    }
  }

  function toggleRiotFavorite(id: string) {
    const next = riotFavoriteSet.has(id)
      ? riotFavorites.filter((item) => item !== id)
      : [...riotFavorites, id];

    riotFavorites = next;
    saveRiotFavorites(next);
  }

  async function toggleDlc() {
    const nextShowDlc = !showDlc;
    const requestId = ++libraryRequestId;

    showDlc = nextShowDlc;
    localStorage.setItem("playle-show-dlc", String(nextShowDlc));

    loading = true;
    error = null;

    try {
      const library = await getLibrary(nextShowDlc);
      if (requestId !== libraryRequestId) return;
      games = library.filter(isActualGame);
    } catch (e) {
      if (requestId !== libraryRequestId) return;
      error = formatError(e, t("library.loadError", $language));
    } finally {
      if (requestId === libraryRequestId) {
        loading = false;
      }
    }
  }

  async function play(appId: number) {
    if (actionLoading.includes(appId)) return;

    actionLoading = [...actionLoading, appId];
    error = null;

    try {
      await launchGame(appId);
    } catch (e) {
      error = formatError(e, t("library.launchError", $language));
    } finally {
      actionLoading = actionLoading.filter((id) => id !== appId);
    }
  }

  async function playRiot(game: ExternalGame) {
    if (isRiotActionBusy(game.id)) return;

    riotActionLoading = [...riotActionLoading, game.id];
    error = null;

    try {
      await launchRiotGame(game.id);
    } catch (e) {
      error = formatError(e, t("library.launchError", $language));
    } finally {
      riotActionLoading = riotActionLoading.filter((id) => id !== game.id);
    }
  }

  function handleGameAction(appId: number) {
    play(appId);
  }

  function openGame(appId: number) {
    goto(`/game/${appId}`);
  }

  function openRiotGame(appId: string) {
    goto(`/game/riot/${appId}`);
  }

  function handleCardKeydown(e: KeyboardEvent, appId: number) {
    if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      openGame(appId);
    }
  }

  function handleRiotCardKeydown(e: KeyboardEvent, game: ExternalGame) {
    if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      playRiot(game);
    }
  }

  function hideImage(e: Event) {
    if (e.currentTarget instanceof HTMLImageElement) {
      e.currentTarget.style.display = "none";
    }
  }

  function isFavoriteBusy(appId: number): boolean {
    return favoriteLoading.includes(appId);
  }

  function isActionBusy(appId: number): boolean {
    return actionLoading.includes(appId);
  }

  function isRiotActionBusy(id: string): boolean {
    return riotActionLoading.includes(id);
  }
</script>

{#snippet gameCard(game: OwnedGame, index: number)}
  <!-- svelte-ignore a11y_no_noninteractive_element_to_interactive_role -->
  <article
    class="game-card"
    onclick={() => openGame(game.app_id)}
    onkeydown={(e) => handleCardKeydown(e, game.app_id)}
    role="button"
    tabindex="0"
    aria-label={`${t("library.openGame", $language)} ${game.name}`}
  >
    <div class="image-wrap">
      {#if game.header_image}
        <img
          src={game.header_image}
          alt={game.name}
          loading="lazy"
          onerror={hideImage}
        />
      {:else}
        <div class="placeholder">
          <span>🎮</span>
        </div>
      {/if}

      <div class="image-gradient"></div>

      <button
        class={{
          "favorite-button": true,
          "is-favorite": favoriteSet.has(game.app_id)
        }}
        disabled={isFavoriteBusy(game.app_id)}
        aria-label={favoriteSet.has(game.app_id)
          ? t("library.unfavorite", $language)
          : t("library.favorite", $language)}
        title={favoriteSet.has(game.app_id)
          ? t("library.unfavorite", $language)
          : t("library.favorite", $language)}
        onclick={(e) => {
          e.stopPropagation();
          toggleFavorite(game.app_id);
        }}
        onkeydown={(e) => e.stopPropagation()}
      >
        {favoriteSet.has(game.app_id) ? "★" : "☆"}
      </button>

      {#if game.installed}
        <div class="installed-badge">
          <span class="installed-dot"></span>
          {t("library.installed", $language)}
        </div>
      {/if}

      {#if sortBy === "playtime" && index < 3 && game.playtime_minutes > 0}
        <div class="rank-badge">
          <span class="rank-number">#{index + 1}</span>
          {t("library.mostPlayedBadge", $language)}
        </div>
      {/if}

      <div class="image-play">
        <span>▶</span>
      </div>
    </div>

    <div class="info">
      <div class="game-heading">
        <h3 class="name">{game.name}</h3>
      </div>

      <div class="meta">
        <div class="playtime">
          <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <circle cx="12" cy="12" r="9"></circle>
            <path d="M12 7v5l3 2"></path>
          </svg>

          <span>{formatPlaytime(game.playtime_minutes)}</span>
        </div>

        {#if game.last_played}
          <span class="last">
            {t("library.lastPlayed", $language)}
            {new Date(game.last_played * 1000).toLocaleDateString(
              $language === "ru" ? "ru-RU" : "en-US"
            )}
          </span>
        {:else}
          <span class="last never-played">
            {t("library.neverPlayed", $language)}
          </span>
        {/if}
      </div>

      <button
        class={{
          "play-btn": true,
          installed: game.installed
        }}
        disabled={isActionBusy(game.app_id)}
        onclick={(e) => {
          e.stopPropagation();
          handleGameAction(game.app_id);
        }}
      >
        <span class="play-btn-icon">
          {isActionBusy(game.app_id) ? "…" : game.installed ? "▶" : "↓"}
        </span>

        {game.installed
          ? t("library.play", $language)
          : t("library.install", $language)}

        <svg
          class="play-arrow"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <path d="M5 12h14"></path>
          <path d="m12 5 7 7-7 7"></path>
        </svg>
      </button>
    </div>
  </article>
{/snippet}

{#snippet riotGameCard(game: ExternalGame)}
  <!-- svelte-ignore a11y_no_noninteractive_element_to_interactive_role -->
  <article
    class="game-card riot-game-card"
    onclick={() => openRiotGame(game.id)}
    onkeydown={(e) => handleRiotCardKeydown(e, game)}
    role="button"
    tabindex="0"
    aria-label={`${t("library.play", $language)} ${game.name}`}
  >
    <div class="image-wrap">
      {#if game.banner}
        <img src={game.banner} alt={game.name} class="riot-cover" />
      {:else}
        <div class="riot-placeholder">🎮</div>
      {/if}

      <div class="image-gradient"></div>

      <button
        class={{
          "favorite-button": true,
          "is-favorite": riotFavoriteSet.has(game.id)
        }}
        aria-label={riotFavoriteSet.has(game.id)
          ? t("library.unfavorite", $language)
          : t("library.favorite", $language)}
        title={riotFavoriteSet.has(game.id)
          ? t("library.unfavorite", $language)
          : t("library.favorite", $language)}
        onclick={(e) => {
          e.stopPropagation();
          toggleRiotFavorite(game.id);
        }}
        onkeydown={(e) => e.stopPropagation()}
      >
        {riotFavoriteSet.has(game.id) ? "★" : "☆"}
      </button>

      <div class="installed-badge">
        <span class="installed-dot"></span>
        {t("library.installed", $language)}
      </div>

      <div class="riot-platform-badge">
        {game.platform || "RIOT GAMES"}
      </div>

      <div class="image-play">
        <span>▶</span>
      </div>
    </div>

    <div class="info">
      <div class="game-heading">
        <h3 class="name">{game.name}</h3>
      </div>

      <div class="meta">
        <span class="last">
          Windows · Riot Client
        </span>
      </div>

      <button
        class={{
          "play-btn": true,
          installed: true
        }}
        disabled={isRiotActionBusy(game.id)}
        onclick={(e) => {
          e.stopPropagation();
          playRiot(game);
        }}
      >
        <span class="play-btn-icon">
          {isRiotActionBusy(game.id) ? "…" : "▶"}
        </span>

        {isRiotActionBusy(game.id)
          ? "LAUNCHING..."
          : t("library.play", $language)}

        <svg
          class="play-arrow"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <path d="M5 12h14"></path>
          <path d="m12 5 7 7-7 7"></path>
        </svg>
      </button>
    </div>
  </article>
{/snippet}

{#snippet headerContent()}
  <header class="header-inner">
    {#if !loading && needsSteamId}
      <div class="library-warning">
        <div class="warning-icon">ⓘ</div>
        <div class="warning-content">
          <strong>
            {t("library.fullLibraryUnavailable", $language)}
          </strong>
          <p>
            {t("library.localOnlyDescription", $language)}
          </p>
        </div>
        <button onclick={() => goto("/settings")}>
          {t("nav.settings", $language)}
        </button>
      </div>
    {/if}

    <div class="heading">
      <div class="eyebrow">
        <span class="eyebrow-dot"></span>
        {t("library.collection", $language)}
      </div>

      <h1>{t("library.title", $language)}</h1>
      <p class="subtitle">{t("library.subtitle", $language)}</p>
    </div>

    <div class="stats">
      <div class="stat">
        <span class="stat-value">{filteredCount}</span>
        <span class="stat-label">{t("library.games", $language)}</span>
      </div>

      <div class="stat-divider"></div>

      <div class="stat">
        <span class="stat-value">{installedCount}</span>
        <span class="stat-label">{t("library.installed", $language)}</span>
      </div>

      <div class="stat-divider"></div>

      <div class="stat">
        <span class="stat-value">{formatPlaytime(totalPlaytime)}</span>
        <span class="stat-label">{t("library.totalPlaytime", $language)}</span>
      </div>
    </div>
  </header>
{/snippet}

{#snippet toolbarContent()}
  <div class="toolbar-inner">
    <div class="filter-tabs">
      <div class="filter-tabs">
        <button
          type="button"
          class={{ active: filterBy === "all" }}
          onclick={() => (filterBy = "all")}
        >
          {t("library.filterAll", $language)}
          <span>{totalGamesCount}</span>
        </button>

        <button
          type="button"
          class={{ active: filterBy === "installed" }}
          onclick={() => (filterBy = "installed")}
        >
          {t("library.filterInstalled", $language)}
          <span>{installedCount}</span>
        </button>

        <button
          type="button"
          class={{ active: filterBy === "favorites" }}
          onclick={() => (filterBy = "favorites")}
        >
          <span class="filter-star">★</span>
          {t("library.filterFavorites", $language)}
          <span>{favoriteCount}</span>
        </button>
      </div>

      <div class="search-wrap">
        <svg
          class="search-icon"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <circle cx="11" cy="11" r="7"></circle>
          <path d="m20 20-4-4"></path>
        </svg>

        <input
          type="text"
          placeholder={t("library.search", $language)}
          bind:value={search}
        />

        {#if search}
          <button
            type="button"
            class="clear-search"
            onclick={() => (search = "")}
            aria-label={t("library.clearSearch", $language)}
          >
            ×
          </button>
        {/if}
      </div>

      <div class="sort-wrap">
        <svg
          class="sort-icon"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <path d="M3 6h18"></path>
          <path d="M6 12h12"></path>
          <path d="M10 18h4"></path>
        </svg>

        <select bind:value={sortBy} aria-label={t("library.sort", $language)}>
          <option value="playtime">{t("library.mostPlayed", $language)}</option>
          <option value="recent">{t("library.recentlyPlayed", $language)}</option>
          <option value="name">{t("library.nameAZ", $language)}</option>
        </select>
      </div>
    </div>
  </div>
{/snippet}

{#snippet platformBarContent()}
  <div class="platform-bar-inner">
    <div class="platform-filter" role="group" aria-label="Platform filter">
      <button
        type="button"
        data-platform="all"
        class={{ active: platformFilter === "all" }}
        onclick={() => (platformFilter = "all")}
      >
        <svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
          <rect x="3" y="3" width="7" height="7" rx="1.5"></rect>
          <rect x="14" y="3" width="7" height="7" rx="1.5"></rect>
          <rect x="3" y="14" width="7" height="7" rx="1.5"></rect>
          <rect x="14" y="14" width="7" height="7" rx="1.5"></rect>
        </svg>
        <span>{t("library.filterAll", $language)}</span>
        <span>{totalGamesCount}</span>
      </button>

      <button
        type="button"
        data-platform="steam"
        class={{ active: platformFilter === "steam" }}
        onclick={() => (platformFilter = "steam")}
      >
        <svg viewBox="0 0 24 24" width="14" height="14" fill="currentColor" aria-hidden="true">
          <path d="M12 2a10 10 0 0 0-9.95 9.1l5.36 2.22a2.83 2.83 0 0 1 1.6-.49l2.38-3.45v-.05a3.78 3.78 0 1 1 3.78 3.78h-.09l-3.4 2.43a2.84 2.84 0 0 1-5.66-.16L2.7 15.2A10 10 0 1 0 12 2Zm3.17 8.43a1.9 1.9 0 1 0 0-3.8 1.9 1.9 0 0 0 0 3.8Z"></path>
        </svg>
        <span>Steam</span>
        <span>{games.length}</span>
      </button>

      <button
        type="button"
        data-platform="riot"
        class={{ active: platformFilter === "riot" }}
        onclick={() => (platformFilter = "riot")}
      >
        <svg viewBox="0 0 24 24" width="14" height="14" fill="currentColor" aria-hidden="true">
          <path d="M12.6 2.5 3 6.6l2.1 10.6 2.6-.7-1.1-5.7 1.7-.4 1.3 6.7 2.8-.7-1.4-7.2 1.8-.4 1.6 8.2 5.1-1.3L21 4.8 12.6 2.5Z"></path>
        </svg>
        <span>Riot</span>
        <span>{riotGames.length}</span>
      </button>
    </div>

    <button
      type="button"
      class={{ "dlc-toggle": true, active: showDlc }}
      onclick={toggleDlc}
      role="switch"
      aria-checked={showDlc}
      title={showDlc
        ? t("library.hideDlcTools", $language)
        : t("library.showDlcTools", $language)}
    >
      <span class="dlc-toggle-label">
        {showDlc
          ? t("library.hideDlcTools", $language)
          : t("library.showDlcTools", $language)}
      </span>

      <span class="dlc-switch">
        <span class="dlc-switch-thumb"></span>
      </span>
    </button>
  </div>
{/snippet}

{#snippet emptyStateBody()}
  <div class="empty-icon">
    {filterBy === "favorites" ? "★" : "🎮"}
  </div>

  <h2>
    {#if filterBy === "favorites"}
      {t("library.noFavorites", $language)}
    {:else if search}
      {t("library.noGamesFound", $language)}
    {:else if filterBy === "installed"}
      {t("library.noInstalled", $language)}
    {:else}
      {t("library.empty", $language)}
    {/if}
  </h2>

  <p>
    {#if filterBy === "favorites"}
      {t("library.noFavoritesHint", $language)}
    {:else if search}
      {t("library.tryAnotherSearch", $language)}
    {:else if filterBy === "installed"}
      {t("library.noInstalledHint", $language)}
    {:else}
      {t("library.emptyHint", $language)}
    {/if}
  </p>

  {#if search}
    <button type="button" class="reset-search" onclick={() => (search = "")}>
      {t("library.clearSearch", $language)}
    </button>
  {:else if filterBy !== "all" || platformFilter !== "all"}
    <button
      type="button"
      class="reset-search"
      onclick={() => {
        filterBy = "all";
        platformFilter = "all";
      }}
    >
      {t("library.filterAll", $language)}
    </button>
  {/if}
{/snippet}

<div class="library">
  {#if isLiquidGlass}
    <LiquidGlass
      border={0.015}
      radius={20}
      aberration={5}
      dim={0.06}
      frost={0.025}
      containerClass="header glass-surface"
      class="library-glass-content"
    >
      {@render headerContent()}
    </LiquidGlass>

    <LiquidGlass
      radius={16}
      aberration={4}
      dim={0.045}
      frost={0.02}
      containerClass="toolbar glass-surface"
      class="library-glass-content"
    >
      {@render toolbarContent()}
    </LiquidGlass>

    <LiquidGlass
      radius={16}
      aberration={4}
      dim={0.045}
      frost={0.02}
      containerClass="platform-bar glass-surface"
      class="library-glass-content"
    >
      {@render platformBarContent()}
    </LiquidGlass>
  {:else}
    <div class="header glass-surface">
      {@render headerContent()}
    </div>

    <div class="toolbar glass-surface">
      {@render toolbarContent()}
    </div>

    <div class="platform-bar glass-surface">
      {@render platformBarContent()}
    </div>
  {/if}

  {#if error}
    {#if isLiquidGlass}
      <LiquidGlass
        radius={16}
        aberration={4}
        dim={0.05}
        frost={0.025}
        containerClass="error-box glass-surface"
        class="library-glass-content"
      >
        <div class="error-icon">!</div>
        <div>
          <p class="error-title">{error}</p>
          <p class="hint">
            {t("library.errorHint", $language)}
          </p>
        </div>
      </LiquidGlass>
    {:else}
      <div class="error-box glass-surface">
        <div class="error-icon">!</div>
        <div>
          <p class="error-title">{error}</p>
          <p class="hint">
            {t("library.errorHint", $language)}
          </p>
        </div>
      </div>
    {/if}
  {:else if loading}
    {#if isLiquidGlass}
      <LiquidGlass
        radius={16}
        aberration={4}
        dim={0.05}
        frost={0.025}
        containerClass="loading-state glass-surface"
        class="library-glass-content"
      >
        <div class="loader"></div>
        <p>{t("library.loading", $language)}</p>
      </LiquidGlass>
    {:else}
      <div class="loading-state glass-surface">
        <div class="loader"></div>
        <p>{t("library.loading", $language)}</p>
      </div>
    {/if}
  {:else if filteredCount === 0}
    {#if isLiquidGlass}
      <LiquidGlass
        radius={16}
        aberration={4}
        dim={0.05}
        frost={0.025}
        containerClass="empty-state glass-surface"
        class="library-glass-content"
      >
        {@render emptyStateBody()}
      </LiquidGlass>
    {:else}
      <div class="empty-state glass-surface">
        {@render emptyStateBody()}
      </div>
    {/if}
  {:else}
    <div class="grid">
      {#each filtered as game, i (`steam-${game.app_id}`)}
        {@render gameCard(game, i)}
      {/each}

      {#each filteredRiot as game (game.id)}
        {@render riotGameCard(game)}
      {/each}
    </div>
  {/if}
</div>