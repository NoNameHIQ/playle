<script lang="ts">
  import { onMount } from "svelte";
  import {
    getCachedConfig,
    fortniteGetStats,
    fortniteGetShop,
    type FortniteStats,
    type FortniteShop
  } from "$lib/api";
  import { language } from "$lib/store";
  import { t } from "$lib/i18n";

  const tr = (key: Parameters<typeof t>[0]) => t(key, $language);

  type Tab = "stats" | "store";

  let activeTab = $state<Tab>("stats");
  let configured = $state(false);
  let checkingConfig = $state(true);

  let stats = $state<FortniteStats | null>(null);
  let statsLoading = $state(false);
  let statsError = $state("");

  let shop = $state<FortniteShop | null>(null);
  let shopLoading = $state(false);
  let shopError = $state("");
  let shopLoaded = $state(false);
  let showAllShop = $state(false);

  const STORE_LIMIT = 24;
  const visibleItems = $derived(
    showAllShop ? (shop?.items ?? []) : (shop?.items ?? []).slice(0, STORE_LIMIT)
  );
  const hasMoreShop = $derived((shop?.items.length ?? 0) > STORE_LIMIT);

  const modeRows = $derived(
    stats
      ? [
          { key: "overall", label: tr("fortnite.overall"), data: stats.overall },
          { key: "solo", label: tr("fortnite.solo"), data: stats.solo },
          { key: "duo", label: tr("fortnite.duo"), data: stats.duo },
          { key: "squad", label: tr("fortnite.squad"), data: stats.squad }
        ]
      : []
  );

  const mainStats = $derived(stats?.overall ?? stats?.solo ?? stats?.duo ?? stats?.squad ?? null);

  const summaryCards = $derived(
    mainStats
      ? [
          { key: "wins", label: tr("fortnite.wins"), value: formatInt(mainStats.wins) },
          { key: "kills", label: tr("fortnite.kills"), value: formatInt(mainStats.kills) },
          { key: "kd", label: tr("fortnite.kd"), value: formatDecimal(mainStats.kd) },
          { key: "matches", label: tr("fortnite.matches"), value: formatInt(mainStats.matches) },
          { key: "winRate", label: tr("fortnite.winRate"), value: `${formatDecimal(mainStats.winRate, 1)}%` },
          { key: "killsPerMatch", label: tr("fortnite.killsPerMatch"), value: formatDecimal(mainStats.killsPerMatch, 1) },
          { key: "timePlayed", label: tr("fortnite.timePlayed"), value: formatHours(mainStats.minutesPlayed) }
        ]
      : []
  );

  onMount(async () => {
    try {
      const cfg = await getCachedConfig();
      configured = Boolean(cfg.fortnite_username?.trim());
    } catch {
      configured = false;
    }
    checkingConfig = false;

    if (configured) {
      void loadStats();
    } else {
      void loadShop();
    }
  });

  function selectTab(tab: Tab) {
    activeTab = tab;
    if (tab === "stats" && configured && !stats && !statsLoading) {
      void loadStats();
    }
    if (tab === "store" && !shopLoaded && !shopLoading) {
      void loadShop();
    }
  }

  async function loadStats(force = false) {
    if (statsLoading || (stats && !force)) return;

    statsLoading = true;
    statsError = "";

    try {
      stats = await fortniteGetStats();
    } catch (e) {
      statsError = e instanceof Error ? e.message : String(e);
    } finally {
      statsLoading = false;
    }
  }

  async function loadShop(force = false) {
    if (shopLoading || (shopLoaded && !force)) return;

    shopLoading = true;
    shopError = "";

    try {
      shop = await fortniteGetShop();
      shopLoaded = true;
    } catch (e) {
      shopError = e instanceof Error ? e.message : String(e);
    } finally {
      shopLoading = false;
    }
  }

  function formatInt(value: number | null | undefined): string {
    if (value == null) return "—";
    return Math.round(value).toLocaleString();
  }

  function formatDecimal(value: number | null | undefined, digits = 2): string {
    if (value == null) return "—";
    return value.toFixed(digits);
  }

  function formatHours(minutes: number | null | undefined): string {
    if (minutes == null) return "—";
    return `${Math.round(minutes / 60).toLocaleString()}h`;
  }

  function rarityColor(value: string): string {
    switch (value) {
      case "uncommon":
        return "#5cc94a";
      case "rare":
        return "#4a8ff5";
      case "epic":
        return "#b45cf5";
      case "legendary":
        return "#f5a623";
      case "mythic":
        return "#f5d43a";
      case "marvel":
        return "#ed1d24";
      case "dc":
        return "#3f74c9";
      case "starwars":
        return "#1f6fd1";
      case "icon":
        return "#3fd0e8";
      case "gaminglegends":
        return "#7a5cf5";
      default:
        return "#9aa0ad";
    }
  }
</script>

<section class="fn-profile">
  <header class="fn-header">
    <div class="fn-heading">
      <span class="fn-eyebrow">{tr("fortnite.eyebrow")}</span>
      <h2>
        {activeTab === "stats"
          ? tr("fortnite.statsTitle")
          : tr("fortnite.storeTitle")}
      </h2>
      <p>
        {activeTab === "stats"
          ? tr("fortnite.statsSubtitle")
          : tr("fortnite.storeSubtitle")}
      </p>
      {#if activeTab === "stats" && stats}
        <div class="fn-player">
          {#if stats.picture}
            <img class="fn-avatar" src={stats.picture} alt={stats.name} />
          {/if}
          <span class="fn-player-name">{stats.name}</span>
          {#if stats.battlePassLevel != null}
            <span class="fn-level-badge">
              {tr("fortnite.level")}: {formatInt(stats.battlePassLevel)}
            </span>
          {/if}
        </div>
      {/if}
    </div>

    <div class="fn-controls">
      <div class="fn-tabs">
        <button
          type="button"
          class={{ "fn-tab": true, active: activeTab === "stats" }}
          onclick={() => selectTab("stats")}
        >
          {tr("fortnite.statsTab")}
        </button>
        <button
          type="button"
          class={{ "fn-tab": true, active: activeTab === "store" }}
          onclick={() => selectTab("store")}
        >
          {tr("fortnite.storeTab")}
        </button>
      </div>

      {#if activeTab === "stats" && configured}
        <button
          type="button"
          class="fn-refresh"
          onclick={() => loadStats(true)}
          disabled={statsLoading}
        >
          {statsLoading ? "..." : tr("fortnite.refresh")}
        </button>
      {:else if activeTab === "store"}
        <button
          type="button"
          class="fn-refresh"
          onclick={() => loadShop(true)}
          disabled={shopLoading}
        >
          {shopLoading ? "..." : tr("fortnite.refresh")}
        </button>
      {/if}
    </div>
  </header>

  {#if activeTab === "stats"}
    {#if checkingConfig}
      <div class="fn-state">
        <div class="loader"></div>
        <span>{tr("fortnite.loading")}</span>
      </div>
    {:else if !configured}
      <div class="fn-state">
        <span>{tr("fortnite.setupRequired")}</span>
      </div>
    {:else if statsLoading && !stats}
      <div class="fn-state">
        <div class="loader"></div>
        <span>{tr("fortnite.loading")}</span>
      </div>
    {:else if statsError && !stats}
      <div class="fn-error">
        <span>{tr("fortnite.statsError")}: {statsError}</span>
        <button type="button" onclick={() => loadStats(true)}>
          {tr("fortnite.refresh")}
        </button>
      </div>
    {:else if stats}
      {#if statsError}
        <div class="fn-error">
          <span>{tr("fortnite.statsError")}: {statsError}</span>
        </div>
      {/if}

      {#if summaryCards.length > 0}
        <div class="fn-stat-grid">
          {#each summaryCards as card (card.key)}
            <div class="fn-stat-card">
              <span class="fn-stat-label">{card.label}</span>
              <strong class="fn-stat-value">{card.value}</strong>
            </div>
          {/each}
        </div>
      {/if}

      <div class="fn-modes">
        <div class="fn-section-heading">
          <h3>{tr("fortnite.statsTitle")}</h3>
        </div>

        <div class="fn-mode-list">
          {#each modeRows as row (row.key)}
            <div class="fn-mode-row">
              <span class="fn-mode-name">{row.label}</span>
              {#if row.data}
                <div class="fn-mode-values">
                  <span>
                    <small>{tr("fortnite.wins")}</small>
                    <strong>{formatInt(row.data.wins)}</strong>
                  </span>
                  <span>
                    <small>{tr("fortnite.kills")}</small>
                    <strong>{formatInt(row.data.kills)}</strong>
                  </span>
                  <span>
                    <small>{tr("fortnite.kd")}</small>
                    <strong>{formatDecimal(row.data.kd)}</strong>
                  </span>
                  <span>
                    <small>{tr("fortnite.matches")}</small>
                    <strong>{formatInt(row.data.matches)}</strong>
                  </span>
                  <span>
                    <small>{tr("fortnite.winRate")}</small>
                    <strong>{formatDecimal(row.data.winRate, 1)}%</strong>
                  </span>
                </div>
              {:else}
                <span class="fn-mode-empty">—</span>
              {/if}
            </div>
          {/each}
        </div>
      </div>
    {/if}
  {:else}
    {#if shopLoading && !shop}
      <div class="fn-state">
        <div class="loader"></div>
        <span>{tr("fortnite.loading")}</span>
      </div>
    {:else if shopError && !shop}
      <div class="fn-error">
        <span>{tr("fortnite.storeError")}: {shopError}</span>
        <button type="button" onclick={() => loadShop(true)}>
          {tr("fortnite.refresh")}
        </button>
      </div>
    {:else if shop && shop.items.length === 0}
      <div class="fn-state">
        <span>{tr("fortnite.storeEmpty")}</span>
      </div>
    {:else if shop}
      {#if shopError}
        <div class="fn-error">
          <span>{tr("fortnite.storeError")}: {shopError}</span>
        </div>
      {/if}

      <div class="fn-shop-grid">
        {#each visibleItems as item (item.id)}
          <article
            class="fn-shop-card"
            style={`--rarity:${rarityColor(item.rarityValue)}`}
          >
            <div class="fn-shop-image">
              {#if item.featuredImage || item.image}
                <img
                  src={item.featuredImage || item.image || ""}
                  alt={item.name}
                  loading="lazy"
                />
              {/if}
              <span class="fn-rarity">{item.rarity}</span>
            </div>
            <div class="fn-shop-info">
              <strong>{item.name}</strong>
              <small>{item.itemType}</small>
              {#if item.finalPrice != null}
                <div class="fn-price">
                  {#if item.regularPrice != null && item.regularPrice !== item.finalPrice}
                    <s>{item.regularPrice}</s>
                  {/if}
                  <span>
                    {#if shop.vbuckIcon}
                      <img src={shop.vbuckIcon} alt={tr("fortnite.vbucks")} />
                    {/if}
                    {item.finalPrice}
                  </span>
                </div>
              {/if}
            </div>
          </article>
        {/each}
      </div>

      {#if hasMoreShop}
        <button
          type="button"
          class="fn-show-all"
          onclick={() => (showAllShop = !showAllShop)}
        >
          {showAllShop
            ? tr("fortnite.storeShowLess")
            : `${tr("fortnite.storeShowAll")} (${shop.items.length})`}
        </button>
      {/if}
    {/if}
  {/if}
</section>

<style>
  .fn-profile {
    display: flex;
    flex-direction: column;
    gap: 16px;
    width: 100%;
    margin-bottom: 28px;
  }

  .fn-header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 16px;
    padding: 18px 20px;
    border: 1px solid var(--border);
    border-radius: 16px;
    background: var(--surface);
  }

  .fn-eyebrow {
    display: inline-block;
    color: var(--accent);
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 1.6px;
    text-transform: uppercase;
  }

  .fn-heading h2 {
    margin: 4px 0 6px;
    font-size: 22px;
    font-weight: 700;
    color: var(--text);
  }

  .fn-heading p {
    margin: 0;
    color: var(--text-muted);
    font-size: 12px;
  }

  .fn-player {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 10px;
  }

  .fn-avatar {
    width: 24px;
    height: 24px;
    border-radius: 50%;
    object-fit: cover;
    border: 1px solid var(--border);
  }

  .fn-player-name {
    padding: 3px 9px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--hover-bg, rgba(255, 255, 255, 0.04));
    color: var(--text);
    font-size: 12px;
    font-weight: 600;
  }

  .fn-level-badge {
    padding: 3px 9px;
    border-radius: 6px;
    background: color-mix(in srgb, var(--accent) 16%, transparent);
    color: var(--accent);
    font-size: 11px;
    font-weight: 700;
  }

  .fn-controls {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
    justify-content: flex-end;
  }

  .fn-tabs {
    display: inline-flex;
    padding: 3px;
    border: 1px solid var(--border);
    border-radius: 10px;
    background: var(--hover-bg, rgba(255, 255, 255, 0.04));
  }

  .fn-tab {
    padding: 7px 14px;
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--text-muted);
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
    transition: background 0.15s ease, color 0.15s ease;
  }

  .fn-tab.active {
    background: var(--surface);
    color: var(--text);
  }

  .fn-refresh,
  .fn-error button,
  .fn-show-all {
    border: 1px solid var(--border);
    border-radius: 10px;
    background: var(--hover-bg, rgba(255, 255, 255, 0.04));
    color: var(--text);
    font-size: 12px;
    font-weight: 600;
    padding: 9px 15px;
    cursor: pointer;
    transition: border-color 0.15s ease, transform 0.15s ease;
  }

  .fn-refresh:hover:not(:disabled),
  .fn-error button:hover,
  .fn-show-all:hover {
    border-color: var(--accent);
    transform: translateY(-1px);
  }

  .fn-refresh:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .fn-state,
  .fn-error {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 12px;
    min-height: 120px;
    padding: 16px 20px;
    border: 1px solid var(--border);
    border-radius: 14px;
    background: var(--surface);
    color: var(--text-muted);
    font-size: 13px;
    text-align: center;
  }

  .fn-error {
    justify-content: space-between;
    min-height: 0;
    border-color: rgba(237, 104, 104, 0.35);
    background: rgba(237, 104, 104, 0.08);
    color: #ed6868;
    text-align: left;
  }

  .loader {
    width: 18px;
    height: 18px;
    border: 2px solid var(--border);
    border-top-color: var(--accent);
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
  }

  .fn-stat-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
    gap: 12px;
  }

  .fn-stat-card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 14px 16px;
    border: 1px solid var(--border);
    border-radius: 14px;
    background: var(--surface);
  }

  .fn-stat-label {
    color: var(--text-muted);
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.6px;
  }

  .fn-stat-value {
    color: var(--text);
    font-size: 22px;
    font-weight: 700;
  }

  .fn-modes {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .fn-section-heading h3 {
    margin: 0;
    font-size: 16px;
    font-weight: 700;
    color: var(--text);
  }

  .fn-mode-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .fn-mode-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    padding: 12px 16px;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: var(--surface);
    flex-wrap: wrap;
  }

  .fn-mode-name {
    color: var(--text);
    font-size: 13px;
    font-weight: 700;
    min-width: 70px;
  }

  .fn-mode-values {
    display: flex;
    align-items: center;
    gap: 18px;
    flex-wrap: wrap;
  }

  .fn-mode-values span {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .fn-mode-values small {
    color: var(--text-muted);
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .fn-mode-values strong {
    color: var(--text);
    font-size: 13px;
    font-weight: 600;
  }

  .fn-mode-empty {
    color: var(--text-muted);
    font-size: 13px;
  }

  .fn-shop-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
    gap: 12px;
  }

  .fn-shop-card {
    display: flex;
    flex-direction: column;
    overflow: hidden;
    border: 1px solid var(--border);
    border-radius: 14px;
    background: var(--surface);
    transition: border-color 0.15s ease, transform 0.15s ease;
  }

  .fn-shop-card:hover {
    border-color: var(--rarity, var(--accent));
    transform: translateY(-2px);
  }

  .fn-shop-image {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    aspect-ratio: 1 / 1;
    background:
      radial-gradient(
        ellipse at 50% 100%,
        color-mix(in srgb, var(--rarity, #9aa0ad) 35%, transparent),
        transparent 70%
      ),
      color-mix(in srgb, var(--surface) 80%, #000 20%);
  }

  .fn-shop-image img {
    width: 82%;
    height: 82%;
    object-fit: contain;
  }

  .fn-rarity {
    position: absolute;
    top: 8px;
    left: 8px;
    padding: 2px 7px;
    border-radius: 6px;
    background: color-mix(in srgb, var(--rarity, #9aa0ad) 82%, #000 18%);
    color: #fff;
    font-size: 9px;
    font-weight: 800;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .fn-shop-info {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 10px 12px 12px;
  }

  .fn-shop-info strong {
    color: var(--text);
    font-size: 12px;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .fn-shop-info small {
    color: var(--text-muted);
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 0.4px;
  }

  .fn-price {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 4px;
    font-size: 12px;
    font-weight: 700;
    color: var(--text);
  }

  .fn-price s {
    color: var(--text-muted);
    font-weight: 500;
  }

  .fn-price span {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }

  .fn-price img {
    width: 12px;
    height: 12px;
    object-fit: contain;
  }

  .fn-show-all {
    align-self: center;
    margin-top: 4px;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  @media (max-width: 650px) {
    .fn-header {
      flex-direction: column;
    }

    .fn-controls {
      justify-content: flex-start;
    }
  }
</style>
