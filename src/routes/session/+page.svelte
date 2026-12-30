<script lang="ts">
  import { onMount } from "svelte";
  import {
    getActiveSession,
    getSessionHistory,
    type ActiveSession,
    type GameSession
  } from "$lib/api";

  import { language } from "$lib/store";
  import { t } from "$lib/i18n";
  import "$lib/styles/session.css";

  let active = $state<ActiveSession | null>(null);
  let history = $state<GameSession[]>([]);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let now = $state(Date.now());

  let refreshInterval: ReturnType<typeof setInterval>;

  onMount(() => {
    refresh();

    refreshInterval = setInterval(() => {
      now = Date.now();

      if (active) {
        refreshActive();
      }
    }, 1000);

    return () => clearInterval(refreshInterval);
  });

  async function refreshActive() {
    try {
      active = await getActiveSession();
    } catch (e) {
      console.error("Failed to refresh active session:", e);
    }
  }

  async function refresh() {
    try {
      const [current, sessions] = await Promise.all([
        getActiveSession(),
        getSessionHistory()
      ]);

      active = current;
      history = sessions;
      error = null;
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      loading = false;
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

  function getCover(appId: number) {
    return `https://cdn.cloudflare.steamstatic.com/steam/apps/${appId}/header.jpg`;
  }
</script>

<svelte:head>
  <title>{t("session.title", $language)} — PLAYLE</title>
</svelte:head>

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

    <button class="refresh-button" onclick={refresh}>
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
        <div class="active-card material-surface">
          <div class="game-cover">
            <img
              src={getCover(active.appId)}
              alt={active.gameName}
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

            <h3>{active.gameName}</h3>

            <div class="tracking-status">
              <span
                class={{
                  detected: active.detected
                }}
              ></span>
              {active.detected
                ? t("session.processDetected", $language)
                : t("session.waitingForProcess", $language)}
            </div>
            <div class="timer">
              {formatDuration(elapsed)}
            </div>

            <div class="timer-label">
              {t("session.duration", $language)}
            </div>

            {#if active.startedAt}
              <div class="started-at">
                {t("session.startedAt", $language)}{formatDate(active.startedAt)}
              </div>
            {/if}
          </div>
        </div>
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
          {#each history as session (session.startedAt + "-" + session.appId)}
            <article class="history-item material-surface">
              <img
                class="history-cover"
                src={getCover(session.appId)}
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