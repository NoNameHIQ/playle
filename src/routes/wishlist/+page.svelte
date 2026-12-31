<script lang="ts">
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import {
    getWishlist,
    removeFromWishlist,
    getGameDetails,
    type WishlistEntry,
  } from "$lib/api";
  import LiquidGlass from "$lib/uix/LiquidGlass.svelte";
  import { setWishlistState, language, material } from "$lib/store";
  import { t } from "$lib/i18n";
  import "$lib/styles/wishlist.css";

  type SortMode = "added" | "name" | "price" | "discount";

  let items = $state<WishlistEntry[]>([]);
  let loading = $state(true);
  let loadError = $state(false);
  let refreshing = $state<Set<number>>(new Set());
  let removing = $state<Set<number>>(new Set());

  let sortBy = $state<SortMode>("added");
  let search = $state("");

  let filteredItems = $derived.by(() => {
    const q = search.toLowerCase().trim();
    let result = q
      ? items.filter((item) => item.name.toLowerCase().includes(q))
      : [...items];

    if (sortBy === "name") {
      result.sort((a, b) => a.name.localeCompare(b.name));
    } else if (sortBy === "discount") {
      result.sort((a, b) => (b.discount_percent ?? 0) - (a.discount_percent ?? 0));
    } else if (sortBy === "price") {
      result.sort((a, b) => getNumericPrice(a.price) - getNumericPrice(b.price));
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

  function addToSet(set: Set<number>, id: number): Set<number> {
    const next = new Set(set);
    next.add(id);
    return next;
  }

  function removeFromSet(set: Set<number>, id: number): Set<number> {
    const next = new Set(set);
    next.delete(id);
    return next;
  }

  onMount(() => {
    let active = true;

    async function load() {
      try {
        const loaded = await getWishlist();
        if (!active) return;

        items = loaded;
        setWishlistState(items);

        for (const item of loaded) {
          void refreshPrice(item.app_id, () => active);
        }
      } catch (e) {
        if (!active) return;
        console.error("Failed to load wishlist:", e);
        loadError = true;
      } finally {
        if (active) loading = false;
      }
    }

    void load();

    return () => {
      active = false;
    };
  });

  async function refreshPrice(appId: number, isActive: () => boolean = () => true) {
    refreshing = addToSet(refreshing, appId);

    try {
      const details = await getGameDetails(appId);
      if (!isActive()) return;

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
      refreshing = removeFromSet(refreshing, appId);
    }
  }

  async function remove(appId: number) {
    if (removing.has(appId)) return;

    removing = addToSet(removing, appId);

    try {
      items = await removeFromWishlist(appId);
      setWishlistState(items);
    } catch (e) {
      console.error("Failed to remove wishlist item:", e);
    } finally {
      removing = removeFromSet(removing, appId);
    }
  }

  function openGame(appId: number) {
    goto(`/game/${appId}`);
  }

  function hideImage(e: Event) {
    if (e.currentTarget instanceof HTMLImageElement) {
      e.currentTarget.style.display = "none";
    }
  }
</script>

<svelte:head>
  <title>Wishlist — PLAYLE</title>
</svelte:head>

{#snippet wishlistRow(item: WishlistEntry)}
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
        class={{
          "remove-button": true,
          removing: removing.has(item.app_id)
        }}
        disabled={removing.has(item.app_id)}
        onclick={() => remove(item.app_id)}
        title={t("wishlist.remove", $language)}
        aria-label={`${t("wishlist.remove", $language)} ${item.name}`}
      >
        {removing.has(item.app_id) ? "…" : "×"}
      </button>
    </div>
  </article>
{/snippet}

<div class="wishlist">
  <LiquidGlass
    border={0.015}
    radius={20}
    aberration={5}
    dim={0.06}
    frost={0.025}
    containerClass="page-header glass-surface"
    class="wishlist-glass-content"
  >
    <header class="page-header-inner">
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
  </LiquidGlass>

  {#if !loading && !loadError && items.length > 0}
    <LiquidGlass
      radius={16}
      aberration={4}
      dim={0.045}
      frost={0.02}
      containerClass="overview glass-surface"
      class="wishlist-glass-content"
    >
      <section class="overview-inner">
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
    </LiquidGlass>
  {/if}

  {#if loading}
    <LiquidGlass
      radius={16}
      aberration={4}
      dim={0.05}
      frost={0.025}
      containerClass="loading-state glass-surface"
      class="wishlist-glass-content"
    >
      <div class="loader"></div>
      <span>{t("wishlist.loading", $language)}</span>
    </LiquidGlass>

  {:else if loadError}
    <LiquidGlass
      radius={16}
      aberration={4}
      dim={0.05}
      frost={0.025}
      containerClass="empty-state glass-surface"
      class="wishlist-glass-content"
    >
      <div class="empty-icon">!</div>
      <h2>{t("common.error", $language)}</h2>
      <button class="discover-button" onclick={() => goto("/")}>
        {t("common.back", $language)}
      </button>
    </LiquidGlass>

  {:else if items.length === 0}
    <LiquidGlass
      radius={16}
      aberration={4}
      dim={0.05}
      frost={0.025}
      containerClass="empty-state glass-surface"
      class="wishlist-glass-content"
    >
      <section class="empty-state-inner">
        <div class="empty-icon">♡</div>
        <h2>{t("wishlist.empty", $language)}</h2>
        <p>{t("wishlist.emptyHint", $language)}</p>

        <a href="/" class="discover-button">
          {t("wishlist.discover", $language)}
          <span>↗</span>
        </a>
      </section>
    </LiquidGlass>

  {:else}
    <section class="wishlist-content">
      <LiquidGlass
        radius={16}
        aberration={4}
        dim={0.045}
        frost={0.02}
        containerClass="toolbar glass-surface"
        class="wishlist-glass-content"
      >
        <div class="toolbar-inner">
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
      </LiquidGlass>

      <div class="list-header">
        <span>{t("wishlist.gameColumn", $language)}</span>
        <span>{t("wishlist.priceColumn", $language)}</span>
        <span></span>
      </div>

      <div class="list">
        {#each filteredItems as item, i (item.app_id)}
          {#if $material === "liquid-glass" && i<4}
            <LiquidGlass
              radius={14}
              border={0.025}
              aberration={4}
              dim={0.04}
              frost={0.02}
              containerClass="game-row-glass"
              class="game-row-glass-slot"
            >
              {@render wishlistRow(item)}
            </LiquidGlass>
          {:else}
            {@render wishlistRow(item)}
          {/if}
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