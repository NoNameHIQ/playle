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
  import "$lib/styles/wave.css";

  type Pick = {
    game: GameDetails;
    owned: OwnedGame;
    matches: string[];
    score: number;
  };

  type Mode = "installed" | "overall";
  type CardPhase = "idle" | "exit" | "enter";

  const NON_GAME_APP_IDS = new Set([
    228980, // Steamworks Common Redistributables
    250820  // SteamVR
  ]);

  const NON_GAME_NAME_PATTERNS = [
    /^proton(?:\s|$)/i,
    /^steam linux runtime/i,
    /^steamworks common redistributables/i,
    /^steam runtime/i,
    /^pressure-vessel/i,
    /^soldier runtime/i,
    /^sniper runtime/i,
    /^scout runtime/i
  ];

  function isActualGame(game: OwnedGame): boolean {
    if (NON_GAME_APP_IDS.has(game.app_id)) {
      return false;
    }

    return !NON_GAME_NAME_PATTERNS.some((pattern) =>
      pattern.test(game.name.trim())
    );
  }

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

      const library = (await getLibrary(false)).filter(isActualGame);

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
        class={{ active: mode === "installed" }}
        onclick={() => changeMode("installed")}
        disabled={loading}
      >
        {t("wave.installed", $language)}
      </button>

      <button
        class={{
          active: mode === "overall",
          locked: !hasCredentials
        }}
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
      class={[
        "game-card glass-surface",
        {
          "phase-exit": cardPhase === "exit",
          "phase-enter": cardPhase === "enter"
        }
      ]}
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