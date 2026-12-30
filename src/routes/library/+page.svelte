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
    type OwnedGame
  } from "$lib/api";
  import { language } from "$lib/store";
  import { t } from "$lib/i18n";
  import "$lib/styles/library.css";

  type FilterMode = "all" | "installed" | "favorites";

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

  let games = $state<OwnedGame[]>([]);
  let favorites = $state<number[]>([]);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let search = $state("");
  let sortBy = $state<"playtime" | "name" | "recent">("playtime");
  let filterBy = $state<FilterMode>("all");
  let needsSteamId = $state(false);
  let favoriteLoading = $state<number[]>([]);
  let actionLoading = $state<number[]>([]);
  let showDlc = $state(false);

  onMount(() => {
    async function loadLibrary() {
      try {
        const config = await getConfig();
        needsSteamId = !config.steam_id64?.trim();
        showDlc = localStorage.getItem("playle-show-dlc") === "true";
        const [library, favoriteIds] = await Promise.all([
          getLibrary(showDlc),
          getFavorites()
        ]);

        // Only display actual games, excluding Steam system tools
        games = library.filter(isActualGame);
        
        favorites = favoriteIds;
      } catch (e) {
        error =
          typeof e === "string"
            ? e
            : e instanceof Error
              ? e.message
              : t("library.loadError", $language);
      } finally {
        loading = false;
      }
    }

    loadLibrary();
  });

  let filtered = $derived.by(() => {
    let list = [...games];

    if (filterBy === "installed") {
      list = list.filter((game) => game.installed);
    } else if (filterBy === "favorites") {
      list = list.filter((game) => favorites.includes(game.app_id));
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

  let totalPlaytime = $derived(
    games.reduce((sum, game) => sum + game.playtime_minutes, 0)
  );

  let installedCount = $derived(
    games.filter((game) => game.installed).length
  );

  // Count favorites only for actual games in the library
  let favoriteCount = $derived(
    games.filter((game) => favorites.includes(game.app_id)).length
  );

  async function toggleFavorite(appId: number) {
    if (favoriteLoading.includes(appId)) return;

    favoriteLoading = [...favoriteLoading, appId];

    try {
      if (favorites.includes(appId)) {
        favorites = await removeFromFavorites(appId);
      } else {
        favorites = await addToFavorites(appId);
      }
    } catch (e) {
      error =
        typeof e === "string"
          ? e
          : e instanceof Error
            ? e.message
            : t("library.loadError", $language);
    } finally {
      favoriteLoading = favoriteLoading.filter((id) => id !== appId);
    }
  }

  async function toggleDlc() {
    showDlc = !showDlc;
    localStorage.setItem("playle-show-dlc", String(showDlc));

    loading = true;
    error = null;

    try {
      const library = await getLibrary(showDlc);
      games = library.filter(isActualGame);
    } catch (e) {
      error =
        typeof e === "string"
          ? e
          : e instanceof Error
            ? e.message
            : t("library.loadError", $language);
    } finally {
      loading = false;
    }
  }

  async function play(appId: number) {
    if (actionLoading.includes(appId)) return;

    actionLoading = [...actionLoading, appId];

    try {
      await launchGame(appId);
    } catch (e) {
      error =
        typeof e === "string"
          ? e
          : e instanceof Error
            ? e.message
            : t("library.launchError", $language);
    } finally {
      actionLoading = actionLoading.filter((id) => id !== appId);
    }
  }

  function handleGameAction(appId: number) {
    play(appId);
  }

  function openGame(appId: number) {
    goto(`/game/${appId}`);
  }

  function handleCardKeydown(e: KeyboardEvent, appId: number) {
    if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      openGame(appId);
    }
  }

  function hideImage(e: Event) {
    if (e.currentTarget instanceof HTMLImageElement) {
      e.currentTarget.style.display = "none";
    }
  }
</script>

<div class="library">
  <header class="header">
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
        <span class="stat-value">{filtered.length}</span>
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

  <div class="toolbar">
    <div class="filter-tabs">
      <button
        class={{
          active: filterBy === "all"
        }}
        onclick={() => (filterBy = "all")}
      >
        {t("library.filterAll", $language)}
        <span>{games.length}</span>
      </button>

      <button
        class={{
          active: filterBy === "installed"
        }}
        onclick={() => (filterBy = "installed")}
      >
        {t("library.filterInstalled", $language)}
        <span>{installedCount}</span>
      </button>

      <button
        class={{
          active: filterBy === "favorites"
        }}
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


  <div class="library-dlc-row">
    <button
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

  {#if error}
    <div class="error-box">
      <div class="error-icon">!</div>
      <div>
        <p class="error-title">{error}</p>
        <p class="hint">
          {t("library.errorHint", $language)}
        </p>
      </div>
    </div>
  {:else if loading}
    <div class="loading-state">
      <div class="loader"></div>
      <p>{t("library.loading", $language)}</p>
    </div>
  {:else if filtered.length === 0}
    <div class="empty-state">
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
        <button class="reset-search" onclick={() => (search = "")}>
          {t("library.clearSearch", $language)}
        </button>
      {:else if filterBy !== "all"}
        <button class="reset-search" onclick={() => (filterBy = "all")}>
          {t("library.filterAll", $language)}
        </button>
      {/if}
    </div>
  {:else}
    <div class="grid">
      {#each filtered as game, i (game.app_id)}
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
                "is-favorite": favorites.includes(game.app_id)
              }}
              disabled={favoriteLoading.includes(game.app_id)}
              aria-label={favorites.includes(game.app_id)
                ? t("library.unfavorite", $language)
                : t("library.favorite", $language)}
              title={favorites.includes(game.app_id)
                ? t("library.unfavorite", $language)
                : t("library.favorite", $language)}
              onclick={(e) => {
                e.stopPropagation();
                toggleFavorite(game.app_id);
              }}
              onkeydown={(e) => e.stopPropagation()}
            >
              {favorites.includes(game.app_id) ? "★" : "☆"}
            </button>

            {#if game.installed}
              <div class="installed-badge">
                <span class="installed-dot"></span>
                {t("library.installed", $language)}
              </div>
            {/if}

            {#if sortBy === "playtime"}
              {#if i < 3 && game.playtime_minutes > 0}
                <div class="rank-badge">
                  <span class="rank-number">#{i + 1}</span>
                  {t("library.mostPlayedBadge", $language)}
                </div>
              {/if}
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
              disabled={actionLoading.includes(game.app_id)}
              onclick={(e) => {
                e.stopPropagation();
                handleGameAction(game.app_id);
              }}
            >
              <span class="play-btn-icon">
                {actionLoading.includes(game.app_id)
                  ? "…"
                  : game.installed ? "▶" : "↓"}
              </span>

              {#if actionLoading.includes(game.app_id)}
                {game.installed
                  ? t("library.play", $language)
                  : t("library.install", $language)}
              {:else}
                {game.installed
                  ? t("library.play", $language)
                  : t("library.install", $language)}
              {/if}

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
      {/each}
    </div>
  {/if}
</div>