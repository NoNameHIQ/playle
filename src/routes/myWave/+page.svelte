
<script lang="ts">
  import { onMount, onDestroy, tick } from "svelte";
  import { fade } from "svelte/transition";
  import { goto } from "$app/navigation";
  import {
    getLibrary,
    getGameDetails,
    launchGame,
    formatPlaytime,
    getConfig,
    type GameDetails,
    type OwnedGame
  } from "$lib/api";

  import { language } from "$lib/store";
  import { t } from "$lib/i18n";

  type Pick = {
    game: GameDetails;
    owned: OwnedGame;
    matches: string[];
    score: number;
  };

  type Mode = "installed" | "overall";
  type CardPhase = "idle" | "exit" | "enter";

  let cardPhase = $state<CardPhase>("idle");
  let picks = $state<Pick[]>([]);
  let index = $state(0);
  let loading = $state(true);
  let message = $state("");
  let mode = $state<Mode>("installed");
  let hasCredentials = $state(false);
  let shownIds = $state<number[]>([]);
  let loadingMessageIndex = $state(0);

  let current = $derived(picks[index]);
  let loadingTimer: ReturnType<typeof setInterval> | undefined;

  const loadingMessages = $derived(
    $language === "ru"
      ? [
          "Анализируем твою библиотеку",
          "Изучаем игровые предпочтения",
          "Подбираем подходящие игры",
          "Формируем персональную Wave"
        ]
      : [
          "Analyzing your library",
          "Learning your gaming preferences",
          "Finding games that match your taste",
          "Building your personal Wave"
        ]
  );

  const shuffle = <T,>(list: T[]): T[] => {
    const result = [...list];

    for (let i = result.length - 1; i > 0; i--) {
      const j = Math.floor(Math.random() * (i + 1));
      [result[i], result[j]] = [result[j], result[i]];
    }

    return result;
  };

  const details = (id: number) =>
    getGameDetails(id).catch(() => null);

  const wait = (ms: number) =>
    new Promise<void>((resolve) => setTimeout(resolve, ms));

  function startLoadingAnimation() {
    loadingMessageIndex = 0;
    stopLoadingAnimation();

    loadingTimer = setInterval(() => {
      loadingMessageIndex =
        (loadingMessageIndex + 1) % loadingMessages.length;
    }, 2600);
  }

  function stopLoadingAnimation() {
    if (loadingTimer) {
      clearInterval(loadingTimer);
      loadingTimer = undefined;
    }
  }

  async function checkCredentials() {
    try {
      const config = await getConfig();
      hasCredentials = !!config.steam_id64?.trim();
    } catch {
      hasCredentials = false;
    }
  }

  async function changeMode(newMode: Mode) {
    if (newMode === "overall" && !hasCredentials) return;
    if (mode === newMode || loading) return;

    mode = newMode;
    await load();
  }

  async function load() {
    loading = true;
    cardPhase = "idle";
    startLoadingAnimation();

    message = "";
    index = 0;
    picks = [];
    shownIds = [];

    try {
      await checkCredentials();

      if (mode === "overall" && !hasCredentials) {
        mode = "installed";
      }

      const library = await getLibrary();

      const source =
        mode === "installed"
          ? library.filter((game) => game.installed)
          : library;

      if (source.length === 0) {
        message =
          mode === "installed"
            ? t("wave.noInstalled", $language)
            : t("wave.noLibrary", $language);

        return;
      }

      const weights = new Map<string, number>();

      const favourites = source
        .filter((game) => game.playtime_minutes > 0)
        .sort(
          (a, b) =>
            b.playtime_minutes - a.playtime_minutes
        )
        .slice(0, 5);

      for (const favourite of favourites) {
        const gameDetails = await details(favourite.app_id);

        for (const genre of gameDetails?.genres ?? []) {
          weights.set(
            genre,
            (weights.get(genre) ?? 0) +
              favourite.playtime_minutes
          );
        }
      }

      const candidates = shuffle(source).slice(0, 30);
      const found: Pick[] = [];

      for (const candidate of candidates) {
        const game = await details(candidate.app_id);

        if (!game) continue;

        const matches = game.genres.filter((genre) =>
          weights.has(genre)
        );

        const score = matches.reduce(
          (sum, genre) =>
            sum + (weights.get(genre) ?? 0),
          0
        );

        found.push({
          game,
          owned: candidate,
          matches,
          score
        });
      }

      picks = shuffle(found)
        .map((pick) => {
          const playtime = pick.owned.playtime_minutes;

          const discoveryBonus =
            1 / Math.sqrt(1 + playtime / 60);

          const genreScore = Math.log1p(pick.score);

          const priority =
            genreScore * 0.65 +
            discoveryBonus * 0.35 +
            Math.random() * 0.5;

          return { ...pick, priority };
        })
        .sort((a, b) => b.priority - a.priority)
        .map(({ priority, ...pick }) => pick);

      if (picks.length === 0) {
        message = t("wave.empty", $language);
        return;
      }

      shownIds = [picks[0].game.app_id];
    } catch (error) {
      picks = [];
      message = String(error);
    } finally {
      stopLoadingAnimation();
      loading = false;
    }
  }

  function next() {
    if (picks.length === 0) return;

    const nextIndex = picks.findIndex(
      (pick) => !shownIds.includes(pick.game.app_id)
    );

    if (nextIndex === -1) {
      message = t("wave.allShown", $language);
      return;
    }

    index = nextIndex;
    shownIds = [...shownIds, picks[nextIndex].game.app_id];
    message = "";
  }
  
  async function run(
    action: () => Promise<unknown>,
    done: string
  ) {
    try {
      await action();
      message = done;
    } catch (error) {
      message = String(error);
    }
  }

  onMount(async () => {
    await load();
  });

  onDestroy(() => {
    stopLoadingAnimation();
  });
</script>

<div class="wave">
  <div class="header">
    <div>
      <h1>{t("wave.title", $language)}</h1>
      <p class="subtitle">{t("wave.subtitle", $language)}</p>
    </div>

    <div class="mode-switch">
      <button
        class:active={mode === "installed"}
        onclick={() => changeMode("installed")}
        disabled={loading}
      >
        {t("wave.installed", $language)}
      </button>

      <button
        class:active={mode === "overall"}
        class:locked={!hasCredentials}
        onclick={() => changeMode("overall")}
        disabled={!hasCredentials || loading}
        title={
          hasCredentials
            ? t("wave.overallTooltip", $language)
            : t("wave.credentialsTooltip", $language)
        }
      >
        {t("wave.overall", $language)}
        {#if !hasCredentials}
          <span class="lock">🔒</span>
        {/if}
      </button>
    </div>
  </div>

  {#if !hasCredentials}
    <div class="notice glass-surface">
      <span class="notice-icon">🔒</span>
      <div>
        <strong>{t("wave.lockedTitle", $language)}</strong>
        <p>{t("wave.lockedDescription", $language)}</p>
      </div>
    </div>
  {/if}

  {#if loading}
    <article class="loading-card glass-surface">
      <div class="loading-image">
        <div class="loading-image-glow"></div>
        <div class="loading-image-orb"></div>

        <div class="loading-image-content">
          <div class="loading-wave-icon">
            <span></span><span></span><span></span>
            <span></span><span></span>
          </div>
          <span class="loading-image-label">PLAYLE / WAVE</span>
        </div>

        <div class="loading-image-bottom">
          <span class="glass-pill">DISCOVER</span>
          <span class="glass-pill">YOUR NEXT GAME</span>
        </div>
      </div>

      <div class="loading-body">
        <div class="loading-heading">
          <div class="skeleton skeleton-eyebrow"></div>
          <div class="skeleton skeleton-title"></div>
        </div>

        <div class="loading-status">
          <span class="loading-indicator"></span>
          <p>{loadingMessages[loadingMessageIndex]}</p>
        </div>

        <div class="loading-description">
          <div class="skeleton skeleton-description"></div>
          <div class="skeleton skeleton-description"></div>
          <div class="skeleton skeleton-description short"></div>
        </div>

        <div class="loading-footer">
          <div class="skeleton skeleton-button primary"></div>
          <div class="skeleton skeleton-button"></div>
          <div class="skeleton skeleton-button"></div>
        </div>
      </div>
    </article>

  {:else if !current}
    <div class="empty-state glass-surface" in:fade={{ duration: 300 }}>
      <div class="empty-icon">✦</div>
      <p class="muted">{message || t("wave.empty", $language)}</p>
      <button onclick={load}>{t("wave.tryAgain", $language)}</button>
    </div>

  {:else}
    <article
      class="game-card glass-surface"
      class:phase-exit={cardPhase === "exit"}
      class:phase-enter={cardPhase === "enter"}
    >
      <div class="image-wrap">
        {#if current.game.header_image}
          <img
            src={current.game.header_image}
            alt={current.game.name}
            class="game-image"
          />
        {:else}
          <div class="image-placeholder">🎮</div>
        {/if}

        <div class="image-overlay"></div>

        <div class="image-top">
          <span class="wave-label glass-pill">
            <span class="wave-label-dot"></span>
            PLAYLE WAVE
          </span>

          {#if current.owned.installed}
            <span class="installed-badge glass-pill">
              <span class="installed-dot"></span>
              {t("wave.installedBadge", $language)}
            </span>
          {/if}
        </div>

        <div class="image-bottom">
          <span class="image-caption">
            {t("wave.title", $language)}
          </span>

          <span class="image-index glass-pill">
            {String(index + 1).padStart(2, "0")}
            <span>/</span>
            {String(picks.length).padStart(2, "0")}
          </span>
        </div>
      </div>

      <div class="body">
        <div class="game-info">
          <div class="game-heading">
            <span class="eyebrow">
              {#if current.matches.length}
                {t("wave.youPlay", $language)}
              {:else}
                {t("wave.played", $language)}
              {/if}
            </span>

            <h2 title={current.game.name}>{current.game.name}</h2>
          </div>

          <div class="game-meta">
            <span class="meta-item glass-chip">
              <span class="meta-icon">◷</span>
              {formatPlaytime(current.owned.playtime_minutes)}
            </span>

            {#each current.matches.slice(0, 3) as genre}
              <span class="genre-tag glass-chip">{genre}</span>
            {/each}
          </div>

          <p class="description muted">
            {new DOMParser()
              .parseFromString(
                current.game.short_description ?? "",
                "text/html"
              )
              .body.textContent?.trim() || ""}
          </p>
        </div>

        <div class="card-footer">
          <div class="actions">
            <button
              class="play-button"
              onclick={() =>
                run(
                  () => launchGame(current.game.app_id),
                  t("wave.launching", $language)
                )
              }
              disabled={cardPhase !== "idle"}
            >
              <span class="play-icon">▶</span>
              {t("wave.play", $language)}
            </button>

            <button
              class="secondary"
              onclick={() => goto(`/game/${current.game.app_id}`)}
              disabled={cardPhase !== "idle"}
            >
              {t("wave.details", $language)}
            </button>

            <button
              class="next-button"
              onclick={next}
              disabled={
                shownIds.length >= picks.length ||
                cardPhase !== "idle"
              }
            >
              <span>{t("wave.next", $language)}</span>
              <span class="next-arrow">→</span>
            </button>
          </div>

          {#if message}
            <p class="message muted">{message}</p>

            {#if shownIds.length >= picks.length}
              <button class="try-again" onclick={load}>
                {t("wave.tryAgain", $language)}
              </button>
            {/if}
          {/if}
        </div>
      </div>
    </article>
  {/if}
</div>

<style>

/* =========================================
   PLAYLE WAVE — LIQUID GLASS
========================================= */

.wave {
  --glass-border: rgba(255, 255, 255, 0.13);
  --glass-highlight: rgba(255, 255, 255, 0.11);
  --glass-bg: rgba(255, 255, 255, 0.045);
  --glass-blur: 28px;

  max-width: 640px;
  margin: 0 auto;
  color: var(--text);
}

/* =========================================
   HEADER
========================================= */

.header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 16px;
  margin-bottom: 24px;
}

h1 {
  color: var(--text);
  font-size: 28px;
  margin: 0;
  letter-spacing: -0.7px;
  font-weight: 750;
}

.subtitle {
  color: var(--text-muted);
  font-size: 14px;
  margin: 5px 0 0;
}

.mode-switch {
  display: flex;
  gap: 4px;
  padding: 4px;
  border-radius: 12px;
  border: 1px solid var(--glass-border);
  background: rgba(255,255,255,0.045);
  backdrop-filter: blur(20px) saturate(160%);
  -webkit-backdrop-filter: blur(20px) saturate(160%);
  box-shadow:
    inset 0 1px 0 rgba(255,255,255,0.08),
    0 5px 20px rgba(0,0,0,0.08);
}

.mode-switch button {
  padding: 8px 14px;
  border: 1px solid transparent;
  border-radius: 9px;
  background: transparent;
  color: var(--text-secondary);
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
  transition:
    background 220ms ease,
    color 220ms ease,
    border-color 220ms ease,
    box-shadow 220ms ease;
}

.mode-switch button.active {
  background: color-mix(in srgb, var(--accent) 78%, transparent);
  color: #fff;
  border-color: color-mix(in srgb, var(--accent) 65%, white 15%);
  box-shadow:
    0 3px 14px color-mix(in srgb, var(--accent) 25%, transparent),
    inset 0 1px 0 rgba(255,255,255,0.18);
}

.mode-switch button:not(.active):not(:disabled):hover {
  background: rgba(255,255,255,0.07);
  color: var(--text);
}

.mode-switch button:disabled {
  cursor: not-allowed;
  opacity: 0.5;
}

.lock {
  margin-left: 4px;
  font-size: 11px;
}

/* =========================================
   GLASS SURFACES
========================================= */

.glass-surface {
  position: relative;
  background:
    linear-gradient(
      145deg,
      rgba(255,255,255,0.075),
      rgba(255,255,255,0.018) 45%,
      rgba(255,255,255,0.035)
    ),
    var(--card-bg);

  border: 1px solid var(--glass-border);

  box-shadow:
    0 22px 65px rgba(0,0,0,0.22),
    inset 0 1px 0 rgba(255,255,255,0.12),
    inset 0 -1px 0 rgba(255,255,255,0.025);

  backdrop-filter: blur(var(--glass-blur)) saturate(155%);
  -webkit-backdrop-filter: blur(var(--glass-blur)) saturate(155%);
}

.glass-pill {
  display: inline-flex;
  align-items: center;
  border: 1px solid rgba(255,255,255,0.20);
  background: rgba(15,18,24,0.38);
  color: rgba(255,255,255,0.94);

  backdrop-filter: blur(18px) saturate(170%);
  -webkit-backdrop-filter: blur(18px) saturate(170%);

  box-shadow:
    inset 0 1px 0 rgba(255,255,255,0.13),
    0 3px 12px rgba(0,0,0,0.12);
}

.glass-chip {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 6px 9px;
  border-radius: 9px;

  border: 1px solid rgba(255,255,255,0.105);
  background: rgba(255,255,255,0.055);
  color: var(--text-secondary);

  box-shadow: inset 0 1px 0 rgba(255,255,255,0.055);

  backdrop-filter: blur(14px);
  -webkit-backdrop-filter: blur(14px);
}

/* =========================================
   NOTICE
========================================= */

.notice {
  display: flex;
  align-items: flex-start;
  gap: 12px;
  padding: 14px 16px;
  margin-bottom: 20px;
  border-radius: 14px;
}

.notice-icon {
  font-size: 18px;
}

.notice strong {
  color: var(--text);
  font-size: 13px;
}

.notice p {
  color: var(--text-muted);
  font-size: 12px;
  line-height: 1.5;
  margin: 4px 0 0;
}

/* =========================================
   CARD BASE
========================================= */

.game-card,
.loading-card {
  position: relative;
  isolation: isolate;
  width: 100%;
  height: 620px;
  display: flex;
  flex-direction: column;
  box-sizing: border-box;
  border-radius: 22px;
  overflow: hidden;
}

.game-card {
  background:
    linear-gradient(
      145deg,
      rgba(255,255,255,0.075),
      rgba(255,255,255,0.018) 45%,
      rgba(255,255,255,0.035)
    ),
    var(--card-bg);

  border: 1px solid rgba(255,255,255,0.15);

  box-shadow:
    0 24px 75px rgba(0,0,0,0.26),
    inset 0 1px 0 rgba(255,255,255,0.16),
    inset 0 -1px 0 rgba(255,255,255,0.035);

  backdrop-filter: blur(28px) saturate(165%);
  -webkit-backdrop-filter: blur(28px) saturate(165%);
}

/* Glass reflection */

.game-card::before,
.loading-card::before {
  content: "";
  position: absolute;
  inset: 0;
  z-index: 5;
  pointer-events: none;
  border-radius: inherit;

  background:
    linear-gradient(
      135deg,
      rgba(255,255,255,0.12),
      transparent 22%,
      transparent 72%,
      rgba(255,255,255,0.035)
    );
}

/* =========================================
   LIQUID DISSOLVE
========================================= */

.game-card {
  opacity: 1;
  filter: blur(0);
  transform: scale(1);
  transform-origin: center;

  transition:
    opacity 550ms cubic-bezier(0.22, 1, 0.36, 1),
    filter 550ms cubic-bezier(0.22, 1, 0.36, 1),
    transform 550ms cubic-bezier(0.22, 1, 0.36, 1);

  will-change: opacity, filter, transform;
}

.game-card.phase-exit {
  opacity: 0;
  filter: blur(14px);
  transform: scale(0.975);
  pointer-events: none;
  transition-duration: 320ms;
}

.game-card.phase-enter {
  opacity: 0;
  filter: blur(14px);
  transform: scale(0.975);
  transition: none;
}

/* Content reveal */

.game-heading,
.game-meta,
.description,
.card-footer {
  opacity: 1;
  transform: translateY(0);

  transition:
    opacity 450ms ease,
    transform 500ms cubic-bezier(0.22, 1, 0.36, 1);
}

.game-card.phase-enter .game-heading,
.game-card.phase-enter .game-meta,
.game-card.phase-enter .description,
.game-card.phase-enter .card-footer {
  opacity: 0;
  transform: translateY(9px);
  transition: none;
}

.game-card:not(.phase-enter) .game-heading {
  transition-delay: 80ms;
}

.game-card:not(.phase-enter) .game-meta {
  transition-delay: 140ms;
}

.game-card:not(.phase-enter) .description {
  transition-delay: 190ms;
}

.game-card:not(.phase-enter) .card-footer {
  transition-delay: 230ms;
}

/* =========================================
   HERO IMAGE
========================================= */

.image-wrap,
.loading-image {
  position: relative;
  width: 100%;
  height: 235px;
  flex: 0 0 235px;
  overflow: hidden;
  background: var(--hover-bg);
}

.image-wrap {
  isolation: isolate;
}

.image-wrap img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: center 35%;
  display: block;
}

.game-image {
  transform: scale(1);
  opacity: 1;
  filter: blur(0);

  transition:
    transform 800ms cubic-bezier(0.22, 1, 0.36, 1),
    filter 800ms ease,
    opacity 650ms ease;
}

.game-card.phase-enter .game-image {
  transform: scale(1.045);
  opacity: 0.45;
  filter: blur(5px);
}

.image-placeholder {
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--hover-bg);
  font-size: 48px;
}

/* Image overlay */

.image-overlay {
  position: absolute;
  inset: 0;
  z-index: 1;
  pointer-events: none;

  background:
    linear-gradient(
      180deg,
      rgba(0,0,0,0.20) 0%,
      transparent 30%,
      rgba(0,0,0,0.16) 58%,
      rgba(0,0,0,0.78) 100%
    );
}

/* =========================================
   IMAGE LABELS
========================================= */

.image-top {
  position: absolute;
  z-index: 2;
  top: 14px;
  left: 16px;
  right: 16px;

  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.wave-label {
  gap: 7px;
  padding: 8px 11px;
  border-radius: 10px;

  font-size: 10px;
  font-weight: 800;
  letter-spacing: 1.1px;
}

.wave-label-dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: var(--accent);
  box-shadow: 0 0 9px var(--accent);
}

.installed-badge {
  gap: 6px;
  padding: 8px 10px;
  border-radius: 10px;

  color: #c1f7ce;
  font-size: 10px;
  font-weight: 700;
  letter-spacing: 0.4px;

  border-color: rgba(140,255,170,0.22);
}

.installed-dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: #4ade80;
  box-shadow: 0 0 7px rgba(74,222,128,0.7);
}

.image-bottom {
  position: absolute;
  z-index: 2;
  left: 18px;
  right: 18px;
  bottom: 15px;

  display: flex;
  align-items: center;
  justify-content: space-between;
}

.image-caption {
  color: rgba(255,255,255,0.88);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 1.2px;
  text-transform: uppercase;
  text-shadow: 0 2px 8px rgba(0,0,0,0.4);
}

.image-index {
  gap: 4px;
  padding: 6px 10px;
  border-radius: 9px;

  font-size: 12px;
  font-weight: 700;
  font-variant-numeric: tabular-nums;
}

.image-index span {
  color: rgba(255,255,255,0.55);
}

/* =========================================
   CARD BODY
========================================= */

.body {
  position: relative;
  z-index: 1;

  flex: 1;
  min-height: 0;
  padding: 20px;
  box-sizing: border-box;

  display: flex;
  flex-direction: column;

  background:
    radial-gradient(
      ellipse at 0% 0%,
      color-mix(in srgb, var(--accent) 8%, transparent),
      transparent 55%
    ),
    linear-gradient(
      160deg,
      rgba(255,255,255,0.035),
      transparent 45%
    );
}

.game-info {
  flex: 1;
  min-height: 0;

  display: flex;
  flex-direction: column;
}

.game-heading {
  flex-shrink: 0;
}

.eyebrow {
  display: block;
  margin-bottom: 7px;

  color: var(--accent);
  font-size: 10px;
  font-weight: 800;
  letter-spacing: 1.25px;
  text-transform: uppercase;
}

.body h2 {
  color: var(--text);
  font-size: 25px;
  line-height: 1.2;
  letter-spacing: -0.65px;
  margin: 0;

  overflow: hidden;
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 2;
  overflow-wrap: anywhere;
}

/* =========================================
   METADATA
========================================= */

.game-meta {
  min-height: 34px;

  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 7px;

  margin-top: 12px;
  flex-shrink: 0;
  overflow: hidden;
}

.meta-item {
  font-size: 12px;
  font-weight: 600;
  white-space: nowrap;
}

.meta-icon {
  color: var(--accent);
  font-size: 16px;
}

.genre-tag {
  max-width: 120px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;

  padding: 6px 9px;
  border-radius: 9px;

  font-size: 10px;
  font-weight: 600;
}

/* =========================================
   DESCRIPTION
========================================= */

.muted {
  color: var(--text-muted);
  line-height: 1.55;
}

.description {
  margin: 14px 0 0;
  font-size: 13px;
  line-height: 1.6;
  overflow: hidden;

  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 4;
}

/* =========================================
   FOOTER & ACTIONS
========================================= */

.card-footer {
  flex-shrink: 0;
  margin-top: auto;
  padding-top: 16px;
}

.actions {
  display: grid;
  grid-template-columns: 1.15fr 1fr 0.85fr;
  gap: 9px;
}

.actions button,
.try-again,
.empty-state > button {
  position: relative;
  min-width: 0;
  min-height: 44px;
  padding: 10px 12px;

  border: 1px solid rgba(255,255,255,0.14);
  border-radius: 12px;

  background: rgba(255,255,255,0.065);
  color: var(--text);

  font-size: 12px;
  font-weight: 700;
  white-space: nowrap;
  cursor: pointer;

  backdrop-filter: blur(18px) saturate(160%);
  -webkit-backdrop-filter: blur(18px) saturate(160%);

  box-shadow:
    inset 0 1px 0 rgba(255,255,255,0.10),
    0 4px 14px rgba(0,0,0,0.08);

  transition:
    background 200ms ease,
    border-color 200ms ease,
    color 200ms ease,
    transform 200ms ease,
    box-shadow 200ms ease;
}

.actions button:hover,
.try-again:hover,
.empty-state > button:hover {
  background: rgba(255,255,255,0.12);
  border-color: rgba(255,255,255,0.24);
  transform: translateY(-2px);

  box-shadow:
    inset 0 1px 0 rgba(255,255,255,0.15),
    0 7px 20px rgba(0,0,0,0.13);
}

.actions button:active,
.try-again:active,
.empty-state > button:active {
  transform: scale(0.97);
}

.actions button:disabled {
  cursor: not-allowed;
  opacity: 0.42;
  transform: none;
}

/* Play button */

.actions .play-button {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;

  color: #fff;

  background:
    linear-gradient(
      135deg,
      color-mix(in srgb, var(--accent) 95%, white 5%),
      color-mix(in srgb, var(--accent) 75%, black 25%)
    );

  border-color: color-mix(in srgb, var(--accent) 70%, white 20%);

  box-shadow:
    inset 0 1px 0 rgba(255,255,255,0.22),
    0 5px 20px color-mix(in srgb, var(--accent) 25%, transparent);
}

.actions .play-button:hover {
  background:
    linear-gradient(
      135deg,
      color-mix(in srgb, var(--accent) 85%, white 15%),
      var(--accent)
    );

  box-shadow:
    inset 0 1px 0 rgba(255,255,255,0.28),
    0 7px 24px color-mix(in srgb, var(--accent) 34%, transparent);
}

.play-icon {
  font-size: 10px;
}

/* Secondary buttons */

.actions button.secondary,
.actions button.next-button {
  background: rgba(255,255,255,0.055);
  color: var(--text);
}

.actions button.secondary:hover,
.actions button.next-button:hover {
  background: rgba(255,255,255,0.12);
}

.next-button {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 7px;
}

.next-arrow {
  color: var(--accent);
  font-size: 16px;
  transition: transform 200ms ease;
}

.next-button:hover .next-arrow {
  transform: translateX(3px);
}

.message {
  font-size: 12px;
  margin: 10px 0 0;
}

.try-again {
  width: 100%;
  margin-top: 10px;
}

/* =========================================
   EMPTY STATE
========================================= */

.empty-state {
  padding: 42px 24px;
  text-align: center;
  border-radius: 18px;
}

.empty-icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;

  width: 48px;
  height: 48px;
  margin-bottom: 12px;
  border-radius: 15px;

  color: var(--accent);
  background: rgba(255,255,255,0.07);
  border: 1px solid rgba(255,255,255,0.12);

  font-size: 25px;

  box-shadow: inset 0 1px 0 rgba(255,255,255,0.12);
}

.empty-state p {
  margin: 0 0 18px;
}

/* =========================================
   LOADING HERO
========================================= */

.loading-image {
  display: flex;
  align-items: center;
  justify-content: center;

  background:
    radial-gradient(
      ellipse at 50% 45%,
      color-mix(in srgb, var(--accent) 19%, transparent),
      transparent 65%
    ),
    var(--hover-bg);
}

.loading-image::after {
  content: "";
  position: absolute;
  inset: 0;

  background: linear-gradient(
    110deg,
    transparent 20%,
    rgba(255,255,255,0.075) 48%,
    transparent 72%
  );

  transform: translateX(-100%);
  animation: image-shimmer 3.2s ease-in-out infinite;
}

@keyframes image-shimmer {
  to {
    transform: translateX(100%);
  }
}

.loading-image-glow {
  position: absolute;
  width: 190px;
  height: 190px;
  border-radius: 50%;

  background: var(--accent);
  opacity: 0.09;
  filter: blur(65px);

  animation: glow-pulse 4s ease-in-out infinite alternate;
}

.loading-image-orb {
  position: absolute;
  width: 130px;
  height: 130px;
  border-radius: 50%;

  border: 1px solid rgba(255,255,255,0.12);

  background:
    radial-gradient(
      circle at 35% 30%,
      rgba(255,255,255,0.10),
      rgba(255,255,255,0.015) 60%,
      transparent
    );

  backdrop-filter: blur(8px);

  box-shadow:
    inset 0 1px 0 rgba(255,255,255,0.15),
    0 0 50px color-mix(in srgb, var(--accent) 13%, transparent);
}

@keyframes glow-pulse {
  from {
    opacity: 0.05;
    transform: scale(0.85);
  }

  to {
    opacity: 0.14;
    transform: scale(1.1);
  }
}

.loading-image-content {
  position: relative;
  z-index: 1;

  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 13px;
}

.loading-wave-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 5px;
  height: 38px;
}

.loading-wave-icon span {
  width: 4px;
  height: 12px;
  border-radius: 5px;

  background: var(--accent);

  box-shadow:
    0 0 12px color-mix(in srgb, var(--accent) 55%, transparent);

  animation: wave-bars 1.4s ease-in-out infinite;
}

.loading-wave-icon span:nth-child(2),
.loading-wave-icon span:nth-child(4) {
  animation-delay: 0.15s;
}

.loading-wave-icon span:nth-child(3) {
  animation-delay: 0.3s;
}

.loading-wave-icon span:nth-child(5) {
  animation-delay: 0.45s;
}

@keyframes wave-bars {
  0%, 100% {
    height: 10px;
    opacity: 0.55;
  }

  50% {
    height: 30px;
    opacity: 1;
  }
}

.loading-image-label {
  color: var(--text-secondary);
  font-size: 10px;
  font-weight: 800;
  letter-spacing: 2px;
}

.loading-image-bottom {
  position: absolute;
  z-index: 2;
  bottom: 15px;
  left: 18px;
  right: 18px;

  display: flex;
  gap: 8px;
}

.loading-image-bottom .glass-pill {
  padding: 7px 10px;
  border-radius: 9px;

  font-size: 9px;
  font-weight: 700;
  letter-spacing: 0.7px;
}

/* =========================================
   LOADING BODY
========================================= */

.loading-body {
  flex: 1;
  min-height: 0;
  padding: 20px;
  box-sizing: border-box;

  display: flex;
  flex-direction: column;
}

.loading-heading {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.loading-status {
  display: flex;
  align-items: center;
  gap: 9px;

  min-height: 22px;
  margin-top: 15px;
}

.loading-status p {
  color: var(--text-muted);
  font-size: 13px;
  margin: 0;
  animation: status-fade 400ms ease;
}

.loading-indicator {
  width: 7px;
  height: 7px;
  flex-shrink: 0;
  border-radius: 50%;

  background: var(--accent);
  box-shadow: 0 0 10px var(--accent);

  animation: indicator-pulse 1.8s ease-in-out infinite;
}

@keyframes indicator-pulse {
  0%, 100% {
    opacity: 0.45;
    transform: scale(0.85);
  }

  50% {
    opacity: 1;
    transform: scale(1.1);
  }
}

@keyframes status-fade {
  from {
    opacity: 0;
    transform: translateY(3px);
  }

  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.loading-description {
  display: flex;
  flex-direction: column;
  gap: 10px;
  margin-top: 20px;
}

/* =========================================
   SKELETON
========================================= */

.skeleton {
  position: relative;
  flex-shrink: 0;
  overflow: hidden;

  background: rgba(255,255,255,0.065);
  border: 1px solid rgba(255,255,255,0.035);
  border-radius: 7px;
}

.skeleton::after {
  content: "";
  position: absolute;
  inset: 0;

  transform: translateX(-100%);

  background: linear-gradient(
    90deg,
    transparent,
    rgba(255,255,255,0.09),
    transparent
  );

  animation: skeleton-shimmer 2.8s ease-in-out infinite;
}

@keyframes skeleton-shimmer {
  100% {
    transform: translateX(100%);
  }
}

.skeleton-tag {
  width: 85px;
  height: 23px;
}

.skeleton-tag.small {
  width: 65px;
}

.skeleton-eyebrow {
  width: 95px;
  height: 9px;
}

.skeleton-title {
  width: 65%;
  height: 29px;
  border-radius: 6px;
}

.skeleton-description {
  width: 100%;
  height: 9px;
}

.skeleton-description.short {
  width: 58%;
}

.loading-footer {
  display: grid;
  grid-template-columns: 1.15fr 1fr 0.85fr;
  gap: 9px;

  margin-top: auto;
  padding-top: 18px;
}

.skeleton-button {
  height: 43px;
  border-radius: 12px;
}

.skeleton-button.primary {
  background: color-mix(
    in srgb,
    var(--accent) 22%,
    rgba(255,255,255,0.05)
  );
}

/* =========================================
   RESPONSIVE
========================================= */

@media (max-width: 600px) {
  .header {
    align-items: stretch;
    flex-direction: column;
  }

  .mode-switch {
    width: 100%;
  }

  .mode-switch button {
    flex: 1;
  }

  .game-card,
  .loading-card {
    height: 590px;
    border-radius: 20px;
  }

  .image-wrap,
  .loading-image {
    height: 205px;
    flex-basis: 205px;
  }

  .body,
  .loading-body {
    padding: 15px;
  }

  .body h2 {
    font-size: 22px;
  }

  .game-meta {
    gap: 5px;
  }

  .genre-tag {
    max-width: 95px;
    padding: 5px 7px;
  }

  .actions {
    gap: 6px;
    grid-template-columns: 1.1fr 1fr 0.8fr;
  }

  .actions button {
    padding: 9px 5px;
    font-size: 11px;
  }

  .next-button {
    gap: 4px;
  }

  .description {
    -webkit-line-clamp: 4;
  }
}

/* =========================================
   REDUCED MOTION
========================================= */

@media (prefers-reduced-motion: reduce) {
  .game-card,
  .game-card.phase-exit,
  .game-card.phase-enter,
  .game-image,
  .game-heading,
  .game-meta,
  .description,
  .card-footer,
  .actions button,
  .mode-switch button {
    transition: none !important;
    animation: none !important;
    filter: none !important;
    transform: none !important;
    opacity: 1 !important;
  }

  .loading-image::after,
  .loading-image-glow,
  .loading-wave-icon span,
  .loading-indicator,
  .skeleton::after,
  .loading-status p {
    animation: none !important;
  }
}

</style>
