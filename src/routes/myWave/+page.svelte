<script lang="ts">
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import {
    getLibrary,
    getGameDetails,
    launchGame,
    formatPlaytime,
    getConfig,
    type GameDetails,
    type OwnedGame,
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

  let picks = $state<Pick[]>([]);
  let index = $state(0);
  let loading = $state(true);
  let message = $state("");
  let mode = $state<Mode>("installed");
  let hasCredentials = $state(false);
  let shownIds = $state<number[]>([]);

  let current = $derived(picks[index]);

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
    if (mode === newMode) return;

    mode = newMode;
    await load();
  }

  async function load() {
    loading = true;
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
          ? library.filter((g) => g.installed)
          : library;

      if (source.length === 0) {
        message =
          mode === "installed"
            ? t("wave.noInstalled", $language)
            : t("wave.noLibrary", $language);
        return;
      }

      // Collect favourite genres based on playtime.
      const weights = new Map<string, number>();

      const favourites = source
        .filter((g) => g.playtime_minutes > 0)
        .sort((a, b) => b.playtime_minutes - a.playtime_minutes)
        .slice(0, 5);

      for (const fav of favourites) {
        const gameDetails = await details(fav.app_id);

        for (const genre of gameDetails?.genres ?? []) {
          weights.set(
            genre,
            (weights.get(genre) ?? 0) + fav.playtime_minutes
          );
        }
      }

      // Prioritize games with less than one hour of playtime.
      const unplayed = shuffle(
        source.filter((g) => g.playtime_minutes < 60)
      );

      const played = shuffle(
        source.filter((g) => g.playtime_minutes >= 60)
      );

      // Fetch enough candidates for a recommendation session.
      // All games remain eligible.
        const candidates = shuffle(source).slice(0, 30);

      const found: Pick[] = [];

      for (const candidate of candidates) {
        const game = await details(candidate.app_id);
        if (!game) continue;

        const matches = game.genres.filter((genre) =>
          weights.has(genre)
        );

        const score = matches.reduce(
          (sum, genre) => sum + (weights.get(genre) ?? 0),
          0
        );

        found.push({
          game,
          owned: candidate,
          matches,
          score,
        });
      }

      // Genre similarity affects recommendation order.
        picks = shuffle(found)
        .map((pick) => {
            const playtime = pick.owned.playtime_minutes;

            // Higher bonus for games with less playtime.
            const discoveryBonus = 1 / Math.sqrt(1 + playtime / 60);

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

      // Mark the first recommendation as already shown.
      shownIds = [picks[0].game.app_id];
    } catch (e) {
      picks = [];
      message = String(e);
    } finally {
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
    } catch (e) {
      message = String(e);
    }
  }

  onMount(async () => {
    await checkCredentials();
    await load();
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
    <div class="notice">
      <span class="notice-icon">🔒</span>
      <div>
        <strong>{t("wave.lockedTitle", $language)}</strong>
        <p>{t("wave.lockedDescription", $language)}</p>
      </div>
    </div>
  {/if}

  {#if loading}
    <p class="muted">{t("wave.loading", $language)}</p>
  {:else if !current}
    <p class="muted">
      {message || t("wave.empty", $language)}
    </p>
    <button onclick={load}>{t("wave.tryAgain", $language)}</button>
  {:else}
    <article>
      <div class="image-wrap">
        {#if current.game.header_image}
          <img
            src={current.game.header_image}
            alt={current.game.name}
          />
        {/if}

        {#if current.owned.installed}
          <span class="installed-badge">
            <span class="installed-dot"></span>
            {t("wave.installedBadge", $language)}
          </span>
        {/if}
      </div>

      <div class="body">
        <h2>{current.game.name}</h2>

        <p class="why">
          {t("wave.played", $language)}
          {" "}
          {formatPlaytime(current.owned.playtime_minutes)}
          {#if current.matches.length}
            · {t("wave.youPlay", $language)}
            {" "}
            {current.matches.join(", ")}
          {/if}
        </p>

        <p class="muted">
          {new DOMParser()
            .parseFromString(
              current.game.short_description ?? "",
              "text/html"
            )
            .body.textContent}
        </p>

        <div class="actions">
          <button
            onclick={() =>
              run(
                () => launchGame(current.game.app_id),
                t("wave.launching", $language)
              )}
          >
            ▶ {t("wave.play", $language)}
          </button>

          <button
            class="secondary"
            onclick={() => goto(`/game/${current.game.app_id}`)}
          >
            {t("wave.details", $language)}
          </button>

          <button
            class="secondary"
            onclick={next}
            disabled={shownIds.length >= picks.length}
          >
            {t("wave.next", $language)} →
          </button>
        </div>

        {#if message}
          <p class="muted">{message}</p>

          {#if shownIds.length >= picks.length}
            <button onclick={load}>
              {t("wave.tryAgain", $language)}
            </button>
          {/if}
        {/if}
      </div>
    </article>
  {/if}
</div>

<style>
  .wave {
    max-width: 640px;
    margin: 0 auto;
    color: var(--text);
  }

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
  }

  .subtitle {
    color: var(--text-muted);
    font-size: 14px;
    margin: 5px 0 0;
  }

  h2 {
    color: var(--text);
    margin: 0 0 6px;
  }

  .mode-switch {
    display: flex;
    gap: 4px;
    padding: 4px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: var(--hover-bg);
  }

  .mode-switch button {
    padding: 8px 14px;
    border: none;
    border-radius: 7px;
    background: transparent;
    color: var(--text-secondary);
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
    transition: background 0.15s, color 0.15s;
  }

  .mode-switch button.active {
    background: var(--accent);
    color: #fff;
  }

  .mode-switch button:disabled {
    cursor: not-allowed;
    opacity: 0.55;
  }

  .lock {
    margin-left: 4px;
    font-size: 11px;
  }

  .notice {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    padding: 14px 16px;
    margin-bottom: 20px;
    border: 1px solid var(--border);
    border-radius: 10px;
    background: var(--hover-bg);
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

  article {
    background: var(--card-bg);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    overflow: hidden;
  }

  .image-wrap {
    position: relative;
    width: 100%;
    aspect-ratio: 16 / 9;
    background: var(--hover-bg);
    overflow: hidden;
  }

  .image-wrap img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .installed-badge {
    position: absolute;
    top: 10px;
    left: 10px;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 5px 8px;
    border-radius: 6px;
    background: rgba(15, 20, 25, 0.88);
    color: #b7f7c5;
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.5px;
    border: 1px solid rgba(100, 220, 130, 0.25);
  }

  .installed-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: #4ade80;
    box-shadow: 0 0 6px rgba(74, 222, 128, 0.6);
  }

  .body {
    padding: 18px;
  }

  .muted {
    color: var(--text-muted);
    line-height: 1.5;
  }

  .why {
    color: var(--accent);
    font-size: 14px;
  }

  .actions {
    display: flex;
    gap: 10px;
    flex-wrap: wrap;
  }

  .actions button,
  .wave > button {
    padding: 10px 20px;
    border: none;
    border-radius: var(--radius);
    background: var(--accent);
    color: #fff;
    font-weight: 600;
    cursor: pointer;
    transition: background 0.15s ease;
  }

  .actions button:hover,
  .wave > button:hover {
    background: var(--accent-hover);
  }

  .actions button:disabled {
    cursor: not-allowed;
    opacity: 0.5;
  }

  .actions button.secondary {
    background: var(--hover-bg);
    color: var(--text);
    border: 1px solid var(--border);
  }

  .actions button.secondary:hover {
    background: var(--input-bg);
  }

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
  }
</style>
