<script lang="ts">
  import type { GameSummary } from "../api";
  import { language } from "../store";

  let { game, onclick }: {
    game: GameSummary & { installed?: boolean };
    onclick?: () => void;
  } = $props();

  function handleClick() {
    onclick?.();
  }

  function scoreClass(score: string): string {
    const n = +score;
    if (n >= 75) return "score green";
    if (n >= 50) return "score yellow";
    return "score red";
  }

  function formatRegionPrice(rawPrice: string): string {
    const trimmed = rawPrice.trim();
    if (!trimmed) return "";

    if (/^(free|free to play|бесплатно|darmowe|za darmo)$/i.test(trimmed)) {
      if ($language === "ru") return "Бесплатно";
      if ($language === "pl") return "Za darmo";
      return "Free";
    }

    return trimmed;
  }

  const displayPrice = $derived(
    game.price ? formatRegionPrice(game.price) : null
  );
</script>

<div
  class="card"
  onclick={handleClick}
  role="button"
  tabindex="0"
  onkeydown={(e) => e.key === "Enter" && handleClick()}
>
  <div class="image-wrap">
    {#if game.header_image}
      <img src={game.header_image} alt={game.name} loading="lazy" />
    {:else}
      <div class="placeholder">🎮</div>
    {/if}

    {#if game.installed}
      <span class="installed">INSTALLED</span>
    {/if}

    {#if game.discount_percent && game.discount_percent > 0}
      <span class="discount">-{game.discount_percent}%</span>
    {/if}
  </div>

  <div class="info">
    <div class="name">{game.name}</div>

    <div class="meta">
      {#if displayPrice}
        <span class="price">{displayPrice}</span>
      {/if}

      {#if game.metacritic_score}
        <span class={scoreClass(game.metacritic_score)}>
          {game.metacritic_score}
        </span>
      {/if}
    </div>
  </div>
</div>

<style>
  .card {
    background: var(--card-bg);
    border-radius: 12px;
    overflow: hidden;
    cursor: pointer;
    transition: transform 0.15s, box-shadow 0.15s, border-color 0.15s;
    border: 1px solid var(--border);
  }

  .card:hover {
    transform: translateY(-3px);
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.2);
    border-color: var(--accent);
  }

  .image-wrap {
    position: relative;
    width: 100%;
    aspect-ratio: 16 / 9;
    background: var(--hover-bg);
    overflow: hidden;
  }

  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .placeholder {
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 40px;
    color: var(--text-muted);
  }

  .installed {
    position: absolute;
    top: 8px;
    left: 8px;
    background: rgba(20, 20, 20, 0.85);
    color: #8be9a0;
    border: 1px solid rgba(139, 233, 160, 0.35);
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 0.7px;
    padding: 4px 7px;
    border-radius: 5px;
    backdrop-filter: blur(6px);
  }

  .discount {
    position: absolute;
    top: 8px;
    right: 8px;
    background: #4caf50;
    color: #fff;
    font-size: 11px;
    font-weight: 700;
    padding: 3px 7px;
    border-radius: 4px;
  }

  .info {
    padding: 10px 12px 12px;
  }

  .name {
    font-size: 13px;
    font-weight: 600;
    color: var(--text);
    margin-bottom: 6px;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    line-height: 1.3;
    min-height: 34px;
  }

  .meta {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .price {
    font-size: 13px;
    font-weight: 600;
    color: var(--accent-text);
  }

  .score {
    font-size: 11px;
    font-weight: 700;
    padding: 2px 6px;
    border-radius: 4px;
    background: var(--hover-bg);
    color: var(--text-secondary);
  }

  .score.green {
    background: #4caf5022;
    color: #66bb6a;
  }

  .score.yellow {
    background: #ff980022;
    color: #ffa726;
  }

  .score.red {
    background: #f4433622;
    color: #ef5350;
  }
</style>