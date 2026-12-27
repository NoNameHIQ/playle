<script lang="ts">
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import {
    getWishlist,
    removeFromWishlist,
    getGameDetails,
    type WishlistEntry,
  } from "$lib/api";
  import { setWishlistState, language } from "$lib/store";
  import { t } from "$lib/i18n";

  type SortMode = "added" | "name" | "price" | "discount";

  let items = $state<WishlistEntry[]>([]);
  let loading = $state(true);
  let loadError = $state(false);
  let refreshing = $state<Set<number>>(new Set());
  let removing = $state<Set<number>>(new Set());

  let sortBy = $state<SortMode>("added");
  let search = $state("");

  let filteredItems = $derived.by(() => {
    let result = items.filter((item) =>
      item.name.toLowerCase().includes(search.toLowerCase())
    );

    if (sortBy === "name") {
      result = [...result].sort((a, b) =>
        a.name.localeCompare(b.name)
      );
    }

    if (sortBy === "discount") {
      result = [...result].sort(
        (a, b) =>
          (b.discount_percent ?? 0) - (a.discount_percent ?? 0)
      );
    }

    if (sortBy === "price") {
      result = [...result].sort((a, b) => {
        return getNumericPrice(a.price) - getNumericPrice(b.price);
      });
    }

    return result;
  });

  let discountedCount = $derived(
    items.filter((item) => (item.discount_percent ?? 0) > 0).length
  );

  function getNumericPrice(value: string | null | undefined): number {
    if (!value) return Infinity;

    const normalized = value
      .replace(/\s/g, "")
      .replace(",", ".")
      .replace(/[^\d.]/g, "");

    const parsed = Number(normalized);
    return Number.isFinite(parsed) ? parsed : Infinity;
  }

  onMount(async () => {
    try {
      items = await getWishlist();
      setWishlistState(items);

      for (const item of items) {
        void refreshPrice(item.app_id);
      }
    } catch (e) {
      console.error("Failed to load wishlist:", e);
      loadError = true;
    } finally {
      loading = false;
    }
  });

  async function refreshPrice(appId: number) {
    refreshing.add(appId);
    refreshing = refreshing;

    try {
      const details = await getGameDetails(appId);

      items = items.map((item) =>
        item.app_id === appId
          ? {
              ...item,
              price: details.price,
              discount_percent: details.discount_percent,
              header_image: details.header_image ?? item.header_image,
            }
          : item
      );

      setWishlistState(items);
    } catch {
      // Keep cached wishlist data if Steam is unavailable.
    } finally {
      refreshing.delete(appId);
      refreshing = refreshing;
    }
  }

  async function remove(appId: number) {
    if (removing.has(appId)) return;

    removing.add(appId);
    removing = removing;

    try {
      items = await removeFromWishlist(appId);
      setWishlistState(items);
    } catch (e) {
      console.error("Failed to remove wishlist item:", e);
    } finally {
      removing.delete(appId);
      removing = removing;
    }
  }

  function openGame(appId: number) {
    goto(`/game/${appId}`);
  }

  function hideImage(e: Event) {
    (e.currentTarget as HTMLImageElement).style.display = "none";
  }
</script>

<svelte:head>
  <title>Wishlist — PLAYLE</title>
</svelte:head>

<div class="wishlist">
  <header class="page-header">
    <div class="heading">
      <div class="eyebrow">
        <span class="eyebrow-dot"></span>
        {t("wishlist.eyebrow", $language)}
      </div>

      <h1>{t("wishlist.title", $language)}</h1>

      <p class="subtitle">
        {t("wishlist.subtitle", $language)}
      </p>
    </div>

    <div class="header-count">
      <span class="count-number">{items.length}</span>
      <span class="count-label">{t("wishlist.saved", $language)}</span>
    </div>
  </header>

  {#if !loading && !loadError && items.length > 0}
    <section class="overview">
      <div class="overview-item">
        <div class="overview-icon">♡</div>
        <div class="overview-text">
          <span class="overview-value">{items.length}</span>
          <span class="overview-label">
            {t("wishlist.inWishlist", $language)}
          </span>
        </div>
      </div>

      <div class="overview-divider"></div>

      <div class="overview-item">
        <div class="overview-icon sale">%</div>
        <div class="overview-text">
          <span class="overview-value">{discountedCount}</span>
          <span class="overview-label">
            {t("wishlist.onSale", $language)}
          </span>
        </div>
      </div>

      <div class="overview-divider"></div>

      <div class="overview-item">
        <div class="overview-icon">↻</div>
        <div class="overview-text">
          <span class="overview-value">{refreshing.size}</span>
          <span class="overview-label">
            {t("wishlist.updating", $language)}
          </span>
        </div>
      </div>
    </section>
  {/if}

  {#if loading}
    <div class="loading-state">
      <div class="loader"></div>
      <span>{t("wishlist.loading", $language)}</span>
    </div>

  {:else if loadError}
    <div class="empty-state">
      <div class="empty-icon">!</div>
      <h2>{t("common.error", $language)}</h2>
      <button class="discover-button" onclick={() => goto("/")}>
        {t("common.back", $language)}
      </button>
    </div>

  {:else if items.length === 0}
    <section class="empty-state">
      <div class="empty-icon">♡</div>
      <h2>{t("wishlist.empty", $language)}</h2>
      <p>{t("wishlist.emptyHint", $language)}</p>

      <a href="/" class="discover-button">
        {t("wishlist.discover", $language)}
        <span>↗</span>
      </a>
    </section>

  {:else}
    <section class="wishlist-content">
      <div class="toolbar">
        <div class="search">
          <span class="search-icon">⌕</span>

          <input
            bind:value={search}
            placeholder={t("wishlist.search", $language)}
          />

          {#if search}
            <button
              class="clear-search"
              onclick={() => (search = "")}
              title={t("wishlist.clearSearch", $language)}
            >
              ×
            </button>
          {/if}
        </div>

        <div class="sort-control">
          <span>{t("wishlist.sortBy", $language)}</span>

          <select bind:value={sortBy}>
            <option value="added">
              {t("wishlist.recentlyAdded", $language)}
            </option>
            <option value="name">
              {t("wishlist.name", $language)}
            </option>
            <option value="price">
              {t("wishlist.price", $language)}
            </option>
            <option value="discount">
              {t("wishlist.discount", $language)}
            </option>
          </select>
        </div>
      </div>

      <div class="list-header">
        <span>{t("wishlist.gameColumn", $language)}</span>
        <span>{t("wishlist.priceColumn", $language)}</span>
        <span></span>
      </div>

      <div class="list">
        {#each filteredItems as item (item.app_id)}
          <article class="game-row">
            <button
              class="game-main"
              onclick={() => openGame(item.app_id)}
              aria-label={`${t("wishlist.viewGame", $language)}: ${item.name}`}
            >
              <div class="thumb">
                {#if item.header_image}
                  <img
                    src={item.header_image}
                    alt={item.name}
                    loading="lazy"
                    onerror={hideImage}
                  />
                {:else}
                  <div class="placeholder">🎮</div>
                {/if}
              </div>

              <div class="game-info">
                <span class="game-name">{item.name}</span>
                <span class="game-id">
                  {t("wishlist.appId", $language)} · {item.app_id}
                </span>
              </div>
            </button>

            <div class="price-info">
              {#if refreshing.has(item.app_id)}
                <span class="checking">
                  <span class="mini-loader"></span>
                  {t("wishlist.checking", $language)}
                </span>

              {:else if item.price}
                <div class="price-line">
                  <span class="price">{item.price}</span>

                  {#if item.discount_percent && item.discount_percent > 0}
                    <span class="discount">
                      -{item.discount_percent}%
                    </span>
                  {/if}
                </div>

                {#if item.discount_percent && item.discount_percent > 0}
                  <span class="sale-label">
                    {t("wishlist.sale", $language)}
                  </span>
                {:else}
                  <span class="price-label">
                    {t("wishlist.currentPrice", $language)}
                  </span>
                {/if}

              {:else}
                <span class="unavailable">
                  {t("wishlist.priceUnavailable", $language)}
                </span>
              {/if}
            </div>

            <div class="actions">
              <button
                class="open-button"
                onclick={() => openGame(item.app_id)}
                title={t("wishlist.viewGame", $language)}
                aria-label={t("wishlist.viewGame", $language)}
              >
                ↗
              </button>

              <button
                class="remove-button"
                class:removing={removing.has(item.app_id)}
                disabled={removing.has(item.app_id)}
                onclick={() => remove(item.app_id)}
                title={t("wishlist.remove", $language)}
                aria-label={`${t("wishlist.remove", $language)} ${item.name}`}
              >
                {removing.has(item.app_id) ? "…" : "×"}
              </button>
            </div>
          </article>
        {:else}
          <div class="no-results">
            <span>⌕</span>
            <p>{t("wishlist.noResults", $language)}</p>
            <button onclick={() => (search = "")}>
              {t("wishlist.clearSearch", $language)}
            </button>
          </div>
        {/each}
      </div>

      <div class="list-footer">
        {t("wishlist.showing", $language)}
        {filteredItems.length}
        {t("wishlist.of", $language)}
        {items.length}
      </div>
    </section>
  {/if}
</div>

<style>
  .wishlist {
    width: 100%;
    max-width: 1100px;
    margin: 0 auto;
    padding-bottom: 36px;
    color: var(--text);
  }

  .page-header {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 20px;
    margin-bottom: 28px;
    padding: 8px 2px;
  }

  .eyebrow {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 12px;
    color: var(--accent-text);
    font-size: 9px;
    font-weight: 850;
    letter-spacing: 2px;
  }

  .eyebrow-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 10px var(--accent);
  }

  h1 {
    margin: 0;
    color: var(--text);
    font-size: clamp(30px, 4vw, 40px);
    font-weight: 900;
    letter-spacing: -1.6px;
  }

  .subtitle {
    margin: 9px 0 0;
    color: var(--text-secondary);
    font-size: 12px;
  }

  .header-count {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 4px;
    padding: 13px 18px;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: var(--card-bg);
  }

  .count-number {
    font-size: 25px;
    font-weight: 850;
    line-height: 1;
  }

  .count-label {
    color: var(--text-secondary);
    font-size: 8px;
    font-weight: 800;
    letter-spacing: 1.2px;
  }

  .overview {
    display: flex;
    align-items: center;
    gap: 24px;
    padding: 17px 20px;
    margin-bottom: 24px;
    border: 1px solid var(--border);
    border-radius: 13px;
    background: var(--card-bg);
  }

  .overview-item {
    display: flex;
    align-items: center;
    gap: 11px;
  }

  .overview-icon {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 10px;
    background: var(--accent-soft);
    color: var(--accent-text);
    font-size: 19px;
  }

  .overview-icon.sale {
    font-weight: 850;
  }

  .overview-text {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }

  .overview-value {
    font-size: 17px;
    font-weight: 850;
  }

  .overview-label {
    color: var(--text-secondary);
    font-size: 9px;
    font-weight: 700;
  }

  .overview-divider {
    width: 1px;
    height: 30px;
    background: var(--border);
  }

  .toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    margin-bottom: 14px;
  }

  .search {
    display: flex;
    align-items: center;
    gap: 9px;
    width: min(100%, 340px);
    padding: 0 12px;
    border: 1px solid var(--border);
    border-radius: 9px;
    background: var(--card-bg);
    transition: border-color 0.18s;
  }

  .search:focus-within {
    border-color: var(--accent);
  }

  .search-icon {
    color: var(--text-secondary);
    font-size: 19px;
  }

  .search input {
    width: 100%;
    min-width: 0;
    padding: 11px 0;
    border: none;
    outline: none;
    background: transparent;
    color: var(--text);
    font-size: 11px;
  }

  .search input::placeholder {
    color: var(--text-secondary);
  }

  .clear-search {
    border: none;
    background: transparent;
    color: var(--text-secondary);
    font-size: 17px;
    cursor: pointer;
  }

  .sort-control {
    display: flex;
    align-items: center;
    gap: 9px;
    color: var(--text-secondary);
    font-size: 10px;
  }

  .sort-control select {
    padding: 9px 28px 9px 11px;
    border: 1px solid var(--border);
    border-radius: 8px;
    outline: none;
    background: var(--card-bg);
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }

  .list-header {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 150px 76px;
    gap: 16px;
    padding: 0 16px 10px;
    color: var(--text-secondary);
    font-size: 8px;
    font-weight: 850;
    letter-spacing: 1.4px;
  }

  .list {
    display: flex;
    flex-direction: column;
    gap: 7px;
  }

  .game-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 150px 76px;
    align-items: center;
    gap: 16px;
    min-height: 82px;
    padding: 10px 14px;
    border: 1px solid var(--border);
    border-radius: 11px;
    background: var(--card-bg);
    transition: border-color 0.18s, background 0.18s, transform 0.18s;
  }

  .game-row:hover {
    border-color: color-mix(in srgb, var(--accent), transparent 35%);
    background: var(--hover-bg);
    transform: translateX(2px);
  }

  .game-main {
    display: flex;
    align-items: center;
    gap: 14px;
    min-width: 0;
    padding: 0;
    border: none;
    background: transparent;
    text-align: left;
    cursor: pointer;
  }

  .thumb {
    width: 112px;
    height: 53px;
    flex-shrink: 0;
    overflow: hidden;
    border-radius: 7px;
    background: var(--hover-bg);
  }

  .thumb img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .placeholder {
    display: grid;
    place-items: center;
    width: 100%;
    height: 100%;
    color: var(--text-secondary);
    font-size: 20px;
  }

  .game-info {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }

  .game-name {
    overflow: hidden;
    color: var(--text);
    font-size: 13px;
    font-weight: 750;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .game-id {
    color: var(--text-secondary);
    font-family: monospace;
    font-size: 8px;
    letter-spacing: 0.5px;
  }

  .price-info {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 5px;
    min-width: 0;
  }

  .price-line {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .price {
    color: var(--text);
    font-size: 13px;
    font-weight: 850;
  }

  .discount {
    padding: 3px 5px;
    border-radius: 4px;
    background: #22c55e1c;
    color: #4ade80;
    font-size: 9px;
    font-weight: 850;
  }

  .sale-label {
    color: #4ade80;
    font-size: 7px;
    font-weight: 850;
    letter-spacing: 1.2px;
  }

  .price-label {
    color: var(--text-secondary);
    font-size: 7px;
    font-weight: 750;
    letter-spacing: 0.8px;
  }

  .checking,
  .unavailable {
    display: flex;
    align-items: center;
    gap: 7px;
    color: var(--text-secondary);
    font-size: 10px;
  }

  .mini-loader,
  .loader {
    width: 12px;
    height: 12px;
    border: 2px solid var(--border);
    border-top-color: var(--accent);
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
  }

  .loader {
    width: 24px;
    height: 24px;
    border-width: 3px;
  }

  @keyframes spin {
    to { transform: rotate(360deg); }
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 6px;
  }

  .open-button,
  .remove-button {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border: 1px solid var(--border);
    border-radius: 7px;
    background: transparent;
    color: var(--text-secondary);
    font-size: 15px;
    cursor: pointer;
    transition: all 0.16s;
  }

  .open-button:hover {
    border-color: var(--accent);
    background: var(--accent-soft);
    color: var(--accent-text);
  }

  .remove-button:hover:not(:disabled) {
    border-color: #ef444466;
    background: #ef44441a;
    color: #ef5350;
  }

  .remove-button:disabled {
    opacity: 0.4;
    cursor: wait;
  }

  .list-footer {
    display: flex;
    justify-content: flex-end;
    padding: 13px 4px;
    color: var(--text-secondary);
    font-size: 9px;
  }

  .loading-state,
  .empty-state {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    min-height: 300px;
    gap: 14px;
    color: var(--text-secondary);
    text-align: center;
  }

  .empty-state {
    padding: 40px 20px;
    border: 1px solid var(--border);
    border-radius: 16px;
    background: var(--card-bg);
  }

  .empty-icon {
    display: grid;
    place-items: center;
    width: 66px;
    height: 66px;
    border-radius: 18px;
    background: var(--accent-soft);
    color: var(--accent-text);
    font-size: 34px;
  }

  .empty-state h2 {
    margin: 0;
    color: var(--text);
    font-size: 19px;
  }

  .empty-state p {
    margin: 0;
    font-size: 11px;
  }

  .discover-button {
    display: inline-flex;
    align-items: center;
    gap: 10px;
    margin-top: 5px;
    padding: 11px 16px;
    border: none;
    border-radius: 8px;
    background: var(--accent);
    color: white;
    font-size: 11px;
    font-weight: 800;
    text-decoration: none;
    cursor: pointer;
    transition: background 0.18s, transform 0.18s;
  }

  .discover-button:hover {
    background: var(--accent-hover);
    transform: translateY(-1px);
  }

  .no-results {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 9px;
    padding: 40px;
    border: 1px dashed var(--border);
    border-radius: 12px;
    color: var(--text-secondary);
    text-align: center;
  }

  .no-results > span {
    font-size: 24px;
  }

  .no-results p {
    margin: 0;
    font-size: 12px;
  }

  .no-results button {
    border: none;
    background: transparent;
    color: var(--accent-text);
    font-size: 10px;
    cursor: pointer;
  }

  @media (max-width: 650px) {
    .page-header {
      align-items: flex-start;
    }

    .overview {
      justify-content: space-between;
      gap: 10px;
      padding: 13px;
    }

    .overview-item {
      gap: 7px;
    }

    .overview-icon {
      width: 30px;
      height: 30px;
      font-size: 15px;
    }

    .overview-label {
      font-size: 8px;
    }

    .toolbar {
      align-items: stretch;
      flex-direction: column;
    }

    .search {
      width: auto;
    }

    .sort-control {
      justify-content: flex-end;
    }

    .list-header {
      display: none;
    }

    .game-row {
      grid-template-columns: minmax(0, 1fr) auto;
      gap: 8px;
      padding: 9px;
    }

    .game-main {
      gap: 9px;
    }

    .thumb {
      width: 82px;
      height: 45px;
    }

    .game-name {
      font-size: 11px;
    }

    .price-info {
      grid-column: 1;
      margin-left: 91px;
      margin-top: -5px;
    }

    .actions {
      grid-column: 2;
      grid-row: 1 / span 2;
    }
  }

  @media (max-width: 400px) {
    .header-count {
      padding: 10px;
    }

    .overview-divider {
      display: none;
    }

    .overview {
      gap: 5px;
    }

    .overview-label {
      font-size: 7px;
    }
  }
</style>
