<script lang="ts">
  import { page } from "$app/stores";
  import { onMount } from "svelte";
  import {
    getGameDetails,
    getAchievements,
    getLibrary,
    launchGame,
    addToWishlist,
    removeFromWishlist,
    isInWishlist,
    type GameDetails,
    type AchievementStats,
    type OwnedGame,
  } from "$lib/api";
  import { setWishlistState, language } from "$lib/store";
  import { t } from "$lib/i18n";
  import { openSteamBrowser } from "$lib/steamBrowser";
  import "$lib/styles/game.css";

  const appId = $derived(Number($page.params.id));

  let details = $state<GameDetails | null>(null);
  let achievements = $state<AchievementStats | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let inWishlist = $state(false);
  let wishlistBusy = $state(false);

  let installed = $state(false);
  let checkingInstall = $state(true);
  let owned = $state(false);

  onMount(() => {
    async function loadGame() {
      try {
        details = await getGameDetails(appId);
        inWishlist = await isInWishlist(appId);

        try {
          achievements = await getAchievements(appId);
        } catch {
          achievements = null;
        }

        try {
          const library: OwnedGame[] = await getLibrary();

          owned = library.some((game) => game.app_id === appId);
          installed = library.some(
            (game) => game.app_id === appId && game.installed
          );
        } catch {
          installed = false;
          owned = false;
        }
      } catch (e) {
        error =
          e instanceof Error
            ? e.message
            : typeof e === "string"
              ? e
              : t("game.loadError", $language);
      } finally {
        checkingInstall = false;
        loading = false;
      }
    }

    loadGame();
  });

  async function toggleWishlist() {
    if (!details || wishlistBusy) return;

    wishlistBusy = true;

    try {
      if (inWishlist) {
        const list = await removeFromWishlist(appId);
        setWishlistState(list);
        inWishlist = false;
      } else {
        const summary = {
          app_id: details.app_id,
          name: details.name,
          header_image: details.header_image,
          price: details.price,
          discount_percent: details.discount_percent,
          metacritic_score: details.metacritic_score,
        };

        const list = await addToWishlist(summary);
        setWishlistState(list);
        inWishlist = true;
      }
    } catch (e) {
      console.error("Wishlist update failed:", e);
    } finally {
      wishlistBusy = false;
    }
  }

  async function play() {
    try {
      await launchGame(appId);
    } catch {
      error = t("game.launchError", $language);
    }
  }

  async function viewOnSteam() {
    try {
      await openSteamBrowser(
        `https://store.steampowered.com/app/${appId}/`
      );
    } catch (e) {
      console.error("Failed to open Steam Store:", e);
    }
  }

  function goBack() {
    if (history.length > 1) {
      history.back();
    } else {
      window.location.href = "/";
    }
  }

  const achievementPercentage = $derived(
    Math.max(0, Math.min(100, achievements?.percentage ?? 0))
  );
</script>

<svelte:head>
  <title>
    {details ? `${details.name} — PLAYLE` : "PLAYLE"}
  </title>
</svelte:head>

<div class="game-page">
  <div class="topbar">
    <button class="back-btn" onclick={goBack}>
      <span class="back-icon">←</span>
      <span>{t("game.back", $language)}</span>
    </button>

    {#if details}
      <span class="app-id">
        {t("game.appId", $language)} · {appId}
      </span>
    {/if}
  </div>

  {#if loading}
    <div class="loading-state">
      <div class="loader"></div>
      <span>{t("game.loading", $language)}</span>
    </div>

  {:else if error}
    <div class="error-state">
      <div class="error-icon">!</div>
      <h2>{t("game.loadError", $language)}</h2>
      <p>{error}</p>
      <button class="back-btn" onclick={goBack}>
        ← {t("game.back", $language)}
      </button>
    </div>

  {:else if details}
    <section class="hero">
      <img
        class="hero-image"
        src={details.header_image}
        alt={details.name}
      />

      <div class="hero-shade"></div>

      <div class="hero-content">
        <div class="hero-badges">
          {#if owned}
            <span class="status-badge owned">
              <span class="status-dot"></span>
              {t("game.owned", $language)}
            </span>
          {/if}

          {#if installed}
            <span class="status-badge installed">
              {t("game.installed", $language)}
            </span>
          {/if}
        </div>

        <div class="hero-bottom">
          <div class="hero-heading">
            <span class="hero-eyebrow">PLAYLE / GAME DETAILS</span>
            <h1>{details.name}</h1>

            <div class="hero-meta">
              {#if details.price}
                <span class="price">{details.price}</span>
              {:else}
                <span class="price free">—</span>
              {/if}

              {#if details.discount_percent && details.discount_percent > 0}
                <span class="discount">
                  -{details.discount_percent}%
                </span>
              {/if}

              {#if details.metacritic_score}
                <span class="score">
                  <span class="score-icon">◆</span>
                  {details.metacritic_score}
                  <span class="score-label">Metacritic</span>
                </span>
              {/if}
            </div>
          </div>

          <div class="hero-actions">
            {#if checkingInstall}
              <button class="primary-btn" disabled>
                <span class="btn-icon">↻</span>
                {t("game.checking", $language)}
              </button>
            {:else if installed}
              <button class="primary-btn" onclick={play}>
                <span class="btn-icon">▶</span>
                {t("game.play", $language)}
              </button>
            {:else if owned}
              <button class="primary-btn" onclick={play}>
                <span class="btn-icon">↓</span>
                {t("game.install", $language)}
              </button>
            {:else}
              <button class="primary-btn" onclick={viewOnSteam}>
                <span class="btn-icon">↗</span>
                {t("game.buy", $language)}
              </button>
            {/if}

            <button
              class={{
                "wishlist-btn": true,
                active: inWishlist
              }}
              onclick={toggleWishlist}
              disabled={wishlistBusy}
              title={inWishlist
                ? t("game.inWishlist", $language)
                : t("game.addWishlist", $language)}
            >
              <span class="heart">
                {inWishlist ? "♥" : "♡"}
              </span>

              {inWishlist
                ? t("game.inWishlist", $language)
                : t("game.addWishlist", $language)}
            </button>
          </div>
        </div>
      </div>
    </section>

    <div class="content">
      {#if details.short_description}
        <section class="about-section">
          <div class="section-heading">
            <span class="section-mark"></span>
            <h2>{t("game.about", $language)}</h2>
          </div>

          <p class="description">
            {details.short_description}
          </p>
        </section>
      {/if}

      <section class="info-section">
        <div class="section-heading">
          <span class="section-mark"></span>
          <h2>{t("game.infolabel", $language)}</h2>
        </div>

        <div class="details-grid">
          {#if details.genres.length > 0}
            <div class="detail-card">
              <span class="detail-icon">◈</span>
              <div class="detail-content">
                <span class="detail-label">
                  {t("game.genres", $language)}
                </span>
                <span class="detail-value">
                  {details.genres.join(", ")}
                </span>
              </div>
            </div>
          {/if}

          {#if details.developers.length > 0}
            <div class="detail-card">
              <span class="detail-icon">⌘</span>
              <div class="detail-content">
                <span class="detail-label">
                  {t("game.developer", $language)}
                </span>
                <span class="detail-value">
                  {details.developers.join(", ")}
                </span>
              </div>
            </div>
          {/if}

          {#if details.publishers.length > 0}
            <div class="detail-card">
              <span class="detail-icon">▤</span>
              <div class="detail-content">
                <span class="detail-label">
                  {t("game.publisher", $language)}
                </span>
                <span class="detail-value">
                  {details.publishers.join(", ")}
                </span>
              </div>
            </div>
          {/if}

          {#if details.release_date}
            <div class="detail-card">
              <span class="detail-icon">◷</span>
              <div class="detail-content">
                <span class="detail-label">
                  {t("game.releaseDate", $language)}
                </span>
                <span class="detail-value">
                  {details.release_date}
                </span>
              </div>
            </div>
          {/if}

          {#if details.recommendations_total}
            <div class="detail-card">
              <span class="detail-icon">♡</span>
              <div class="detail-content">
                <span class="detail-label">
                  {t("game.recommendations", $language)}
                </span>
                <span class="detail-value">
                  {details.recommendations_total.toLocaleString()}
                </span>
              </div>
            </div>
          {/if}
        </div>
      </section>

      {#if owned}
        <section class="achievements-section">
          <div class="section-heading">
            <span class="section-mark"></span>
            <h2>{t("game.achievements", $language)}</h2>
          </div>

          {#if achievements && achievements.total > 0 && achievements.achievements.length > 0}
            <div class="achievement-overview">
              <div class="achievement-summary">
                <div>
                  <span class="achievement-number">
                    {achievements.achieved}
                    <span>/ {achievements.total}</span>
                  </span>
                  <span class="achievement-caption">
                    {t("game.achievementProgress", $language)}
                  </span>
                </div>

                <span class="achievement-percent">
                  {achievementPercentage.toFixed(1)}%
                </span>
              </div>

              <div class="ach-bar">
                <div
                  class="ach-fill"
                  style={`width: ${achievementPercentage}%`}
                ></div>
              </div>
            </div>

            <div class="ach-grid">
              {#each achievements.achievements as ach (ach.name)}
                <div
                  class={{
                    "ach-item": true,
                    unlocked: ach.achieved
                  }}
                  title={ach.description}
                >
                  <div class="ach-icon">
                    {#if ach.achieved && ach.icon}
                      <img src={ach.icon} alt={ach.display_name} />
                    {:else if ach.icon_gray}
                      <img src={ach.icon_gray} alt={ach.display_name} />
                    {:else}
                      <span>🏆</span>
                    {/if}
                  </div>

                  <div class="ach-info">
                    <div class="ach-name">
                      {ach.display_name}
                    </div>

                    <div class="ach-desc">
                      {ach.description}
                    </div>

                    <span
                      class={{
                        "ach-status": true,
                        "unlocked-status": ach.achieved
                      }}
                    >
                      {ach.achieved
                        ? t("game.unlocked", $language)
                        : t("game.locked", $language)}
                    </span>
                  </div>
                </div>
              {/each}
            </div>
          {:else}
            <p class="no-ach">
              {t("game.achievementsHint", $language)}
            </p>
          {/if}
        </section>
      {/if}

      <div class="bottom-store">
        <div class="store-info">
          <span class="store-mark">S</span>
          <div>
            <strong>Steam Store</strong>
            <span>{t("game.steamStore", $language)}</span>
          </div>
        </div>

        <button class="store-link" onclick={viewOnSteam}>
          <span>↗</span>
          {t("game.steamStore", $language)}
        </button>
      </div>
    </div>
  {/if}
</div>