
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

  onMount(async () => {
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
    } catch (e: any) {
      error = e?.toString() ?? t("game.loadError", $language);
    } finally {
      checkingInstall = false;
      loading = false;
    }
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
              class="wishlist-btn"
              class:active={inWishlist}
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
          <h2>GAME INFORMATION</h2>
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
                  class="ach-item"
                  class:unlocked={ach.achieved}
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
                      class="ach-status"
                      class:unlocked-status={ach.achieved}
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

<style>
  .game-page {
    width: 100%;
    max-width: 1100px;
    margin: 0 auto;
    padding-bottom: 36px;
    color: var(--text);
  }

  .topbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 18px;
  }

  .back-btn {
    display: inline-flex;
    align-items: center;
    gap: 9px;
    padding: 8px 13px 8px 9px;
    border: 1px solid var(--border);
    border-radius: 9px;
    background: var(--card-bg);
    color: var(--text-secondary);
    font-size: 11px;
    font-weight: 650;
    cursor: pointer;
    transition: all 0.18s ease;
  }

  .back-btn:hover {
    border-color: var(--accent);
    background: var(--hover-bg);
    color: var(--text);
    transform: translateX(-2px);
  }

  .back-icon {
    display: grid;
    place-items: center;
    width: 23px;
    height: 23px;
    border-radius: 6px;
    background: var(--accent-soft);
    color: var(--accent-text);
    font-size: 16px;
  }

  .app-id {
    color: var(--text-secondary);
    font-family: monospace;
    font-size: 10px;
    letter-spacing: 0.6px;
  }

  .hero {
    position: relative;
    isolation: isolate;
    min-height: 390px;
    overflow: hidden;
    border: 1px solid var(--border);
    border-radius: 16px;
    background: var(--card-bg);
    margin-bottom: 34px;
  }

  .hero-image {
    position: absolute;
    z-index: -2;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: center;
  }

  .hero-shade {
    position: absolute;
    z-index: -1;
    inset: 0;
    background:
      linear-gradient(90deg, rgba(10, 10, 14, 0.94) 0%, rgba(10, 10, 14, 0.72) 45%, rgba(10, 10, 14, 0.2) 100%),
      linear-gradient(0deg, rgba(10, 10, 14, 0.92) 0%, transparent 65%);
  }

  .hero-content {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    min-height: 390px;
    padding: 27px 30px;
  }

  .hero-badges {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .status-badge {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    padding: 7px 10px;
    border: 1px solid rgba(255,255,255,0.17);
    border-radius: 6px;
    background: rgba(0,0,0,0.35);
    color: white;
    font-size: 8px;
    font-weight: 850;
    letter-spacing: 1px;
    backdrop-filter: blur(8px);
  }

  .status-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: #4ade80;
    box-shadow: 0 0 8px #4ade80;
  }

  .status-badge.installed {
    color: #86efac;
  }

  .hero-bottom {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 24px;
  }

  .hero-heading {
    min-width: 0;
  }

  .hero-eyebrow {
    display: block;
    margin-bottom: 10px;
    color: rgba(255,255,255,0.65);
    font-size: 9px;
    font-weight: 800;
    letter-spacing: 2px;
  }

  .hero h1 {
    margin: 0 0 15px;
    color: #fff;
    font-size: clamp(29px, 4vw, 43px);
    font-weight: 900;
    line-height: 1.08;
    letter-spacing: -1.5px;
    text-shadow: 0 2px 12px rgba(0,0,0,0.4);
  }

  .hero-meta {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 12px;
  }

  .price {
    color: #fff;
    font-size: 19px;
    font-weight: 850;
  }

  .price.free {
    color: rgba(255,255,255,0.6);
  }

  .discount {
    padding: 5px 8px;
    border-radius: 5px;
    background: #22c55e;
    color: #fff;
    font-size: 11px;
    font-weight: 850;
  }

  .score {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    color: white;
    font-size: 12px;
    font-weight: 800;
  }

  .score-icon {
    color: #facc15;
    font-size: 10px;
  }

  .score-label {
    color: rgba(255,255,255,0.65);
    font-size: 10px;
    font-weight: 500;
  }

  .hero-actions {
    display: flex;
    align-items: center;
    gap: 9px;
    flex-wrap: wrap;
    flex-shrink: 0;
  }

  .primary-btn,
  .wishlist-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 9px;
    min-height: 43px;
    padding: 0 17px;
    border-radius: 8px;
    font-size: 11px;
    font-weight: 800;
    cursor: pointer;
    transition: all 0.18s ease;
  }

  .primary-btn {
    border: 1px solid var(--accent);
    background: var(--accent);
    color: white;
  }

  .primary-btn:hover:not(:disabled) {
    border-color: var(--accent-hover);
    background: var(--accent-hover);
    transform: translateY(-2px);
  }

  .primary-btn:disabled {
    opacity: 0.6;
    cursor: wait;
  }

  .btn-icon {
    font-size: 14px;
  }

  .wishlist-btn {
    border: 1px solid rgba(255,255,255,0.25);
    background: rgba(0,0,0,0.35);
    color: white;
    backdrop-filter: blur(8px);
  }

  .wishlist-btn:hover:not(:disabled) {
    border-color: var(--accent);
    background: rgba(0,0,0,0.55);
  }

  .wishlist-btn.active {
    border-color: #ef444477;
    color: #fb7185;
  }

  .wishlist-btn:disabled {
    opacity: 0.5;
    cursor: wait;
  }

  .heart {
    font-size: 16px;
  }

  .content {
    display: flex;
    flex-direction: column;
    gap: 32px;
  }

  .section-heading {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 15px;
  }

  .section-heading h2 {
    margin: 0;
    color: var(--text);
    font-size: 15px;
    font-weight: 800;
    letter-spacing: -0.2px;
  }

  .section-mark {
    width: 4px;
    height: 18px;
    border-radius: 4px;
    background: var(--accent);
  }

  .description {
    max-width: 900px;
    margin: 0;
    color: var(--text-secondary);
    font-size: 13px;
    line-height: 1.8;
  }

  .details-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
    gap: 10px;
  }

  .detail-card {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    min-width: 0;
    padding: 15px;
    border: 1px solid var(--border);
    border-radius: 11px;
    background: var(--card-bg);
    transition: border-color 0.18s, background 0.18s;
  }

  .detail-card:hover {
    border-color: color-mix(in srgb, var(--accent), transparent 40%);
    background: var(--hover-bg);
  }

  .detail-icon {
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    flex-shrink: 0;
    border-radius: 8px;
    background: var(--accent-soft);
    color: var(--accent-text);
    font-size: 17px;
  }

  .detail-content {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }

  .detail-label {
    color: var(--text-secondary);
    font-size: 8px;
    font-weight: 850;
    letter-spacing: 1px;
    text-transform: uppercase;
  }

  .detail-value {
    color: var(--text);
    font-size: 11px;
    font-weight: 600;
    line-height: 1.5;
    overflow-wrap: anywhere;
  }

  .achievement-overview {
    padding: 18px;
    margin-bottom: 14px;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: var(--card-bg);
  }

  .achievement-summary {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 15px;
    margin-bottom: 15px;
  }

  .achievement-summary > div {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .achievement-number {
    color: var(--text);
    font-size: 23px;
    font-weight: 900;
  }

  .achievement-number span {
    color: var(--text-secondary);
    font-size: 14px;
    font-weight: 600;
  }

  .achievement-caption {
    color: var(--text-secondary);
    font-size: 8px;
    font-weight: 800;
    letter-spacing: 1.2px;
  }

  .achievement-percent {
    color: var(--accent-text);
    font-size: 20px;
    font-weight: 900;
  }

  .ach-bar {
    height: 7px;
    overflow: hidden;
    border-radius: 10px;
    background: var(--border);
  }

  .ach-fill {
    height: 100%;
    border-radius: inherit;
    background: linear-gradient(90deg, var(--accent), var(--accent-text));
    transition: width 0.4s ease;
  }

  .ach-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: 10px;
  }

  .ach-item {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    min-width: 0;
    padding: 13px;
    border: 1px solid var(--border);
    border-radius: 11px;
    background: var(--card-bg);
    opacity: 0.65;
    transition: all 0.18s ease;
  }

  .ach-item:hover {
    opacity: 1;
    border-color: var(--accent);
  }

  .ach-item.unlocked {
    opacity: 1;
    border-color: color-mix(in srgb, var(--accent), transparent 45%);
    background: var(--accent-soft);
  }

  .ach-icon {
    display: grid;
    place-items: center;
    width: 46px;
    height: 46px;
    flex-shrink: 0;
    overflow: hidden;
    border-radius: 9px;
    background: var(--hover-bg);
    font-size: 20px;
  }

  .ach-icon img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .ach-info {
    min-width: 0;
  }

  .ach-name {
    margin-bottom: 4px;
    color: var(--text);
    font-size: 11px;
    font-weight: 800;
  }

  .ach-desc {
    display: -webkit-box;
    overflow: hidden;
    color: var(--text-secondary);
    font-size: 10px;
    line-height: 1.5;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
  }

  .ach-status {
    display: inline-block;
    margin-top: 7px;
    color: var(--text-secondary);
    font-size: 8px;
    font-weight: 800;
    letter-spacing: 0.7px;
    text-transform: uppercase;
  }

  .ach-status.unlocked-status {
    color: var(--accent-text);
  }

  .no-ach {
    padding: 18px;
    border: 1px solid var(--border);
    border-radius: 10px;
    background: var(--card-bg);
    color: var(--text-secondary);
    font-size: 12px;
  }

  .bottom-store {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 15px;
    padding: 17px;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: var(--card-bg);
  }

  .store-info {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .store-mark {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: 10px;
    background: var(--hover-bg);
    color: var(--text);
    font-size: 19px;
    font-weight: 900;
  }

  .store-info > div {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .store-info strong {
    color: var(--text);
    font-size: 11px;
  }

  .store-info > div span {
    color: var(--text-secondary);
    font-size: 8px;
    letter-spacing: 0.7px;
  }

  .store-link {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 9px 13px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: transparent;
    color: var(--text);
    font-size: 10px;
    font-weight: 750;
    cursor: pointer;
    transition: all 0.18s;
  }

  .store-link:hover {
    border-color: var(--accent);
    background: var(--accent-soft);
    color: var(--accent-text);
  }

  .loading-state,
  .error-state {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    min-height: 320px;
    gap: 14px;
    color: var(--text-secondary);
    text-align: center;
  }

  .loader {
    width: 26px;
    height: 26px;
    border: 3px solid var(--border);
    border-top-color: var(--accent);
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
  }

  @keyframes spin {
    to { transform: rotate(360deg); }
  }

  .error-icon {
    display: grid;
    place-items: center;
    width: 48px;
    height: 48px;
    border-radius: 14px;
    background: #ef44441a;
    color: #ef4444;
    font-size: 25px;
    font-weight: 900;
  }

  .error-state h2 {
    margin: 0;
    color: var(--text);
    font-size: 17px;
  }

  .error-state p {
    max-width: 500px;
    color: #ef7777;
    font-size: 11px;
    overflow-wrap: anywhere;
  }

  @media (max-width: 760px) {
    .hero-bottom {
      align-items: flex-start;
      flex-direction: column;
    }

    .hero-actions {
      width: 100%;
    }

    .hero-content {
      padding: 22px;
    }

    .hero-shade {
      background:
        linear-gradient(0deg, rgba(10,10,14,0.97) 0%, rgba(10,10,14,0.65) 65%, rgba(10,10,14,0.3) 100%);
    }
  }

  @media (max-width: 600px) {
    .hero {
      min-height: 360px;
    }

    .hero-content {
      min-height: 360px;
    }

    .hero h1 {
      font-size: 29px;
    }

    .hero-actions {
      flex-direction: column;
      align-items: stretch;
    }

    .primary-btn,
    .wishlist-btn {
      width: 100%;
    }

    .details-grid {
      grid-template-columns: 1fr;
    }

    .ach-grid {
      grid-template-columns: 1fr;
    }

    .bottom-store {
      align-items: flex-start;
      flex-direction: column;
    }

    .store-link {
      width: 100%;
      justify-content: center;
    }
  }
</style>
