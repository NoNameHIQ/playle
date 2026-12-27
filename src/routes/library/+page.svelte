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

  type FilterMode = "all" | "installed" | "favorites";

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

  onMount(async () => {
    try {
      const config = await getConfig();
      needsSteamId = !config.steam_id64?.trim();

      const [library, favoriteIds] = await Promise.all([
        getLibrary(),
        getFavorites()
      ]);

      games = library;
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

  let favoriteCount = $derived(favorites.length);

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
    (e.currentTarget as HTMLImageElement).style.display = "none";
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
        <span class="stat-value">{games.length}</span>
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
        class:active={filterBy === "all"}
        onclick={() => (filterBy = "all")}
      >
        {t("library.filterAll", $language)}
        <span>{games.length}</span>
      </button>

      <button
        class:active={filterBy === "installed"}
        onclick={() => (filterBy = "installed")}
      >
        {t("library.filterInstalled", $language)}
        <span>{installedCount}</span>
      </button>

      <button
        class:active={filterBy === "favorites"}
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

    <div class="results-count">
      <span>{filtered.length}</span>
      {filtered.length === 1
        ? t("library.game", $language)
        : t("library.games", $language)}
    </div>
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
              class="favorite-button"
              class:is-favorite={favorites.includes(game.app_id)}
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
              class:installed={game.installed}
              class="play-btn"
              disabled={actionLoading.includes(game.app_id)}
              onclick={(e) => {
                e.stopPropagation();
                handleGameAction(game.app_id, game.installed);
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

<style>
  .library {
    width: 100%;
    max-width: 1500px;
    margin: 0 auto;
    padding-bottom: 32px;
  }

  .header {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 24px;
    margin-bottom: 30px;
    flex-wrap: wrap;
  }

  .heading {
    min-width: 220px;
  }

  .eyebrow {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--accent-text);
    font-size: 11px;
    font-weight: 800;
    letter-spacing: 1.8px;
    margin-bottom: 10px;
  }

  .eyebrow-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 10px var(--accent);
  }

  h1 {
    font-size: clamp(28px, 3vw, 36px);
    font-weight: 800;
    letter-spacing: -1.2px;
    margin: 0;
    color: var(--text);
  }

  .subtitle {
    color: var(--text-secondary);
    font-size: 13px;
    margin: 8px 0 0;
  }

  .stats {
    display: flex;
    align-items: center;
    gap: 22px;
    padding: 14px 20px;
    border: 1px solid var(--border);
    border-radius: 14px;
    background: var(--card-bg);
  }

  .stat {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .stat-value {
    color: var(--text);
    font-size: 18px;
    font-weight: 800;
    white-space: nowrap;
  }

  .stat-label {
    color: var(--text-muted);
    font-size: 10px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.8px;
    white-space: nowrap;
  }

  .stat-divider {
    width: 1px;
    height: 30px;
    background: var(--border);
  }

  .toolbar {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 22px;
    flex-wrap: wrap;
  }

  .filter-tabs {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 4px;
    border: 1px solid var(--border);
    border-radius: 10px;
    background: var(--card-bg);
  }

  .filter-tabs button {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 8px 10px;
    border: 1px solid transparent;
    border-radius: 7px;
    background: transparent;
    color: var(--text-muted);
    font-size: 11px;
    font-weight: 700;
    white-space: nowrap;
    cursor: pointer;
    transition: 0.2s ease;
  }

  .filter-tabs button:hover {
    color: var(--text);
    background: var(--hover-bg);
  }

  .filter-tabs button.active {
    color: var(--text);
    background: var(--hover-bg);
    border-color: var(--border);
  }

  .filter-tabs button span:not(.filter-star) {
    color: var(--text-muted);
    font-size: 10px;
  }

  .filter-star {
    color: #eab308;
  }

  .search-wrap,
  .sort-wrap {
    height: 42px;
    display: flex;
    align-items: center;
    gap: 10px;
    border: 1px solid var(--border);
    background: var(--input-bg);
    border-radius: 10px;
    transition: border-color 0.2s, box-shadow 0.2s;
  }

  .search-wrap {
    flex: 1;
    min-width: 180px;
    padding: 0 12px;
  }

  .sort-wrap {
    padding: 0 12px;
  }

  .search-wrap:focus-within,
  .sort-wrap:focus-within {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }

  .search-icon,
  .sort-icon {
    width: 17px;
    height: 17px;
    flex-shrink: 0;
    color: var(--text-muted);
  }

  input,
  select {
    border: none;
    outline: none;
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: 13px;
  }

  .search-wrap input {
    width: 100%;
    height: 100%;
  }

  input::placeholder {
    color: var(--text-muted);
  }

  select {
    cursor: pointer;
    min-width: 125px;
  }

  select option {
    background: var(--card-bg);
    color: var(--text);
  }

  .clear-search {
    border: none;
    background: transparent;
    color: var(--text-muted);
    font-size: 21px;
    cursor: pointer;
    padding: 0 2px;
    line-height: 1;
  }

  .clear-search:hover {
    color: var(--text);
  }

  .results-count {
    color: var(--text-muted);
    font-size: 12px;
    margin-left: auto;
    white-space: nowrap;
  }

  .results-count span {
    color: var(--text);
    font-weight: 800;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(230px, 1fr));
    gap: 18px;
  }

  .game-card {
    min-width: 0;
    overflow: hidden;
    background: var(--card-bg);
    border: 1px solid var(--border);
    border-radius: 14px;
    cursor: pointer;
    outline: none;
    transition:
      transform 0.22s ease,
      border-color 0.22s ease,
      box-shadow 0.22s ease;
  }

  .game-card:hover {
    transform: translateY(-5px);
    border-color: var(--accent);
    box-shadow: 0 12px 30px rgba(0, 0, 0, 0.18);
  }

  .game-card:focus-visible {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }

  .image-wrap {
    position: relative;
    width: 100%;
    aspect-ratio: 16 / 9;
    background: var(--hover-bg);
    overflow: hidden;
  }

  .image-wrap img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
    transition: transform 0.4s ease;
  }

  .game-card:hover .image-wrap img {
    transform: scale(1.06);
  }

  .placeholder {
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--text-muted);
    font-size: 40px;
  }

  .image-gradient {
    position: absolute;
    inset: 0;
    pointer-events: none;
    background: linear-gradient(
      180deg,
      rgba(0, 0, 0, 0.22) 0%,
      transparent 35%,
      rgba(0, 0, 0, 0.3) 100%
    );
  }

  .favorite-button {
    position: absolute;
    z-index: 4;
    top: 10px;
    right: 10px;
    width: 32px;
    height: 32px;
    display: flex;
    align-items: center;
    justify-content: center;
    border: 1px solid rgba(255, 255, 255, 0.2);
    border-radius: 8px;
    background: rgba(12, 16, 20, 0.78);
    color: white;
    font-size: 21px;
    line-height: 1;
    cursor: pointer;
    opacity: 0;
    transform: translateY(-3px);
    transition: 0.2s ease;
    backdrop-filter: blur(8px);
  }

  .game-card:hover .favorite-button,
  .favorite-button.is-favorite {
    opacity: 1;
    transform: translateY(0);
  }

  .favorite-button.is-favorite {
    color: #fbbf24;
  }

  .favorite-button:hover {
    background: rgba(12, 16, 20, 0.95);
    transform: scale(1.08);
  }

  .favorite-button:disabled {
    cursor: wait;
    opacity: 0.5;
  }

  .installed-badge {
    position: absolute;
    top: 10px;
    left: 10px;
    display: inline-flex;
    align-items: center;
    gap: 7px;
    padding: 6px 9px;
    border-radius: 7px;
    background: rgba(12, 16, 20, 0.82);
    color: #b7f7c5;
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 0.5px;
    text-transform: uppercase;
    backdrop-filter: blur(10px);
    border: 1px solid rgba(100, 220, 130, 0.2);
    z-index: 2;
  }

  .installed-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: #4ade80;
    box-shadow: 0 0 8px rgba(74, 222, 128, 0.6);
  }

  .rank-badge {
    position: absolute;
    bottom: 10px;
    left: 10px;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 5px 8px;
    border-radius: 6px;
    color: #fff;
    background: rgba(12, 16, 20, 0.75);
    backdrop-filter: blur(8px);
    font-size: 10px;
    font-weight: 700;
    z-index: 2;
  }

  .rank-number {
    color: #fbbf24;
    font-weight: 900;
  }

  .image-play {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    opacity: 0;
    transition: opacity 0.2s ease;
    z-index: 1;
  }

  .image-play span {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 44px;
    height: 44px;
    padding-left: 3px;
    border-radius: 50%;
    background: var(--accent);
    color: white;
    font-size: 16px;
    box-shadow: 0 0 25px rgba(0, 0, 0, 0.3);
    transform: scale(0.85);
    transition: transform 0.2s ease;
  }

  .game-card:hover .image-play {
    opacity: 1;
  }

  .game-card:hover .image-play span {
    transform: scale(1);
  }

  .info {
    padding: 13px;
  }

  .game-heading {
    display: flex;
    align-items: flex-start;
    min-height: 38px;
  }

  .name {
    color: var(--text);
    font-size: 14px;
    font-weight: 750;
    letter-spacing: -0.2px;
    margin: 0;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    line-height: 1.35;
  }

  .meta {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    min-height: 28px;
    margin: 8px 0 12px;
    flex-wrap: wrap;
  }

  .playtime {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--accent-text);
    font-size: 12px;
    font-weight: 800;
  }

  .playtime svg {
    width: 14px;
    height: 14px;
    flex-shrink: 0;
  }

  .last {
    color: var(--text-muted);
    font-size: 10px;
    text-align: right;
  }

  .never-played {
    opacity: 0.7;
  }

  .play-btn {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    position: relative;
    padding: 10px 12px;
    border-radius: 8px;
    border: 1px solid transparent;
    background: var(--accent);
    color: #ffffff;
    font-size: 12px;
    font-weight: 800;
    cursor: pointer;
    transition:
      background 0.2s ease,
      transform 0.15s ease,
      border-color 0.2s ease;
  }

  .play-btn:hover {
    background: var(--accent-hover);
  }

  .play-btn:active {
    transform: scale(0.98);
  }

  .play-btn:disabled {
    opacity: 0.65;
    cursor: wait;
  }

  .play-btn-icon {
    font-size: 10px;
  }

  .play-arrow {
    width: 14px;
    height: 14px;
    position: absolute;
    right: 12px;
    opacity: 0;
    transform: translateX(-3px);
    transition: opacity 0.2s ease, transform 0.2s ease;
  }

  .play-btn:hover .play-arrow {
    opacity: 1;
    transform: translateX(0);
  }

  .loading-state,
  .empty-state {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    min-height: 300px;
    padding: 50px 20px;
    color: var(--text-secondary);
  }

  .loader {
    width: 32px;
    height: 32px;
    border: 3px solid var(--border);
    border-top-color: var(--accent);
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
    margin-bottom: 14px;
  }

  .loading-state p {
    font-size: 13px;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  .empty-icon {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 64px;
    height: 64px;
    border-radius: 18px;
    background: var(--accent-soft);
    font-size: 28px;
    margin-bottom: 18px;
    color: #fbbf24;
  }

  .empty-state h2 {
    color: var(--text);
    font-size: 20px;
    margin: 0 0 8px;
  }

  .empty-state p {
    color: var(--text-secondary);
    font-size: 13px;
    margin: 0;
  }

  .reset-search {
    margin-top: 18px;
    padding: 9px 16px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--card-bg);
    color: var(--text);
    cursor: pointer;
    font-weight: 700;
    font-size: 12px;
  }

  .reset-search:hover {
    border-color: var(--accent);
  }

  .error-box {
    display: flex;
    align-items: flex-start;
    gap: 14px;
    background: rgba(244, 67, 54, 0.06);
    border: 1px solid rgba(244, 67, 54, 0.25);
    border-radius: 12px;
    padding: 22px;
    margin-top: 20px;
  }

  .error-icon {
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    width: 28px;
    height: 28px;
    border-radius: 50%;
    background: rgba(244, 67, 54, 0.15);
    color: #ef5350;
    font-weight: 900;
  }

  .error-title {
    margin: 0 0 6px;
    color: #ef5350;
    font-size: 14px;
    font-weight: 700;
  }

  .hint {
    margin: 0;
    color: var(--text-secondary);
    font-size: 12px;
    line-height: 1.5;
  }

  .library-warning {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 16px 18px;
    margin-bottom: 22px;
    border: 1px solid rgba(217, 164, 65, 0.25);
    border-radius: 12px;
    background: rgba(217, 164, 65, 0.07);
  }

  .warning-icon {
    color: #d9a441;
    font-size: 22px;
    flex-shrink: 0;
  }

  .warning-content {
    flex: 1;
  }

  .warning-content strong {
    color: var(--text);
    font-size: 13px;
  }

  .warning-content p {
    color: var(--text-secondary);
    font-size: 12px;
    margin: 4px 0 0;
    line-height: 1.5;
  }

  .library-warning button {
    padding: 8px 12px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--card-bg);
    color: var(--text);
    cursor: pointer;
    font-size: 12px;
    font-weight: 700;
    white-space: nowrap;
  }

  .library-warning button:hover {
    border-color: var(--accent);
  }

  button:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 3px;
  }

  @media (max-width: 900px) {
    .header {
      align-items: flex-start;
      flex-direction: column;
    }

    .stats {
      width: 100%;
      justify-content: space-between;
    }
  }

  @media (max-width: 600px) {
    .grid {
      grid-template-columns: repeat(auto-fill, minmax(155px, 1fr));
      gap: 12px;
    }

    .toolbar {
      gap: 8px;
    }

    .filter-tabs {
      width: 100%;
    }

    .filter-tabs button {
      flex: 1;
      justify-content: center;
      padding: 8px 5px;
      font-size: 10px;
    }

    .search-wrap {
      min-width: 100%;
    }

    .sort-wrap {
      flex: 1;
    }

    .sort-wrap select {
      width: 100%;
    }

    .stats {
      gap: 12px;
      padding: 12px;
    }

    .stat-value {
      font-size: 15px;
    }

    .stat-label {
      font-size: 9px;
    }

    .info {
      padding: 10px;
    }

    .name {
      font-size: 12px;
    }

    .meta {
      align-items: flex-start;
      flex-direction: column;
      gap: 5px;
    }

    .last {
      text-align: left;
    }

    .library-warning {
      align-items: flex-start;
      flex-wrap: wrap;
    }

    .warning-content {
      min-width: 0;
    }

    .library-warning button {
      margin-left: 34px;
    }

    .favorite-button {
      opacity: 1;
      transform: none;
    }
  }
</style>