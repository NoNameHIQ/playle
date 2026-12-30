
<script lang="ts">
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import {
    searchGames,
    getTopSellers,
    type GameSummary
  } from "$lib/api";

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

  onMount(() => {
    async function loadPopular() {
      try {
        popular = await getTopSellers(12);
      } catch (e) {
        popularError = String(e);
      } finally {
        popularLoading = false;
      }
    }

    loadPopular();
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
    <span class="playle-eyebrow">
      {t("discover.explore", $language)}
    </span>

    <h1>{t("discover.title", $language)}</h1>

    <p class="subtitle">
      {t("discover.subtitle", $language)}
    </p>
  </div>

  <div class="playle-search">
    <input
      class="playle-input"
      type="text"
      placeholder={t("discover.searchPlaceholder", $language)}
      bind:value={query}
      onkeydown={onKeydown}
    />

    <button
      class="playle-button"
      onclick={doSearch}
      disabled={loading || !query.trim()}
    >
      {loading
        ? t("discover.searching", $language)
        : t("discover.search", $language)}
    </button>
  </div>

  {#if searched}
    {#if loading}
      <div class="playle-loading">
        <div class="playle-spinner"></div>
        <span>{t("discover.searchingSteam", $language)}</span>
      </div>
    {:else if error}
      <div class="playle-error">
        <p class="playle-error-message">
          {t("discover.searchError", $language)}
        </p>

        <p class="playle-error-details">{error}</p>

        <p class="playle-error-hint">
          {t("discover.connectionHint", $language)}
        </p>
      </div>
    {:else if results.length === 0}
      <div class="playle-empty">
        <div class="playle-empty-icon">⌕</div>

        <h3 class="playle-empty-title">
          {t("discover.noResults", $language)}
        </h3>

        <p class="playle-empty-description">
          {t("discover.tryDifferent", $language)}
        </p>
      </div>
    {:else}
      <div class="playle-section-header">
        <div>
          <h2 class="playle-section-title">
            {t("discover.results", $language)}
          </h2>

          <p class="playle-section-description">
            {results.length} {t("discover.resultsFound", $language)}
          </p>
        </div>

        <button
          class="playle-button playle-button--secondary"
          onclick={clearSearch}
        >
          {t("discover.clear", $language)}
        </button>
      </div>

      <div class="playle-grid">
        {#each results as game (game.app_id)}
          <GameCard {game} onclick={() => openGame(game.app_id)} />
        {/each}
      </div>
    {/if}
  {:else if popularLoading}
    <div class="playle-loading">
      <div class="playle-spinner"></div>
      <span>{t("discover.loadingGames", $language)}</span>
    </div>
  {:else if popularError}
    <div class="playle-error">
      <p class="playle-error-message">
        {t("discover.popularError", $language)}
      </p>

      <p class="playle-error-details">{popularError}</p>
    </div>
  {:else if popular.length === 0}
    <div class="playle-empty">
      <div class="playle-empty-icon">◇</div>

      <h3 class="playle-empty-title">
        {t("discover.noFeatured", $language)}
      </h3>
    </div>
  {:else}
    <div class="playle-section-header">
      <div>
        <span class="playle-eyebrow">
          {t("discover.trending", $language)}
        </span>

        <h2 class="playle-section-title">
          {t("discover.popular", $language)}
        </h2>

        <p class="playle-section-description">
          {t("discover.popularSubtitle", $language)}
        </p>
      </div>

      <span class="playle-count">
        {popular.length} {t("discover.games", $language)}
      </span>
    </div>

    <div class="playle-grid">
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

  .playle-section-header h2 {
    color: var(--text);
  }

  @media (max-width: 600px) {
    h1 {
      font-size: 25px;
    }
  }
</style>
