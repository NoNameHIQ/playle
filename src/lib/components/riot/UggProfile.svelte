
<script lang="ts">
  import { onMount } from "svelte";
  import { getConfig } from "$lib/api";
  import {
    uggGetRankSnapshots,
    uggLiveGameExists,
    uggGetMatchHistory
  } from "$lib/api";
  import UggMatchCard from "./UggMatchCard.svelte";
  import UggMatchDetailsModal from "./UggMatchDetailsModal.svelte";
  import LiquidGlass from "$lib/uix/LiquidGlass.svelte";
  import UggRankCard from "./UggRankCard.svelte";
  import { material } from "$lib/store";
  import type {
    UggRankResponse,
    UggMatchHistoryResponse,
    UggMatch
  } from "$lib/types/ugg";

  let loading = $state(false);
  let error = $state("");

  let riotId = $state("");
  let ranks = $state<UggRankResponse | null>(null);
  let liveGame = $state(false);
  let matches = $state<UggMatchHistoryResponse | null>(null);

  let loaded = $state(false);
  let domMaterial = $state<string | undefined>(undefined);
  let selectedMatch = $state<UggMatch | null>(null);
    
  type ChampionInfo = {
    name: string;
    image: string;
  };

  type MatchEntry = NonNullable<
    NonNullable<
      UggMatchHistoryResponse["fetchPlayerMatchSummaries"]
    >["matchSummaries"]
  >[number];

  let champions = $state<Record<number, ChampionInfo>>({});

  const isLiquidGlass = $derived(
    ($material || domMaterial) === "liquid-glass"
  );

  async function loadChampions() {
    const versionsResponse = await fetch(
      "https://ddragon.leagueoflegends.com/api/versions.json"
    );

    if (!versionsResponse.ok) {
      throw new Error("Failed to load Data Dragon version.");
    }

    const versions: string[] = await versionsResponse.json();
    const version = versions[0];

    if (!version) {
      throw new Error("Could not determine Data Dragon version.");
    }

    const response = await fetch(
      `https://ddragon.leagueoflegends.com/cdn/${version}/data/en_US/champion.json`
    );

    if (!response.ok) {
      throw new Error("Failed to load champion data.");
    }

    const result = await response.json();
    const mapped: Record<number, ChampionInfo> = {};

    for (const champion of Object.values(result.data) as any[]) {
      mapped[Number(champion.key)] = {
        name: champion.name,
        image: `https://ddragon.leagueoflegends.com/cdn/${version}/img/champion/${champion.image.full}`
      };
    }

    champions = mapped;
  }

  async function loadProfile(force = false) {
    if (loading || (loaded && !force)) return;

    loading = true;
    error = "";

    try {
      const config = await getConfig();

      const name = config.riot_user_name?.trim();
      const tag = config.riot_tag_line?.trim();

      if (!name || !tag) {
        throw new Error("Set your Riot ID in PLAYLE Settings.");
      }

      riotId = `${name}#${tag}`;

      const results = await Promise.allSettled([
        uggGetRankSnapshots([420, 440]),
        uggLiveGameExists(),
        uggGetMatchHistory([26, 25], 1),
        loadChampions()
      ]);

      const [rankResult, liveResult, matchResult, championResult] = results;

      if (rankResult.status === "rejected") {
        throw rankResult.reason;
      }

      if (liveResult.status === "rejected") {
        throw liveResult.reason;
      }

      if (matchResult.status === "rejected") {
        throw matchResult.reason;
      }

      ranks = rankResult.value;
      liveGame = liveResult.value;
      matches = matchResult.value;

      if (championResult.status === "rejected") {
        console.error("Champion data error:", championResult.reason);
      }

      loaded = true;
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      loading = false;
    }
  }

  function getKda(kills: number, deaths: number, assists: number) {
    return ((kills + assists) / Math.max(deaths, 1)).toFixed(2);
  }

  function formatDuration(seconds: number) {
    const minutes = Math.floor(seconds / 60);
    return `${minutes}m`;
  }

  const getRankForQueue = (queueId: number) =>
    ranks?.getSummonerRankSnapshots
      ?.filter((rank) => rank.queueId === queueId)
      .sort((a, b) => b.insertedAt - a.insertedAt)[0] ?? null;

  const soloRank = $derived(getRankForQueue(420));
  const flexRank = $derived(getRankForQueue(440));

  const matchList = $derived(
    matches?.fetchPlayerMatchSummaries?.matchSummaries ?? []
  );

  const INITIAL_MATCH_LIMIT = 5;
  let showAllMatches = $state(false);

  const visibleMatches = $derived(
    showAllMatches
      ? matchList
      : matchList.slice(0, INITIAL_MATCH_LIMIT)
  );

  const hasMoreMatches = $derived(
    matchList.length > INITIAL_MATCH_LIMIT
  );

  onMount(() => {
    domMaterial = document.documentElement.dataset.material;

    const observer = new MutationObserver(() => {
      domMaterial = document.documentElement.dataset.material;
    });

    observer.observe(document.documentElement, {
      attributes: true,
      attributeFilter: ["data-material"]
    });

    return () => observer.disconnect();
  });

  $effect(() => {
    void loadProfile();
  });
</script>

{#snippet headerContent()}
  <header class="ugg-header">
    <div>
      <span class="ugg-eyebrow">LEAGUE OF LEGENDS</span>
      <h2>U.GG Profile</h2>
      <div class="riot-id">{riotId}</div>
      <p>Ranked stats and recent matches</p>
    </div>

    <button
      class="refresh-button"
      onclick={() => loadProfile(true)}
      disabled={loading}
      aria-label="Refresh profile"
    >
      {loading ? "Loading..." : "Refresh"}
    </button>
  </header>
{/snippet}

<section class="ugg-profile">
  {#if isLiquidGlass}
    <LiquidGlass
      border={0.015}
      radius={16}
      aberration={4}
      dim={0.055}
      frost={0.025}
      containerClass="ugg-glass-surface"
      class="ugg-glass-content"
    >
      {@render headerContent()}
    </LiquidGlass>
  {:else}
    <div class="ugg-glass-surface">
      {@render headerContent()}
    </div>
  {/if}

  {#if loading && !loaded}
    <div class="ugg-state">
      <div class="loader"></div>
      <span>Loading U.GG profile...</span>
    </div>
  {:else if error}
    <div class="ugg-error">
      <span>{error}</span>
      <button onclick={() => loadProfile(true)}>Try again</button>
    </div>
  {:else}
    <div class="live-status">
      <span class={{
        "status-dot": true,
        active: liveGame
      }}></span>

      {liveGame
        ? "Currently in a game"
        : "Not currently in a game"}
    </div>

    <div class="rank-grid">
      {#each [
        { label: "Solo / Duo", rank: soloRank },
        { label: "Flex", rank: flexRank }
      ] as item}
        {#if isLiquidGlass}
          <LiquidGlass
            border={0.015}
            radius={16}
            aberration={4}
            dim={0.045}
            frost={0.02}
            containerClass="rank-glass-surface"
            class="ugg-glass-content"
          >
            <UggRankCard
              label={item.label}
              rank={item.rank}
            />
          </LiquidGlass>
        {:else}
          <div class="rank-glass-surface">
            <UggRankCard
              label={item.label}
              rank={item.rank}
            />
          </div>
        {/if}
      {/each}
    </div>

    <div class="matches-section">
      <div class="section-heading">
        <h3>Recent Matches</h3>

        {#if matches?.fetchPlayerMatchSummaries}
          <span>
            {matches.fetchPlayerMatchSummaries.totalNumMatches} matches
          </span>
        {/if}
      </div>

      <div class={{
        "matches-panel": true,
        "is-glass": isLiquidGlass
      }}>
        {#if matchList.length === 0}
          <div class="empty-state">No matches found.</div>
        {:else}
          <div class="match-list">
            {#each visibleMatches as match}
              <UggMatchCard
               {match}
                champion={champions[match.championId]}
                onclick={() => (selectedMatch = match)}
                />
            {/each}
          </div>

          {#if hasMoreMatches}
            <button
              type="button"
              class="matches-expand-button"
              onclick={() => (showAllMatches = !showAllMatches)}
            >
              {showAllMatches
                ? "Show less"
                : `Show all (${matchList.length})`}
            </button>
          {/if}
        {/if}
      </div>
    </div>
  {/if}
  {#if selectedMatch}
    <UggMatchDetailsModal
        match={selectedMatch}
        {champions}
        onclose={() => (selectedMatch = null)}
    />
    {/if}
</section>

<style>
  .ugg-profile {
    display: flex;
    flex-direction: column;
    gap: 20px;
    width: 100%;
  }

  :global(.ugg-glass-content) {
    width: 100%;
  }

  .ugg-glass-surface,
  .rank-glass-surface {
    border-radius: 16px;
  }

  .ugg-header,
  .section-heading {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
  }

  .ugg-header {
    padding: 18px 20px;
    border: 1px solid var(--border);
    border-radius: 16px;
    background: var(--surface);
  }

  .ugg-eyebrow {
    display: inline-block;
    color: var(--accent);
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 1.6px;
    text-transform: uppercase;
  }

  .ugg-header h2 {
    margin: 4px 0 6px;
    font-size: 22px;
    font-weight: 700;
    color: var(--text);
  }

  .riot-id {
    display: inline-flex;
    align-items: center;
    margin-bottom: 6px;
    padding: 3px 9px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--hover-bg, rgba(255, 255, 255, 0.04));
    color: var(--text);
    font-size: 12px;
    font-weight: 600;
    letter-spacing: 0.2px;
  }

  .ugg-header p {
    margin: 0;
    color: var(--text-muted);
    font-size: 12px;
  }

  .refresh-button,
  .ugg-error button {
    border: 1px solid var(--border);
    border-radius: 10px;
    background: var(--hover-bg, rgba(255, 255, 255, 0.04));
    color: var(--text);
    font-size: 12px;
    font-weight: 600;
    padding: 9px 15px;
    cursor: pointer;
    transition: border-color 0.15s ease,
      background 0.15s ease,
      transform 0.15s ease;
  }

  .refresh-button:hover:not(:disabled),
  .ugg-error button:hover:not(:disabled) {
    border-color: var(--accent);
    transform: translateY(-1px);
  }

  button:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .live-status {
    display: inline-flex;
    align-items: center;
    align-self: flex-start;
    gap: 9px;
    padding: 7px 12px;
    border: 1px solid var(--border);
    border-radius: 999px;
    background: var(--surface);
    color: var(--text-muted);
    font-size: 12px;
    font-weight: 500;
  }

  .status-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--text-muted);
  }

  .status-dot.active {
    background: #35c77b;
    box-shadow: 0 0 10px #35c77b99;
  }

  .rank-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 14px;
  }

  .matches-section {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .section-heading h3 {
    margin: 0;
    font-size: 16px;
    font-weight: 700;
    color: var(--text);
  }

  .section-heading span {
    color: var(--text-muted);
    font-size: 12px;
  }

  .match-list {
    display: flex;
    flex-direction: column;
    gap: 9px;
  }

  .ugg-state,
  .empty-state {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 12px;
    min-height: 130px;
    border: 1px solid var(--border);
    border-radius: 14px;
    background: var(--surface);
    color: var(--text-muted);
    font-size: 13px;
  }

  .loader {
    width: 18px;
    height: 18px;
    border: 2px solid var(--border);
    border-top-color: var(--accent);
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
  }

  .ugg-error {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 15px 18px;
    border: 1px solid rgba(237, 104, 104, 0.35);
    border-radius: 12px;
    background: rgba(237, 104, 104, 0.08);
    color: #ed6868;
    font-size: 12px;
  }

  .matches-panel {
    padding: 12px;
    border: 1px solid var(--border);
    border-radius: 16px;
    background: color-mix(in srgb, var(--surface) 84%, #000 16%);
  }

  .matches-panel.is-glass {
    background: color-mix(in srgb, var(--surface) 58%, transparent);
    backdrop-filter: blur(12px);
    -webkit-backdrop-filter: blur(12px);
    border-color: color-mix(in srgb, var(--border) 80%, transparent);
  }

  .matches-panel .empty-state {
    min-height: 96px;
    border: none;
    background: transparent;
  }

  .matches-expand-button {
    width: 100%;
    margin-top: 10px;
    padding: 9px 14px;
    border: 1px solid var(--border);
    border-radius: 10px;
    background: var(--hover-bg, rgba(255, 255, 255, 0.04));
    color: var(--text);
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
    transition: border-color 0.15s ease,
      background 0.15s ease;
  }

  .matches-expand-button:hover {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 12%, var(--surface));
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  @media (max-width: 650px) {
    .rank-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
