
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
    <div class="error-box">{error}</div>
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
        <div class="active-card">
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
              <span class:detected={active.detected}></span>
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
        <div class="empty-active">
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
        <div class="empty-history">
          <span>◷</span>
          <p>{t("session.noHistory", $language)}</p>
        </div>
      {:else}
        <div class="history-list">
          {#each history as session (session.startedAt + "-" + session.appId)}
            <article class="history-item">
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

<style>
  .session-page {
    width: 100%;
    max-width: 1500px;
    margin: 0 auto;
    padding-bottom: 32px;
  }

  .page-header {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 20px;
    margin-bottom: 34px;
  }

  .eyebrow {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--accent-text);
    font-size: 11px;
    font-weight: 800;
    letter-spacing: 1.8px;
    margin-bottom: 10px;
  }

  .eyebrow-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 10px var(--accent);
  }

  h1 {
    color: var(--text);
    font-size: clamp(28px, 3vw, 36px);
    font-weight: 800;
    letter-spacing: -1.2px;
    margin: 0;
  }

  .subtitle {
    color: var(--text-secondary);
    font-size: 13px;
    margin: 8px 0 0;
  }

  .refresh-button {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 14px;
    border: 1px solid var(--border);
    border-radius: 9px;
    background: var(--card-bg);
    color: var(--text);
    font-size: 12px;
    font-weight: 700;
    cursor: pointer;
  }

  .refresh-button:hover {
    border-color: var(--accent);
  }

  .refresh-button span {
    font-size: 18px;
  }

  .active-section,
  .history-section {
    margin-bottom: 34px;
  }

  .section-heading {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    margin-bottom: 16px;
  }

  .section-heading h2 {
    color: var(--text);
    font-size: 17px;
    font-weight: 800;
    margin: 0;
  }

  .section-heading p {
    color: var(--text-muted);
    font-size: 12px;
    margin: 5px 0 0;
  }

  .live-badge,
  .waiting-badge,
  .offline-badge {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 7px 10px;
    border-radius: 7px;
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 0.7px;
  }

  .live-badge {
    color: #4ade80;
    background: rgba(74, 222, 128, 0.09);
    border: 1px solid rgba(74, 222, 128, 0.2);
  }

  .live-badge span,
  .waiting-badge span {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: currentColor;
  }

  .live-badge span {
    box-shadow: 0 0 8px currentColor;
    animation: pulse 1.5s infinite;
  }

  .waiting-badge {
    color: #eab308;
    background: rgba(234, 179, 8, 0.08);
    border: 1px solid rgba(234, 179, 8, 0.2);
  }

  .offline-badge {
    color: var(--text-muted);
    background: var(--hover-bg);
    border: 1px solid var(--border);
  }

  @keyframes pulse {
    50% { opacity: 0.4; }
  }

  .active-card {
    display: grid;
    grid-template-columns: minmax(240px, 38%) 1fr;
    overflow: hidden;
    min-height: 250px;
    background: var(--card-bg);
    border: 1px solid var(--border);
    border-radius: 15px;
  }

  .game-cover {
    position: relative;
    min-height: 250px;
    overflow: hidden;
    background: var(--hover-bg);
  }

  .game-cover img {
    width: 100%;
    height: 100%;
    position: absolute;
    inset: 0;
    object-fit: cover;
  }

  .cover-overlay {
    position: absolute;
    inset: 0;
    background: linear-gradient(90deg, transparent 55%, var(--card-bg) 100%);
  }

  .active-info {
    display: flex;
    flex-direction: column;
    justify-content: center;
    padding: 30px 34px;
    min-width: 0;
  }

  .game-label {
    color: var(--accent-text);
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 1.5px;
  }

  .active-info h3 {
    color: var(--text);
    font-size: clamp(20px, 2.5vw, 28px);
    font-weight: 800;
    letter-spacing: -0.7px;
    margin: 8px 0 10px;
  }

  .tracking-status {
    display: flex;
    align-items: center;
    gap: 7px;
    color: var(--text-secondary);
    font-size: 11px;
  }

  .tracking-status span {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: #eab308;
  }

  .tracking-status span.detected {
    background: #4ade80;
    box-shadow: 0 0 8px rgba(74, 222, 128, 0.5);
  }

  .timer {
    color: var(--text);
    font-size: clamp(32px, 4vw, 46px);
    font-weight: 800;
    font-variant-numeric: tabular-nums;
    letter-spacing: -1.5px;
    margin-top: 24px;
  }

  .timer-label {
    color: var(--text-muted);
    font-size: 9px;
    font-weight: 800;
    letter-spacing: 1.4px;
    margin-top: 2px;
  }

  .started-at {
    color: var(--text-secondary);
    font-size: 11px;
    margin-top: 14px;
  }

  .empty-active,
  .empty-history {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    padding: 50px 20px;
    background: var(--card-bg);
    border: 1px dashed var(--border);
    border-radius: 14px;
  }

  .empty-icon {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 54px;
    height: 54px;
    border-radius: 15px;
    background: var(--accent-soft);
    color: var(--accent-text);
    font-size: 27px;
    margin-bottom: 16px;
  }

  .empty-active h3 {
    color: var(--text);
    font-size: 16px;
    margin: 0 0 7px;
  }

  .empty-active p,
  .empty-history p {
    color: var(--text-secondary);
    font-size: 12px;
    margin: 0;
  }

  .history-count {
    color: var(--text-muted);
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 0.8px;
  }

  .history-list {
    display: flex;
    flex-direction: column;
    gap: 9px;
  }

  .history-item {
    display: flex;
    align-items: center;
    gap: 15px;
    padding: 12px;
    border: 1px solid var(--border);
    border-radius: 11px;
    background: var(--card-bg);
    transition: border-color 0.2s ease;
  }

  .history-item:hover {
    border-color: var(--accent);
  }

  .history-cover {
    width: 112px;
    height: 63px;
    flex-shrink: 0;
    border-radius: 7px;
    object-fit: cover;
    background: var(--hover-bg);
  }

  .history-info {
    flex: 1;
    min-width: 0;
  }

  .history-info h3 {
    color: var(--text);
    font-size: 13px;
    font-weight: 750;
    margin: 0 0 6px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .history-info span,
  .history-duration span {
    color: var(--text-muted);
    font-size: 10px;
  }

  .history-duration {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 4px;
  }

  .history-duration strong {
    color: var(--text);
    font-size: 14px;
    font-weight: 800;
    font-variant-numeric: tabular-nums;
  }

  .empty-history {
    padding: 35px 20px;
  }

  .empty-history > span {
    color: var(--text-muted);
    font-size: 25px;
    margin-bottom: 10px;
  }

  .loading {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    min-height: 300px;
    color: var(--text-secondary);
    font-size: 13px;
  }

  .loader {
    width: 30px;
    height: 30px;
    border: 3px solid var(--border);
    border-top-color: var(--accent);
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
    margin-bottom: 14px;
  }

  @keyframes spin {
    to { transform: rotate(360deg); }
  }

  .error-box {
    padding: 20px;
    border: 1px solid rgba(244, 67, 54, 0.25);
    border-radius: 12px;
    color: #ef5350;
    background: rgba(244, 67, 54, 0.06);
    font-size: 13px;
  }

  @media (max-width: 700px) {
    .page-header {
      align-items: flex-start;
    }

    .active-card {
      grid-template-columns: 1fr;
    }

    .game-cover {
      min-height: 180px;
    }

    .cover-overlay {
      background: linear-gradient(0deg, var(--card-bg), transparent 60%);
    }

    .active-info {
      padding: 20px;
    }

    .history-cover {
      width: 82px;
      height: 48px;
    }
  }
</style>
