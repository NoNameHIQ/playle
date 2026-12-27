
<script lang="ts">
  import { page } from "$app/stores";
  import { onMount } from "svelte";
  import {
    getGameDetails,
    getAchievements,
    getLibrary,
    getConfig,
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
        const config = await getConfig();

        const hasCredentials =
          !!config.steam_api_key?.trim() &&
          !!config.steam_id64?.trim();

        if (hasCredentials) {
          // Credentials are configured.
        }
      } catch {}

      try {
        const library: OwnedGame[] = await getLibrary();

        owned = library.some(
          (game) => game.app_id === appId
        );

        installed = library.some(
          (game) =>
            game.app_id === appId &&
            game.installed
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
    } catch {
      // Keep the current wishlist state if the operation fails.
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

  function viewOnSteam() {
    window.location.href =
      `https://store.steampowered.com/app/${appId}/`;
  }
</script>

<div class="game-page">
  <button class="back" onclick={() => history.back()}>
    ← {t("game.back", $language)}
  </button>

  {#if loading}
    <div class="loading">
      {t("game.loading", $language)}
    </div>
  {:else if error}
    <div class="error">{error}</div>
  {:else if details}
    <div
      class="hero"
      style="background-image: url('{details.header_image}')"
    >
      <div class="hero-overlay">
        <h1>{details.name}</h1>

        <div class="hero-meta">
          {#if details.price}
            <span class="price">{details.price}</span>
          {/if}

          {#if details.discount_percent && details.discount_percent > 0}
            <span class="discount">
              -{details.discount_percent}%
            </span>
          {/if}

          {#if details.metacritic_score}
            <span class="score">
              Metacritic: {details.metacritic_score}
            </span>
          {/if}
        </div>

        <div class="actions">
          {#if checkingInstall}
            <button class="play-btn" disabled>
              {t("game.checking", $language)}
            </button>
          {:else if installed}
            <button class="play-btn" onclick={play}>
              ▶ {t("game.play", $language)}
            </button>
          {:else if owned}
            <button class="play-btn" onclick={play}>
              ⬇ {t("game.install", $language)}
            </button>
          {:else}
            <button class="play-btn" onclick={viewOnSteam}>
              🛒 {t("game.buy", $language)}
            </button>
          {/if}

          <button
            class="wishlist-btn"
            onclick={toggleWishlist}
            disabled={wishlistBusy}
          >
            {inWishlist
              ? `♥ ${t("game.inWishlist", $language)}`
              : `♡ ${t("game.addWishlist", $language)}`}
          </button>
        </div>
      </div>
    </div>

    <div class="body">
      {#if details.short_description}
        <section>
          <h2>{t("game.about", $language)}</h2>
          <p class="desc">
            {details.short_description}
          </p>
        </section>
      {/if}

      <div class="details-grid">
        {#if details.genres.length > 0}
          <div class="detail-item">
            <span class="label">
              {t("game.genres", $language)}
            </span>
            <span class="value">
              {details.genres.join(", ")}
            </span>
          </div>
        {/if}

        {#if details.developers.length > 0}
          <div class="detail-item">
            <span class="label">
              {t("game.developer", $language)}
            </span>
            <span class="value">
              {details.developers.join(", ")}
            </span>
          </div>
        {/if}

        {#if details.publishers.length > 0}
          <div class="detail-item">
            <span class="label">
              {t("game.publisher", $language)}
            </span>
            <span class="value">
              {details.publishers.join(", ")}
            </span>
          </div>
        {/if}

        {#if details.release_date}
          <div class="detail-item">
            <span class="label">
              {t("game.releaseDate", $language)}
            </span>
            <span class="value">
              {details.release_date}
            </span>
          </div>
        {/if}

        {#if details.recommendations_total}
          <div class="detail-item">
            <span class="label">
              {t("game.recommendations", $language)}
            </span>
            <span class="value">
              {details.recommendations_total.toLocaleString()}
            </span>
          </div>
        {/if}
      </div>

     {#if owned}
        <section>
          <h2>{t("game.achievements", $language)}</h2>

          {#if achievements}
            <div class="achievements-header">
              <div class="ach-bar">
                <div
                  class="ach-fill"
                  style="width: {achievements.percentage}%"
                ></div>
              </div>

              <span class="ach-count">
                {achievements.achieved} /
                {achievements.total}
                ({achievements.percentage.toFixed(1)}%)
              </span>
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
    </div>
  {/if}
</div>

<style>
  .game-page {
    max-width: 1000px;
  }

  .back {
    background: none;
    border: none;
    color: var(--text-secondary);
    font-size: 14px;
    cursor: pointer;
    padding: 0 0 16px;
    display: inline-block;
    transition: color 0.15s;
  }

  .back:hover {
    color: var(--text);
  }

  .hero {
    position: relative;
    border-radius: 16px;
    overflow: hidden;
    min-height: 300px;
    background-size: cover;
    background-position: center;
    margin-bottom: 24px;
  }

  .hero-overlay {
    position: absolute;
    inset: 0;
    background: linear-gradient(
      to top,
      rgba(15, 15, 19, 0.95) 0%,
      rgba(15, 15, 19, 0.4) 60%,
      rgba(15, 15, 19, 0.2) 100%
    );
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    padding: 32px;
  }

  .hero h1 {
    font-size: 36px;
    font-weight: 800;
    margin: 0 0 12px;
    color: #fff;
    text-shadow: 0 2px 8px rgba(0, 0, 0, 0.5);
  }

  .hero-meta {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 20px;
    flex-wrap: wrap;
  }

  .price {
    font-size: 18px;
    font-weight: 700;
    color: var(--accent-text);
  }

  .discount {
    background: #4caf50;
    color: #fff;
    font-size: 13px;
    font-weight: 700;
    padding: 3px 8px;
    border-radius: 4px;
  }

  .score {
    font-size: 13px;
    color: rgba(255, 255, 255, 0.75);
  }

  .actions {
    display: flex;
    gap: 12px;
    flex-wrap: wrap;
  }

  .play-btn {
    padding: 12px 28px;
    border-radius: 8px;
    border: none;
    background: var(--accent);
    color: #fff;
    font-size: 15px;
    font-weight: 700;
    cursor: pointer;
    transition: background 0.15s;
  }

  .play-btn:hover:not(:disabled) {
    background: var(--accent-hover);
  }

  .play-btn:disabled {
    opacity: 0.6;
    cursor: wait;
  }

  .wishlist-btn {
    padding: 12px 20px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.05);
    color: #fff;
    font-size: 15px;
    font-weight: 600;
    cursor: pointer;
    transition: all 0.15s;
  }

  .wishlist-btn:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.1);
    border-color: var(--accent);
  }

  .wishlist-btn:disabled {
    opacity: 0.6;
    cursor: not-allowed;
  }

  .body {
    display: flex;
    flex-direction: column;
    gap: 32px;
  }

  section h2 {
    font-size: 18px;
    font-weight: 600;
    color: var(--text);
    margin: 0 0 12px;
  }

  .desc {
    color: var(--text-secondary);
    font-size: 15px;
    line-height: 1.7;
    margin: 0;
  }

  .details-grid {
    display: grid;
    grid-template-columns: repeat(
      auto-fill,
      minmax(200px, 1fr)
    );
    gap: 16px;
    background: var(--card-bg);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 20px;
  }

  .detail-item {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .label {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    color: var(--text-secondary);
  }

  .value {
    font-size: 14px;
    color: var(--text);
    font-weight: 500;
  }

  .achievements-header {
    display: flex;
    align-items: center;
    gap: 16px;
    margin-bottom: 20px;
  }

  .ach-bar {
    flex: 1;
    height: 8px;
    background: var(--border);
    border-radius: 4px;
    overflow: hidden;
  }

  .ach-fill {
    height: 100%;
    background: linear-gradient(
      90deg,
      var(--accent),
      var(--accent-text)
    );
    border-radius: 4px;
    transition: width 0.3s;
  }

  .ach-count {
    font-size: 13px;
    color: var(--accent-text);
    font-weight: 600;
    white-space: nowrap;
  }

  .ach-grid {
    display: grid;
    grid-template-columns: repeat(
      auto-fill,
      minmax(280px, 1fr)
    );
    gap: 12px;
  }

  .ach-item {
    display: flex;
    gap: 12px;
    background: var(--card-bg);
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 12px;
    opacity: 0.6;
    transition:
      opacity 0.15s,
      border-color 0.15s,
      background 0.15s;
  }

  .ach-item.unlocked {
    opacity: 1;
    border-color: var(--accent);
    background: var(--accent-soft);
  }

  .ach-icon {
    width: 40px;
    height: 40px;
    border-radius: 8px;
    background: var(--hover-bg);
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 20px;
    flex-shrink: 0;
    overflow: hidden;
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
    font-size: 13px;
    font-weight: 600;
    color: var(--text);
    margin-bottom: 2px;
  }

  .ach-desc {
    font-size: 12px;
    color: var(--text-secondary);
    line-height: 1.4;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .no-ach {
    color: var(--text-secondary);
    font-size: 14px;
  }

  .loading,
  .error {
    text-align: center;
    padding: 80px 20px;
    color: var(--text-secondary);
    font-size: 16px;
  }

  .error {
    color: #ef4444;
  }

  @media (max-width: 600px) {
    .hero {
      min-height: 260px;
    }

    .hero-overlay {
      padding: 20px;
    }

    .hero h1 {
      font-size: 28px;
    }

    .achievements-header {
      align-items: flex-start;
      flex-direction: column;
    }

    .ach-bar {
      width: 100%;
    }
  }
</style>
