
<script lang="ts">
  import type { UggRankResponse } from "$lib/types/ugg";

  type RankEntry = NonNullable<
    UggRankResponse["getSummonerRankSnapshots"]
  >[number];

  let {
    label,
    rank
  }: {
    label: string;
    rank: RankEntry | null;
  } = $props();

  function formatRank(tier: string, division: string) {
    return `${tier} ${division}`.replace("UNRANKED", "Unranked");
  }

  function formatDate(timestamp: number) {
    return new Date(timestamp * 1000).toLocaleDateString();
  }

  function getWinRate(wins: number, losses: number) {
    const total = wins + losses;
    return total ? Math.round((wins / total) * 100) : 0;
  }

  function getRankIcon(tier: string) {
    return `https://cdn.communitydragon.org/latest/rank/${tier.toLowerCase()}`;
  }
</script>

<article class="rank-card">
  <span class="rank-label">{label}</span>

  {#if rank}
    <div class="rank-emblem-wrapper">
      <img
        class="rank-emblem"
        src={getRankIcon(rank.tier)}
        alt={`${rank.tier} emblem`}
        onerror={(event) => {
          (event.currentTarget as HTMLImageElement).hidden = true;
        }}
      />
    </div>

    <h3>{formatRank(rank.tier, rank.rank)}</h3>
    <div class="rank-lp">{rank.lp} LP</div>

    <div class="rank-record">
      <span class="wins">{rank.wins}W</span>
      <span class="losses">{rank.losses}L</span>
      <span>{getWinRate(rank.wins, rank.losses)}% WR</span>
    </div>

    <div class="winrate-track">
      <div
        class="winrate-fill"
        style={`width: ${getWinRate(rank.wins, rank.losses)}%`}
      ></div>
    </div>

    <span class="rank-updated">
      Updated {formatDate(rank.insertedAt)}
    </span>
  {:else}
    <h3>Unranked</h3>
    <span class="rank-updated">No ranked data available</span>
  {/if}
</article>

<style>
  .rank-card {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 18px 20px;
    border: 1px solid var(--border);
    border-radius: 16px;
    background: var(--surface);
    transition: border-color 0.15s ease, transform 0.15s ease;
  }

  .rank-card:hover {
    border-color: color-mix(in srgb, var(--accent) 45%, var(--border));
    transform: translateY(-2px);
  }

  .rank-label {
    color: var(--text-muted);
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.6px;
    text-transform: uppercase;
  }

  .rank-emblem-wrapper {
    width: 96px;
    height: 96px;
    margin: 2px 0;
    overflow: hidden;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .rank-emblem {
    width: 100%;
    height: 100%;
    object-fit: contain;
    transform: scale(5);
    transform-origin: center;
    flex-shrink: 0;
  }

  .rank-card h3 {
    margin: 0;
    font-size: 20px;
    font-weight: 700;
    text-transform: capitalize;
    color: var(--text);
  }

  .rank-lp {
    color: var(--accent);
    font-size: 14px;
    font-weight: 700;
  }

  .rank-record {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 12px;
    font-weight: 600;
    color: var(--text-muted);
  }

  .wins {
    color: #35c77b;
  }

  .losses {
    color: #ed6868;
  }

  .winrate-track {
    height: 6px;
    overflow: hidden;
    border-radius: 999px;
    background: var(--border);
  }

  .winrate-fill {
    height: 100%;
    border-radius: inherit;
    background: linear-gradient(90deg, #2fb36d, #48e08e);
    transition: width 0.3s ease;
  }

  .rank-updated {
    margin-top: 4px;
    color: var(--text-muted);
    font-size: 11px;
  }
</style>
