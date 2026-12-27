
<script lang="ts">
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import {
    getWishlist,
    removeFromWishlist,
    getGameDetails,
    type WishlistEntry,
  } from "$lib/api";
  import { setWishlistState } from "$lib/store";
  import { language } from "$lib/store";
  import { t } from "$lib/i18n";

  let items = $state<WishlistEntry[]>([]);
  let loading = $state(true);
  let refreshing = $state<Set<number>>(new Set());

  onMount(async () => {
    try {
      items = await getWishlist();
      setWishlistState(items);

      // Refresh prices for all items in background
      for (const item of items) {
        refreshPrice(item.app_id);
      }
    } finally {
      loading = false;
    }
  });

  async function refreshPrice(appId: number) {
    refreshing.add(appId);
    refreshing = refreshing;

    try {
      const details = await getGameDetails(appId);

      items = items.map((it) =>
        it.app_id === appId
          ? {
              ...it,
              price: details.price,
              discount_percent: details.discount_percent,
              header_image: details.header_image ?? it.header_image,
            }
          : it
      );

      setWishlistState(items);
    } catch {}

    refreshing.delete(appId);
    refreshing = refreshing;
  }

  async function remove(appId: number) {
    items = await removeFromWishlist(appId);
    setWishlistState(items);
  }

  function openGame(appId: number) {
    goto(`/game/${appId}`);
  }
</script>

<div class="wishlist">
  <div class="header">
    <h1>{t("wishlist.title", $language)}</h1>
    <span class="count">
      {items.length} {t(items.length === 1 ? "wishlist.game" : "wishlist.games", $language)}
    </span>
  </div>

  {#if loading}
    <div class="loading">{t("wishlist.loading", $language)}</div>
  {:else if items.length === 0}
    <div class="empty">
      <p>{t("wishlist.empty", $language)}</p>
      <a href="/" class="cta">{t("wishlist.discover", $language)} →</a>
    </div>
  {:else}
    <div class="list">
      {#each items as item (item.app_id)}
        <div
          class="row"
          onclick={() => openGame(item.app_id)}
          onkeydown={(e) => e.key === "Enter" && openGame(item.app_id)}
          role="button"
          tabindex="0"
        >
          <div class="thumb">
            {#if item.header_image}
              <img
                src={item.header_image}
                alt={item.name}
                loading="lazy"
              />
            {:else}
              <div class="placeholder">🎮</div>
            {/if}
          </div>

          <div class="info">
            <div class="name">{item.name}</div>

            <div class="meta">
              {#if item.price}
                <span class="price">{item.price}</span>
              {/if}

              {#if item.discount_percent && item.discount_percent > 0}
                <span class="discount">
                  -{item.discount_percent}%
                </span>
              {/if}

              {#if refreshing.has(item.app_id)}
                <span class="refreshing">
                  {t("wishlist.checkingPrice", $language)}
                </span>
              {/if}
            </div>
          </div>

          <button
            class="remove-btn"
            onclick={(e) => {
              e.stopPropagation();
              remove(item.app_id);
            }}
            title={t("wishlist.remove", $language)}
            aria-label={`${t("wishlist.remove", $language)} ${item.name}`}
          >
            ✕
          </button>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .wishlist {
    max-width: 900px;
  }

  .header {
    display: flex;
    align-items: baseline;
    gap: 12px;
    margin-bottom: 24px;
  }

  h1 {
    font-size: 28px;
    font-weight: 700;
    margin: 0;
    color: var(--text);
  }

  .count {
    color: var(--text-secondary);
    font-size: 14px;
  }

  .list {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 16px;
    background: var(--card-bg);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 12px;
    cursor: pointer;
    transition:
      border-color 0.15s,
      transform 0.15s,
      background 0.15s;
  }

  .row:hover {
    border-color: var(--accent);
    background: var(--hover-bg);
    transform: translateX(4px);
  }

  .thumb {
    width: 120px;
    height: 68px;
    border-radius: 8px;
    overflow: hidden;
    flex-shrink: 0;
    background: var(--hover-bg);
  }

  .thumb img {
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
    font-size: 24px;
    color: var(--text-muted);
  }

  .info {
    flex: 1;
    min-width: 0;
  }

  .name {
    font-size: 15px;
    font-weight: 600;
    color: var(--text);
    margin-bottom: 4px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .meta {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .price {
    font-size: 13px;
    font-weight: 600;
    color: var(--accent-text);
  }

  .discount {
    font-size: 12px;
    font-weight: 700;
    color: #66bb6a;
  }

  .refreshing {
    font-size: 11px;
    color: var(--text-muted);
    font-style: italic;
  }

  .remove-btn {
    width: 32px;
    height: 32px;
    border-radius: 6px;
    border: none;
    background: transparent;
    color: var(--text-secondary);
    font-size: 14px;
    cursor: pointer;
    transition:
      background 0.15s,
      color 0.15s;
    flex-shrink: 0;
  }

  .remove-btn:hover {
    background: #f4433622;
    color: #ef5350;
  }

  .loading,
  .empty {
    text-align: center;
    padding: 60px 20px;
    color: var(--text-secondary);
    font-size: 15px;
  }

  .empty p {
    margin-bottom: 16px;
  }

  .cta {
    color: var(--accent-text);
    text-decoration: none;
    font-weight: 600;
  }

  .cta:hover {
    color: var(--accent-hover);
    text-decoration: underline;
  }

  @media (max-width: 600px) {
    .row {
      gap: 10px;
      padding: 10px;
    }

    .thumb {
      width: 90px;
      height: 51px;
    }

    .name {
      font-size: 13px;
    }

    .remove-btn {
      width: 28px;
      height: 28px;
    }
  }
</style>
