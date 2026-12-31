<script lang="ts">
  import { getQueueNameFromMatch, type UggMatch } from "$lib/types/ugg";

  type ChampionInfo = {
    name: string;
    image: string;
  };

  let {
    match,
    champion,
    onclick
  }: {
    match: UggMatch;
    champion: ChampionInfo | undefined;
    onclick: () => void;
  } = $props();

  const kda = $derived(
    (
        (match.kills + match.assists) /
        Math.max(match.deaths, 1)
    ).toFixed(2)
    );

  function formatDuration(seconds: number) {
    const minutes = Math.floor(seconds / 60);
    const remaining = seconds % 60;

    return `${minutes}:${String(remaining).padStart(2, "0")}`;
  }
</script>

<button
  type="button"
  class={{
    "match-card": true,
    win: match.win,
    loss: !match.win
  }}
  onclick={onclick}
>
  <div class="match-result">
    <strong>{match.win ? "VICTORY" : "DEFEAT"}</strong>
    <span>{getQueueNameFromMatch(match.queueType)}</span>
    <span>{formatDuration(match.matchDuration)}</span>
  </div>

  <div class="match-champion">
    {#if champion}
      <img src={champion.image} alt={champion.name} />
      <strong>{champion.name}</strong>
    {:else}
      <div class="champion-placeholder">
        {match.championId}
      </div>
      <strong>Champion #{match.championId}</strong>
    {/if}

    <span>Level {match.level}</span>
  </div>

  <div class="match-kda">
    <strong>
      {match.kills} / {match.deaths} / {match.assists}
    </strong>
    <span>{kda} KDA</span>
  </div>

  <div class="match-details">
    <span>{match.cs} CS</span>
    <span>{match.gold.toLocaleString()} Gold</span>
  </div>

  <span class="open-indicator">View details ↗</span>
</button>

<style>
  .match-card {
    position: relative;
    width: 100%;
    display: grid;
    grid-template-columns: 1.05fr 1.35fr 0.95fr 0.7fr;
    align-items: center;
    gap: 14px;
    padding: 14px 16px;
    border: 1px solid var(--border);
    border-left: 3px solid #ed6868;
    border-radius: 12px;
    background: linear-gradient(
      90deg,
      rgba(237, 104, 104, 0.07),
      var(--surface) 38%
    );
    color: var(--text);
    text-align: left;
    font: inherit;
    cursor: pointer;
    transition:
      transform 0.15s ease,
      border-color 0.15s ease,
      background 0.15s ease;
  }

  .match-card.win {
    border-left-color: #35c77b;
    background: linear-gradient(
      90deg,
      rgba(53, 199, 123, 0.08),
      var(--surface) 38%
    );
  }

  .match-card:hover {
    transform: translateY(-2px);
    border-color: color-mix(
      in srgb,
      var(--accent) 45%,
      var(--border)
    );
  }

  .match-result,
  .match-kda,
  .match-details {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }

  .match-result strong {
    font-size: 11px;
    font-weight: 800;
    letter-spacing: 0.6px;
  }

  .match-card.win .match-result strong {
    color: #35c77b;
  }

  .match-card.loss .match-result strong {
    color: #ed6868;
  }

  .match-card span {
    color: var(--text-muted);
    font-size: 11px;
  }

  .match-champion {
    display: grid;
    grid-template-columns: 42px minmax(0, 1fr);
    grid-template-rows: auto auto;
    column-gap: 11px;
    row-gap: 2px;
    align-items: center;
    min-width: 0;
  }
  .match-card:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 3px;
    }

  .match-champion img,
  .champion-placeholder {
    grid-row: 1 / 3;
    width: 42px;
    height: 42px;
    border: 1px solid var(--border);
    border-radius: 10px;
  }

  .match-champion img {
    object-fit: cover;
  }

  .champion-placeholder {
    display: grid;
    place-items: center;
    color: var(--text-muted);
    font-size: 11px;
  }

  .match-champion strong {
    grid-column: 2;
    overflow: hidden;
    color: var(--text);
    font-size: 13px;
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .match-champion span {
    grid-column: 2;
  }

  .match-kda strong {
    color: var(--text);
    font-size: 13px;
    font-weight: 700;
  }

  .match-details {
    text-align: right;
  }

  .open-indicator {
    position: absolute;
    right: 12px;
    bottom: 5px;
    opacity: 0;
    font-size: 9px !important;
    transition: opacity 0.15s ease;
  }

  .match-card:hover .open-indicator {
    opacity: 1;
  }

  @media (max-width: 650px) {
    .match-card {
        grid-template-columns: 1fr 1fr;
        row-gap: 12px;
    }

    .match-result {
        grid-column: 1;
    }

    .match-champion {
        grid-column: 2;
    }

    .match-kda {
        grid-column: 1;
    }

    .match-details {
        grid-column: 2;
        text-align: right;
    }

    .open-indicator {
        display: none;
    }
  }
</style>