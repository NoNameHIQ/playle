<script lang="ts">
  import { onMount } from "svelte";
  import {
    getActiveSession,
    getSessionHistory,
    type ActiveSession,
    type GameSession
  } from "$lib/api";

  import {
    epicArt,
    getSessionCover,
    getSessionLogo,
    loadEpicArt
  } from "$lib/sessionArt";

  import LiquidGlass from "$lib/uix/LiquidGlass.svelte";
  import { language, material } from "$lib/store";
  import { t } from "$lib/i18n";
  import "$lib/styles/session.css";

  let active = $state<ActiveSession | null>(null);
  let history = $state<GameSession[]>([]);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let now = $state(Date.now());

  let alive = true;
  let refreshSeq = 0;

  const isLiquidGlass = $derived($material === "liquid-glass");

  onMount(() => {
    alive = true;
    void refresh();

    const refreshInterval = setInterval(() => {
      if (!alive) return;
      now = Date.now();

      if (active) {
        void refreshActive();
      }
    }, 1000);

    return () => {
      alive = false;
      refreshSeq++;
      clearInterval(refreshInterval);
    };
  });

  async function refreshActive() {
    const seq = refreshSeq;
    try {
      const current = await getActiveSession();
      if (!alive || seq !== refreshSeq) return;
      active = current;
    } catch (e) {
      if (!alive || seq !== refreshSeq) return;
      console.error("Failed to refresh active session:", e);
    }
  }

  async function refresh() {
    const seq = ++refreshSeq;
    try {
      const [current, sessions] = await Promise.all([
        getActiveSession(),
        getSessionHistory()
      ]);
      if (!alive || seq !== refreshSeq) return;

      active = current;
      history = sessions;
      error = null;

      if (
        current?.platform === "epic" ||
        sessions.some((session) => session.platform === "epic")
      ) {
        void loadEpicArt();
      }
    } catch (e) {
      if (!alive || seq !== refreshSeq) return;
      error = e instanceof Error ? e.message : String(e);
    } finally {
      if (alive && seq === refreshSeq) {
        loading = false;
      }
    }
  }

  let elapsed = $derived(
    active?.startedAt
      ? Math.max(0, Math.floor(now / 1000) - active.startedAt)
      : 0
  );

  function formatDuration(seconds: number) {
    const hours = Math.floor(seconds / 3600);
    const minutes = Math.floor((seconds % 3600) / 60);
    const secs = seconds % 60;

    return [
      String(hours).padStart(2, "0"),
      String(minutes).padStart(2, "0"),
      String(secs).padStart(2, "0")
    ].join(":");
  }

  function formatDate(timestamp: number) {
    const locale = $language === "ru" ? "ru-RU" : "en-US";

    return new Date(timestamp * 1000).toLocaleString(locale, {
      day: "numeric",
      month: "short",
      hour: "2-digit",
      minute: "2-digit"
    });
  }

  function formatShortDuration(seconds: number) {
    const hours = Math.floor(seconds / 3600);
    const minutes = Math.floor((seconds % 3600) / 60);

    if (hours > 0) {
      return `${hours}${t("session.hoursShort", $language)} ${minutes}${t("session.minutesShort", $language)}`;
    }

    return `${minutes}${t("session.minutesShort", $language)}`;
  }

  function getCover(session: ActiveSession | GameSession): string {
    return getSessionCover(session, $epicArt);
  }
</script>

<svelte:head>
  <title>{t("session.title", $language)} — PLAYLE</title>
</svelte:head>

{#snippet activeCardBody(current: ActiveSession)}
  <div class="game-cover">
    <img
        src={getCover(current)}
        alt={current.gameName}
        onerror={(e) => {
          (e.currentTarget as HTMLImageElement).style.display = "none";
        }}
      />
    <div class="cover-overlay"></div>
  </div>

  <div class="active-info">
    <div class="game-label">
      {t("session.currentlyPlaying", $language)}
    </div>

    {#if getSessionLogo(current, $epicArt)}
      <img
        class="active-logo"
        src={getSessionLogo(current, $epicArt)}
        alt=""
        onerror={(e) => {
          (e.currentTarget as HTMLImageElement).style.display = "none";
        }}
      />
    {/if}

    <h3>{current.gameName}</h3>

    <div class="tracking-status">
      <span class={{ detected: current.detected }}></span>
      {current.detected
        ? t("session.processDetected", $language)
        : t("session.waitingForProcess", $language)}
    </div>
    <div class="timer">
      {formatDuration(elapsed)}
    </div>

    <div class="timer-label">
      {t("session.duration", $language)}
    </div>

    {#if current.startedAt}
      <div class="started-at">
        {t("session.startedAt", $language)}{formatDate(current.startedAt)}
      </div>
    {/if}
  </div>
{/snippet}

<div class="session-page">
  <header class="page-header">
    <div>
      <div class="eyebrow">
        <span class="eyebrow-dot"></span>
        {t("session.tracking", $language)}
      </div>

      <h1>{t("session.title", $language)}</h1>
      <p class="subtitle">
        {t("session.subtitle", $language)}
      </p>
    </div>

    <button class="refresh-button" onclick={() => void refresh()}>
      <span>↻</span>
      {t("session.refresh", $language)}
    </button>
  </header>

  {#if loading}
    <div class="loading">
      <div class="loader"></div>
      <p>{t("session.loading", $language)}</p>
    </div>
  {:else if error}
    <div class="error-box material-surface">{error}</div>
  {:else}
    <section class="active-section">
      <div class="section-heading">
        <div>
          <h2>{t("session.currentSession", $language)}</h2>
          <p>{t("session.currentDescription", $language)}</p>
        </div>

        {#if active?.detected}
          <div class="live-badge">
            <span></span>
            {t("session.live", $language)}
          </div>
        {:else if active}
          <div class="waiting-badge">
            <span></span>
            {t("session.launching", $language)}
          </div>
        {:else}
          <div class="offline-badge">
            {t("session.noActiveBadge", $language)}
          </div>
        {/if}
      </div>

      {#if active}
        {#if isLiquidGlass}
          <LiquidGlass
            radius={18}
            border={0.04}
            aberration={4}
            dim={0.04}
            frost={0.02}
            containerClass="active-card material-surface glass-surface"
            class="session-glass-content"
          >
            <div class="session-card-inner">
              {@render activeCardBody(active)}
            </div>
          </LiquidGlass>
        {:else}
          <div class="active-card material-surface">
            {@render activeCardBody(active)}
          </div>
        {/if}
      {:else}
        <div class="empty-active material-surface">
          <div class="empty-icon">◷</div>
          <h3>{t("session.noActiveSession", $language)}</h3>
          <p>
            {t("session.launchToTrack", $language)}
          </p>
        </div>
      {/if}
    </section>

    <section class="history-section">
      <div class="section-heading">
        <div>
          <h2>{t("session.history", $language)}</h2>
          <p>{t("session.historyDescription", $language)}</p>
        </div>

        <div class="history-count">
          {history.length} {t("session.sessions", $language)}
        </div>
      </div>

      {#if history.length === 0}
        <div class="empty-history material-surface">
          <span>◷</span>
          <p>{t("session.noHistory", $language)}</p>
        </div>
      {:else}
        <div class="history-list">
          {#each history as session, i (`${session.startedAt}-${session.appId}-${i}`)}
            <article class="history-item material-surface">
              <img
                class="history-cover"
                src={getCover(session)}
                alt={session.gameName}
                onerror={(e) => {
                  (e.currentTarget as HTMLImageElement).style.display = "none";
                }}
              />

              <div class="history-info">
                <h3>{session.gameName}</h3>
                <span>{formatDate(session.startedAt)}</span>
              </div>

              <div class="history-duration">
                <strong>{formatShortDuration(session.durationSeconds)}</strong>
                <span>{formatDuration(session.durationSeconds)}</span>
              </div>
            </article>
          {/each}
        </div>
      {/if}
    </section>
  {/if}
</div>