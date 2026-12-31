<script lang="ts">
  import { onMount, onDestroy } from "svelte";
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
  import LiquidGlass from "$lib/uix/LiquidGlass.svelte";
  import { language, material } from "$lib/store";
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

  function stripHtml(html: string | null | undefined): string {
    if (!html) return "";
    return new DOMParser()
      .parseFromString(html, "text/html")
      .body.textContent?.trim() || "";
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
  let active = true;
  let waveRequestId = 0;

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

  async function mapWithConcurrency<T, R>(
    items: T[],
    limit: number,
    worker: (item: T) => Promise<R>
  ): Promise<R[]> {
    const results: R[] = new Array(items.length);
    let cursor = 0;

    async function runWorker() {
      while (cursor < items.length) {
        const currentIdx = cursor++;
        results[currentIdx] = await worker(items[currentIdx]);
      }
    }

    const workers = Array.from(
      { length: Math.min(limit, items.length) },
      runWorker
    );
    await Promise.all(workers);
    return results;
  }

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
    const requestId = ++waveRequestId;

    loading = true;
    cardPhase = "idle";
    startLoadingAnimation();

    message = "";
    index = 0;
    picks = [];
    shownIds = [];

    try {
      await checkCredentials();
      if (!active || requestId !== waveRequestId) return;

      if (mode === "overall" && !hasCredentials) {
        mode = "installed";
      }

      const library = (await getLibrary(false)).filter(isActualGame);
      if (!active || requestId !== waveRequestId) return;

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
        .sort((a, b) => b.playtime_minutes - a.playtime_minutes)
        .slice(0, 5);

      const favouriteDetails = await mapWithConcurrency(
        favourites,
        4,
        (fav) => details(fav.app_id)
      );
      if (!active || requestId !== waveRequestId) return;

      favourites.forEach((favourite, i) => {
        for (const genre of favouriteDetails[i]?.genres ?? []) {
          weights.set(
            genre,
            (weights.get(genre) ?? 0) + favourite.playtime_minutes
          );
        }
      });

      const candidates = shuffle(source).slice(0, 30);
      const candidateDetails = await mapWithConcurrency(
        candidates,
        6,
        (candidate) => details(candidate.app_id)
      );
      if (!active || requestId !== waveRequestId) return;

      const found: Pick[] = [];
      candidates.forEach((candidate, i) => {
        const game = candidateDetails[i];
        if (!game) return;

        const matches = game.genres.filter((genre) => weights.has(genre));
        const score = matches.reduce(
          (sum, genre) => sum + (weights.get(genre) ?? 0),
          0
        );

        found.push({
          game,
          owned: candidate,
          matches,
          score
        });
      });

      const ranked = shuffle(found)
        .map((pick) => {
          const playtime = pick.owned.playtime_minutes;
          const discoveryBonus = 1 / Math.sqrt(1 + playtime / 60);
          const genreScore = Math.log1p(pick.score);
          const priority =
            genreScore * 0.65 +
            discoveryBonus * 0.35 +
            Math.random() * 0.5;

          return { pick, priority };
        })
        .sort((a, b) => b.priority - a.priority)
        .map(({ pick }) => pick);

      if (!active || requestId !== waveRequestId) return;

      picks = ranked;

      if (picks.length === 0) {
        message = t("wave.empty", $language);
        return;
      }

      shownIds = [picks[0].game.app_id];
    } catch (error) {
      if (!active || requestId !== waveRequestId) return;
      picks = [];
      message = String(error);
    } finally {
      if (requestId === waveRequestId) {
        stopLoadingAnimation();
        loading = false;
      }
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
    active = true;
    await load();
  });

  onDestroy(() => {
    active = false;
    waveRequestId++;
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
    {#if $material === "liquid-glass"}
      <LiquidGlass
        radius={16}
        border={0.025}
        aberration={4}
        dim={0}
        frost={0.02}
        containerClass="notice glass-surface"
        class="wave-glass-content"
      >
        <div class="notice-inner">
          <span class="notice-icon">🔒</span>
          <div>
            <strong>{t("wave.lockedTitle", $language)}</strong>
            <p>{t("wave.lockedDescription", $language)}</p>
          </div>
        </div>
      </LiquidGlass>
    {:else}
      <div class="notice glass-surface">
        <span class="notice-icon">🔒</span>
        <div>
          <strong>{t("wave.lockedTitle", $language)}</strong>
          <p>{t("wave.lockedDescription", $language)}</p>
        </div>
      </div>
    {/if}
  {/if}

  {#if loading}
    <LiquidGlass
      radius={22}
      border={0.02}
      aberration={20}
      dim={0}
      frost={0.025}
      containerClass="loading-card glass-surface"
      class="wave-glass-content"
    >
      <article class="loading-card-inner">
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
    </LiquidGlass>

  {:else if !current}
    <LiquidGlass
      radius={18}
      border={0.025}
      aberration={22}
      dim={0.05}
      frost={0.025}
      containerClass="empty-state glass-surface"
      class="wave-glass-content"
    >
      <div class="empty-state-inner" in:fade={{ duration: 300 }}>
        <div class="empty-icon">✦</div>
        <p class="muted">{message || t("wave.empty", $language)}</p>
        <button onclick={load}>{t("wave.tryAgain", $language)}</button>
      </div>
    </LiquidGlass>

  {:else}
    <LiquidGlass
      radius={22}
      border={0.02}
      aberration={6}
      dim={0.04}
      frost={0.02}
      containerClass="game-card-shell"
      class="wave-glass-content"
    >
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
              {stripHtml(current.game.short_description)}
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
    </LiquidGlass>
  {/if}
</div>