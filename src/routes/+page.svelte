<script lang="ts">
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import {
    searchGames,
    getTopSellers,
    type GameSummary
  } from "$lib/api";

  import GameCard from "$lib/components/GameCard.svelte";
  import LiquidGlass from "$lib/uix/LiquidGlass.svelte";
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
  <!-- HERO -->
  <LiquidGlass
    border={0.002}
    radius={20}
    aberration={5}
    dim={0.06}
    frost={0.025}
    containerClass="discover-hero glass-surface"
    class="discover-glass-content"
  >
    <div class="hero">
      <span class="playle-eyebrow">
        {t("discover.explore", $language)}
      </span>

      <h1>{t("discover.title", $language)}</h1>

      <p class="subtitle">
        {t("discover.subtitle", $language)}
      </p>
    </div>
  </LiquidGlass>
<!-- SEARCH -->
<LiquidGlass
  radius={14}
  aberration={4}
  dim={0.04}
  frost={0.02}
  containerClass="playle-search"
  class="discover-glass-content"
>
  <div class="search-container">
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
</LiquidGlass>

  {#if searched}
    {#if loading}
      <LiquidGlass
        radius={16}
        aberration={4}
        dim={0.05}
        frost={0.025}
        containerClass="playle-loading glass-surface"
        class="discover-glass-content"
      >
        <div class="playle-spinner"></div>
        <span>{t("discover.searchingSteam", $language)}</span>
      </LiquidGlass>

    {:else if error}
      <LiquidGlass
        radius={16}
        aberration={4}
        dim={0.05}
        frost={0.025}
        containerClass="playle-error glass-surface"
        class="discover-glass-content"
      >
        <p class="playle-error-message">
          {t("discover.searchError", $language)}
        </p>

        <p class="playle-error-details">{error}</p>

        <p class="playle-error-hint">
          {t("discover.connectionHint", $language)}
        </p>
      </LiquidGlass>

    {:else if results.length === 0}
      <LiquidGlass
        radius={16}
        aberration={4}
        dim={0.05}
        frost={0.025}
        containerClass="playle-empty glass-surface"
        class="discover-glass-content"
      >
        <div class="playle-empty-icon">⌕</div>

        <h3 class="playle-empty-title">
          {t("discover.noResults", $language)}
        </h3>

        <p class="playle-empty-description">
          {t("discover.tryDifferent", $language)}
        </p>
      </LiquidGlass>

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
    <LiquidGlass
      radius={16}
      aberration={4}
      dim={0.05}
      frost={0.025}
      containerClass="playle-loading glass-surface"
      class="discover-glass-content"
    >
      <div class="playle-spinner"></div>
      <span>{t("discover.loadingGames", $language)}</span>
    </LiquidGlass>

  {:else if popularError}
    <LiquidGlass
      radius={16}
      aberration={4}
      dim={0.05}
      frost={0.025}
      containerClass="playle-error glass-surface"
      class="discover-glass-content"
    >
      <p class="playle-error-message">
        {t("discover.popularError", $language)}
      </p>

      <p class="playle-error-details">{popularError}</p>
    </LiquidGlass>

  {:else if popular.length === 0}
    <LiquidGlass
      radius={16}
      aberration={4}
      dim={0.05}
      frost={0.025}
      containerClass="playle-empty glass-surface"
      class="discover-glass-content"
    >
      <div class="playle-empty-icon">◇</div>

      <h3 class="playle-empty-title">
        {t("discover.noFeatured", $language)}
      </h3>
    </LiquidGlass>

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
 
</style>
