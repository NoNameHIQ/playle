<script lang="ts">
  import { page } from "$app/stores";
  import { onMount } from "svelte";
  import {
    detectEpicGames,
    launchEpicGame,
    type ExternalGame
  } from "$lib/api";
  import { language } from "$lib/store";
  import { t } from "$lib/i18n";
  import "$lib/styles/game.css";
  import FortnitePanel from "$lib/components/fortnite/FortnitePanel.svelte";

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
      const games = await detectEpicGames();

      game = games.find((item) => item.id === gameId) ?? null;

      if (!game) {
        error = t("game.epicNotFound", $language);
      }
    } catch (e) {
      error =
        e instanceof Error
          ? e.message
          : typeof e === "string"
            ? e
            : t("game.epicLoadError", $language);
    } finally {
      loading = false;
    }
  }

  async function play() {
    if (!game || launching || !game.installed) return;

    launching = true;
    error = null;

    try {
      await launchEpicGame(game.id);
    } catch (e) {
      error =
        e instanceof Error
          ? e.message
          : typeof e === "string"
            ? e
            : t("game.epicLaunchError", $language);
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

<div class="game-page riot-game-page epic-game-page">
  <div class="topbar">
    <button class="back-btn" onclick={goBack}>
      <span class="back-icon">←</span>
      <span>{t("game.back", $language)}</span>
    </button>

    {#if game}
      <span class="app-id">
        EPIC GAMES · {game.id}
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
      <h2>{t("game.epicUnavailable", $language)}</h2>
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
            EPIC GAMES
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
                alt={t("game.logoAlt", $language).replace("{name}", game.name)}
              />
            {/if}

            <span class="hero-eyebrow">
              PLAYLE / EPIC GAMES
            </span>

            <h1>{game.name}</h1>

            <div class="hero-meta">
              <span class="score">
                <span class="score-icon">◆</span>
                Epic Games Launcher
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
                  ? t("game.launching", $language)
                  : t("game.playEpic", $language)}
              </button>
            {:else}
              <button class="primary-btn" disabled>
                <span class="btn-icon">↓</span>
                {t("game.notInstalledUpper", $language)}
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

      {#if game.id === "Fortnite"}
        <FortnitePanel />
      {/if}

      <section class="about-section">
        <div class="section-heading">
          <span class="section-mark"></span>
          <h2>{t("game.about", $language)}</h2>
        </div>

        <p class="description">
          {t("game.epicAbout", $language).replace("{name}", game.name)}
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
              <span class="detail-label">{t("game.platform", $language)}</span>
              <span class="detail-value">Epic Games</span>
            </div>
          </div>

          <div class="detail-card">
            <span class="detail-icon">✓</span>
            <div class="detail-content">
              <span class="detail-label">{t("game.installation", $language)}</span>
              <span class="detail-value">
                {game.installed
                  ? t("game.installed", $language)
                  : t("game.notInstalled", $language)}
              </span>
            </div>
          </div>

          <div class="detail-card">
            <span class="detail-icon">▤</span>
            <div class="detail-content">
              <span class="detail-label">{t("game.installLocation", $language)}</span>
              <span class="detail-value riot-path">
                {game.installPath}
              </span>
            </div>
          </div>

          <div class="detail-card">
            <span class="detail-icon">⌘</span>
            <div class="detail-content">
              <span class="detail-label">{t("game.executable", $language)}</span>
              <span class="detail-value riot-path">
                {game.executablePath}
              </span>
            </div>
          </div>
        </div>
      </section>

      <div class="bottom-store riot-client-info">
        <div class="store-info">
          <span class="store-mark">E</span>
          <div>
            <strong>Epic Games Launcher</strong>
            <span>{t("game.epicLauncherHint", $language)}</span>
          </div>
        </div>

        <span class="riot-client-status">
          <span class="status-dot"></span>
          {game.installed
            ? t("game.readyToLaunch", $language)
            : t("game.notInstalled", $language)}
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
