
<script lang="ts">
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { searchGames, getTopSellers, type GameSummary } from "$lib/api";
  import GameCard from "$lib/GameCard.svelte";
  import { language } from "$lib/store";
  import { t } from "$lib/i18n";

  let query = $state("");
  let results = $state<GameSummary[]>([]);
  let loading = $state(false);
  let searched = $state(false);

  let popular = $state<GameSummary[]>([]);
  let popularLoading = $state(true);
  let popularError = $state<string | null>(null);
  let error = $state<string | null>(null);

  onMount(async () => {
    try {
      popular = await getTopSellers(12);
    } catch (e) {
      popularError = String(e);
    } finally {
      popularLoading = false;
    }
  });

  async function doSearch() {
    const term = query.trim();

    if (!term || loading) return;

    loading = true;
    searched = true;
    error = null;

    try {
      results = await searchGames(term, 30);
    } catch (e) {
      error = String(e);
      results = [];
    } finally {
      loading = false;
    }
  }

  function onKeydown(e: KeyboardEvent) {
    if (e.key === "Enter") {
      doSearch();
    }
  }

  function clearSearch() {
    query = "";
    results = [];
    searched = false;
    error = null;
  }

  function openGame(appId: number) {
    goto(`/game/${appId}`);
  }
</script>

<div class="discover">
  <div class="hero">
    <span class="eyebrow">{t("discover.explore", $language)}</span>
    <h1>{t("discover.title", $language)}</h1>
    <p class="subtitle">
      {t("discover.subtitle", $language)}
    </p>
  </div>

  <div class="search-bar">
    <input
      type="text"
      placeholder={t("discover.searchPlaceholder", $language)}
      bind:value={query}
      onkeydown={onKeydown}
    />

    <button onclick={doSearch} disabled={loading || !query.trim()}>
      {loading
        ? t("discover.searching", $language)
        : t("discover.search", $language)}
    </button>
  </div>

  {#if searched}
    {#if loading}
      <div class="loading">
        <div class="loader"></div>
        <span>{t("discover.searchingSteam", $language)}</span>
      </div>
    {:else if error}
      <div class="error-box">
        <p>{t("discover.searchError", $language)}</p>
        <p class="error-details">{error}</p>
        <p class="hint">
          {t("discover.connectionHint", $language)}
        </p>
      </div>
    {:else if results.length === 0}
      <div class="empty">
        <div class="empty-icon">⌕</div>
        <h3>{t("discover.noResults", $language)}</h3>
        <p>{t("discover.tryDifferent", $language)}</p>
      </div>
    {:else}
      <div class="results-header">
        <div>
          <h2>{t("discover.results", $language)}</h2>
          <p>
            {results.length} {t("discover.resultsFound", $language)}
          </p>
        </div>

        <button class="clear-btn" onclick={clearSearch}>
          {t("discover.clear", $language)}
        </button>
      </div>

      <div class="grid">
        {#each results as game (game.app_id)}
          <GameCard {game} onclick={() => openGame(game.app_id)} />
        {/each}
      </div>
    {/if}
  {:else if popularLoading}
    <div class="loading">
      <div class="loader"></div>
      <span>{t("discover.loadingGames", $language)}</span>
    </div>
  {:else if popularError}
    <div class="error-box">
      <p>{t("discover.popularError", $language)}</p>
      <p class="error-details">{popularError}</p>
    </div>
  {:else if popular.length === 0}
    <div class="empty">
      <div class="empty-icon">◇</div>
      <h3>{t("discover.noFeatured", $language)}</h3>
    </div>
  {:else}
    <div class="section-header">
      <div>
        <span class="eyebrow">{t("discover.trending", $language)}</span>
        <h2 class="section-title">
          {t("discover.popular", $language)}
        </h2>
        <p class="section-subtitle">
          {t("discover.popularSubtitle", $language)}
        </p>
      </div>

      <span class="game-count">
        {popular.length} {t("discover.games", $language)}
      </span>
    </div>

    <div class="grid">
      {#each popular as game (game.app_id)}
        <GameCard {game} onclick={() => openGame(game.app_id)} />
      {/each}
    </div>
  {/if}
</div>

<style>
  .discover {
    max-width: 1200px;
  }

  .hero {
    margin-bottom: 28px;
  }

  .eyebrow {
    display: block;
    color: var(--accent-text);
    font-size: 11px;
    font-weight: 800;
    letter-spacing: 1.5px;
    text-transform: uppercase;
    margin-bottom: 8px;
  }

  h1 {
    font-size: 30px;
    font-weight: 800;
    margin: 0 0 8px;
    color: var(--text);
    letter-spacing: -0.8px;
  }

  .subtitle {
    color: var(--text-secondary);
    font-size: 15px;
    margin: 0;
  }

  .search-bar {
    display: flex;
    gap: 10px;
    margin-bottom: 32px;
  }

  input {
    flex: 1;
    min-width: 0;
    padding: 13px 16px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: var(--input-bg);
    color: var(--text);
    font-size: 15px;
    outline: none;
    transition: border-color 0.15s, box-shadow 0.15s;
  }

  input:focus {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }

  input::placeholder {
    color: var(--text-secondary);
    opacity: 0.7;
  }

  button {
    padding: 12px 24px;
    border-radius: 10px;
    border: none;
    background: var(--accent);
    color: #fff;
    font-size: 14px;
    font-weight: 700;
    cursor: pointer;
    transition: background 0.15s, opacity 0.15s;
    white-space: nowrap;
  }

  button:hover:not(:disabled) {
    background: var(--accent-hover);
  }

  button:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .results-header,
  .section-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    margin-bottom: 18px;
  }

  .results-header h2 {
    color: var(--text);
    font-size: 19px;
    font-weight: 750;
    margin: 0 0 4px;
  }

  .results-header p,
  .section-subtitle {
    color: var(--text-secondary);
    font-size: 13px;
    margin: 0;
  }

  .clear-btn {
    background: var(--hover-bg);
    border: 1px solid var(--border);
    color: var(--text-secondary);
    padding: 9px 14px;
    font-size: 12px;
  }

  .clear-btn:hover:not(:disabled) {
    color: var(--text);
    background: var(--card-bg);
  }

  .section-title {
    font-size: 21px;
    font-weight: 800;
    color: var(--text);
    margin: 0 0 5px;
    letter-spacing: -0.4px;
  }

  .game-count {
    color: var(--text-secondary);
    font-size: 12px;
    font-weight: 600;
    background: var(--card-bg);
    border: 1px solid var(--border);
    border-radius: 8px;
    padding: 7px 11px;
    white-space: nowrap;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    gap: 16px;
  }

  .loading {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 12px;
    padding: 70px 20px;
    color: var(--text-secondary);
    font-size: 14px;
  }

  .loader {
    width: 18px;
    height: 18px;
    border: 2px solid var(--border);
    border-top-color: var(--accent);
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  .empty {
    text-align: center;
    padding: 70px 20px;
    color: var(--text-secondary);
  }

  .empty-icon {
    font-size: 38px;
    color: var(--accent-text);
    margin-bottom: 12px;
  }

  .empty h3 {
    color: var(--text);
    font-size: 17px;
    margin: 0 0 7px;
  }

  .empty p {
    font-size: 13px;
    margin: 0;
  }

  .error-box {
    background: rgba(244, 67, 54, 0.06);
    border: 1px solid rgba(244, 67, 54, 0.25);
    border-radius: 12px;
    padding: 24px;
    text-align: center;
  }

  .error-box p {
    margin: 0 0 8px;
    color: #ef5350;
  }

  .error-box .error-details {
    font-size: 12px;
    color: var(--text-secondary);
    overflow-wrap: anywhere;
  }

  .hint {
    font-size: 13px;
    color: var(--text-secondary) !important;
  }

  @media (max-width: 600px) {
    h1 {
      font-size: 25px;
    }

    .search-bar {
      flex-direction: column;
    }

    .search-bar button {
      width: 100%;
    }

    .results-header,
    .section-header {
      align-items: flex-start;
    }

    .grid {
      grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
      gap: 12px;
    }
  }
</style>
