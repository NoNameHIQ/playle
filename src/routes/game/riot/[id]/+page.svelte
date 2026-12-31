<script lang="ts">
  import { page } from "$app/stores";
  import { onMount } from "svelte";
  import {
    detectRiotGames,
    launchRiotGame,
    type ExternalGame,
    } from "$lib/api";
  import { language } from "$lib/store";
  import { t } from "$lib/i18n";
  import "$lib/styles/game.css";
	import UggProfile from "$lib/components/riot/UggProfile.svelte";

  const gameId = $derived($page.params.id ?? "");

  let game = $state<ExternalGame | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let launching = $state(false);




    onMount(() => {
        loadGame();
    });

  async function loadGame() {
    loading = true;
    error = null;

    try {
      const games = await detectRiotGames();

      game = games.find((item) => item.id === gameId) ?? null;

      if (!game) {
        error = "This Riot game was not found or is no longer installed.";
      }
    } catch (e) {
      error =
        e instanceof Error
          ? e.message
          : typeof e === "string"
            ? e
            : "Failed to load Riot game.";
    } finally {
      loading = false;
    }
  }

  async function play() {
    if (!game || launching || !game.installed) return;

    launching = true;
    error = null;

    try {
      await launchRiotGame(game.id);
    } catch (e) {
      error =
        e instanceof Error
          ? e.message
          : typeof e === "string"
            ? e
            : "Failed to launch Riot game.";
    } finally {
      launching = false;
    }
  }

  function goBack() {
    if (history.length > 1) {
      history.back();
    } else {
      window.location.href = "/";
    }
  }

  const heroImage = $derived(
    game?.background || game?.banner || null
  );

</script>

<svelte:head>
  <title>
    {game ? `${game.name} — PLAYLE` : "PLAYLE"}
  </title>
</svelte:head>

<div class="game-page riot-game-page">
  <div class="topbar">
    <button class="back-btn" onclick={goBack}>
      <span class="back-icon">←</span>
      <span>{t("game.back", $language)}</span>
    </button>

    {#if game}
      <span class="app-id">
        RIOT GAMES · {game.id}
      </span>
    {/if}
  </div>

  {#if loading}
    <div class="loading-state">
      <div class="loader"></div>
      <span>{t("game.loading", $language)}</span>
    </div>

  {:else if error && !game}
    <div class="error-state">
      <div class="error-icon">!</div>
      <h2>Riot Game Unavailable</h2>
      <p>{error}</p>

      <button class="back-btn" onclick={goBack}>
        ← {t("game.back", $language)}
      </button>
    </div>

  {:else if game}
    <section class="hero riot-hero">
      {#if heroImage}
        <img
          class="hero-image"
          src={heroImage}
          alt={game.name}
        />
      {:else}
        <div class="riot-hero-placeholder"></div>
      {/if}

      <div class="hero-shade"></div>

      <div class="hero-content">
        <div class="hero-badges">
          <span class="status-badge owned">
            <span class="status-dot"></span>
            RIOT GAMES
          </span>

          {#if game.installed}
            <span class="status-badge installed">
              {t("game.installed", $language)}
            </span>
          {/if}
        </div>

        <div class="hero-bottom">
          <div class="hero-heading">
            {#if game.logo}
              <img
                class="riot-game-logo"
                src={game.logo}
                alt={`${game.name} logo`}
              />
            {/if}

            <span class="hero-eyebrow">
              PLAYLE / RIOT GAMES
            </span>

            <h1>{game.name}</h1>

            <div class="hero-meta">
              <span class="price free">Free to Play</span>
              <span class="score">
                <span class="score-icon">◆</span>
                Riot Client
              </span>
            </div>
          </div>

          <div class="hero-actions">
            {#if game.installed}
              <button
                class="primary-btn"
                onclick={play}
                disabled={launching}
              >
                <span class="btn-icon">
                  {launching ? "↻" : "▶"}
                </span>

                {launching
                  ? "LAUNCHING..."
                  : t("game.playRiot", $language)}
              </button>
            {:else}
              <button class="primary-btn" disabled>
                <span class="btn-icon">↓</span>
                NOT INSTALLED
              </button>
            {/if}
          </div>
        </div>
      </div>
    </section>

    <div class="content">
      {#if error}
        <div class="riot-error">
          <span>!</span>
          {error}
        </div>
      {/if}

      {#if game?.id === "riot-league-of-legends"}
        <UggProfile/>
      {/if}

      <section class="about-section">
        <div class="section-heading">
          <span class="section-mark"></span>
          <h2>{t("game.about", $language)}</h2>
        </div>

        <p class="description">
          {game.name} is installed and managed through Riot Client.
          Launch the game directly from PLAYLE.
        </p>
      </section>

      <section class="info-section">
        <div class="section-heading">
          <span class="section-mark"></span>
          <h2>{t("game.infolabel", $language)}</h2>
        </div>

        <div class="details-grid">
          <div class="detail-card">
            <span class="detail-icon">◈</span>
            <div class="detail-content">
              <span class="detail-label">Platform</span>
              <span class="detail-value">Riot Games</span>
            </div>
          </div>

          <div class="detail-card">
            <span class="detail-icon">✓</span>
            <div class="detail-content">
              <span class="detail-label">Installation</span>
              <span class="detail-value">
                {game.installed ? "Installed" : "Not installed"}
              </span>
            </div>
          </div>

          <div class="detail-card">
            <span class="detail-icon">▤</span>
            <div class="detail-content">
              <span class="detail-label">Install Location</span>
              <span class="detail-value riot-path">
                {game.installPath}
              </span>
            </div>
          </div>

          <div class="detail-card">
            <span class="detail-icon">⌘</span>
            <div class="detail-content">
              <span class="detail-label">Executable</span>
              <span class="detail-value riot-path">
                {game.executablePath}
              </span>
            </div>
          </div>
        </div>
      </section>

      <div class="bottom-store riot-client-info">
        <div class="store-info">
          <span class="store-mark">R</span>
          <div>
            <strong>Riot Client</strong>
            <span>Game launcher and updates</span>
          </div>
        </div>

        <span class="riot-client-status">
          <span class="status-dot"></span>
          {game.installed ? "Ready to launch" : "Not installed"}
        </span>
      </div>
    </div>
  {/if}
</div>

<style>
  .riot-game-page .riot-hero-placeholder {
    position: absolute;
    inset: 0;
    background:
      radial-gradient(
        ellipse at 70% 30%,
        color-mix(in srgb, var(--accent) 25%, transparent),
        transparent 60%
      ),
      linear-gradient(135deg, #171923, #08090d);
  }

  .riot-game-page .riot-game-logo {
    display: block;
    max-width: 220px;
    max-height: 90px;
    object-fit: contain;
    object-position: left center;
    margin-bottom: 18px;
  }

  .riot-game-page .riot-path {
    overflow-wrap: anywhere;
    word-break: break-word;
  }

  .riot-game-page .riot-error {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 14px 18px;
    margin-bottom: 24px;
    border-radius: 12px;
    background: color-mix(in srgb, #e05252 10%, transparent);
    color: #e58b8b;
    font-size: 13px;
  }

  .riot-game-page .riot-client-status {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--text-secondary);
    font-size: 12px;
  }

  .riot-game-page .riot-client-status .status-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: #54c98b;
    box-shadow: 0 0 8px #54c98b66;
  }
</style>
