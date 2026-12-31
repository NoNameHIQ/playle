<script module lang="ts">
  type Entry = {
    app_id: number;
    name: string;
    image: string | null;
  };

  let saved: Entry[] = [];
</script>

<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import { getLibrary, launchGame, type OwnedGame } from "$lib/api";
  import LiquidGlass from "$lib/uix/LiquidGlass.svelte";
  import { language, material } from "$lib/store";
  import { t } from "$lib/i18n";
  import "$lib/styles/wheel.css";

  const NON_GAME_APP_IDS = new Set([
    228980, // Steamworks Common Redistributables
    250820  // SteamVR
  ]);

  const NON_GAME_NAME_PATTERNS = [
    /^proton(?:\s|$)/i,
    /^steam linux runtime/i,
    /^steamworks common redistributables/i,
    /^steam runtime/i,
    /^pressure-vessel/i,
    /^soldier runtime/i,
    /^sniper runtime/i,
    /^scout runtime/i
  ];

  function isActualGame(game: OwnedGame): boolean {
    if (NON_GAME_APP_IDS.has(game.app_id)) return false;

    return !NON_GAME_NAME_PATTERNS.some((pattern) =>
      pattern.test(game.name.trim())
    );
  }

  let library = $state<OwnedGame[]>([]);
  let entries = $state([...saved]);
  let out = $state<number[]>([]);
  let mode = $state<"random" | "last">("random");
  let search = $state("");
  let rotation = $state(0);
  let spinning = $state(false);
  let winner = $state<Entry | null>(null);
  let message = $state("");
  let timer: ReturnType<typeof setTimeout> | undefined;
  let active = true;

  let outSet = $derived(new Set(out));
  let entryIdSet = $derived(new Set(entries.map((e) => e.app_id)));
  let alive = $derived(entries.filter((e) => !outSet.has(e.app_id)));
  let slice = $derived(360 / Math.max(alive.length, 1));

  let available = $derived.by(() => {
    const q = search.trim().toLowerCase();
    return library.filter(
      (g) =>
        !entryIdSet.has(g.app_id) &&
        (!q || g.name.toLowerCase().includes(q))
    );
  });

  let background = $derived(
    alive.length
      ? `conic-gradient(${alive
          .map(
            (_, i) =>
              `hsl(${(i * 137.508) % 360} 72% 48%) ${i * slice}deg ${(i + 1) * slice}deg`
          )
          .join(",")})`
      : "#17171e"
  );

  onMount(() => {
    active = true;

    void (async () => {
      try {
        // false = exclude DLC
        const libraryGames = await getLibrary(false);
        if (!active) return;

        const filtered = libraryGames
          .filter(isActualGame)
          .sort((a, b) => a.name.localeCompare(b.name));

        library = filtered;

        // Remove previously saved DLC and tools
        const validIds = new Set(filtered.map((game) => game.app_id));

        entries = entries.filter((entry) => validIds.has(entry.app_id));
        saved = [...entries];
      } catch (e) {
        if (!active) return;
        message = String(e);
      }
    })();

    return () => {
      active = false;
    };
  });

  onDestroy(() => {
    active = false;
    if (timer) clearTimeout(timer);
  });

  function reset() {
    out = [];
    winner = null;
    message = "";
  }

  function setEntries(next: Entry[]) {
    entries = next;
    saved = next;
    reset();
  }

  function add(g: OwnedGame) {
    setEntries([
      ...entries,
      {
        app_id: g.app_id,
        name: g.name,
        image: g.header_image
      }
    ]);
  }

  function addRandom() {
    if (available.length) {
      add(available[Math.floor(Math.random() * available.length)]);
    }
  }

  function spin() {
    if (spinning || alive.length < 2) return;

    if (mode === "random") {
      winner = null;
    }

    message = "";
    spinning = true;

    const list = [...alive];
    const currentSlice = 360 / list.length;
    const i = Math.floor(Math.random() * list.length);
    const target = 360 - (i + 0.5) * currentSlice;

    rotation +=
      1800 + ((target - (rotation % 360) + 360) % 360);

    if (timer) clearTimeout(timer);

    timer = setTimeout(() => {
      if (!active) return;

      spinning = false;

      if (mode === "random") {
        winner = list[i];
      } else {
        const eliminated = list[i];

        out = [...out, eliminated.app_id];
        message = `${eliminated.name} ${t("wheel.eliminatedMessage", $language)}`;

        if (list.length === 2) {
          winner = list[1 - i];
          message = "";
        }
      }
    }, 4000);
  }

  function hide(e: Event) {
    if (e.currentTarget instanceof HTMLImageElement) {
      e.currentTarget.style.display = "none";
    }
  }

  function isInstalled(appId: number): boolean {
    return library.find((game) => game.app_id === appId)?.installed === true;
  }

  async function play(id: number) {
    try {
      await launchGame(id);
    } catch (e) {
      message = String(e);
    }
  }

  function changeMode(value: "random" | "last") {
    if (spinning) return;
    mode = value;
    reset();
  }
</script>

{#snippet winnerCardBody(currentWinner: Entry)}
  <div class="winner-glow"></div>

  <div class="winner-topline">
    <span class="winner-badge">✦ {t("wheel.winner", $language)}</span>
    <span class="winner-caption">{t("wheel.chosen", $language)}</span>
  </div>

  <div class="winner-content">
    {#if currentWinner.image}
      <img
        class="winner-image"
        src={currentWinner.image}
        alt={currentWinner.name}
        onerror={hide}
      />
    {/if}

    <div class="winner-info">
      <span class="winner-label">{t("wheel.nextGame", $language)}</span>
      <h2>{currentWinner.name}</h2>

      <button
        class="play-button"
        onclick={() => play(currentWinner.app_id)}
      >
        {#if isInstalled(currentWinner.app_id)}
          <span>▶</span>
          {t("wheel.launch", $language)}
        {:else}
          <span>↓</span>
          Install
        {/if}
      </button>
    </div>
  </div>
{/snippet}

{#snippet wheelPanelBody()}
  <div class="panel-top">
    <div>
      <div class="panel-kicker">{t("wheel.selector", $language)}</div>
      <h2>{t("wheel.spin", $language)}</h2>
    </div>

    <div class={{ "status-pill": true, spinning }}>
      <span class="status-dot"></span>
      {spinning
        ? t("wheel.spinning", $language)
        : t("wheel.ready", $language)}
    </div>
  </div>

  <div class="mode-switch">
    <button
      class={{ active: mode === "random" }}
      disabled={spinning}
      onclick={() => changeMode("random")}
    >
      <span class="mode-icon">✦</span>
      {t("wheel.random", $language)}
    </button>

    <button
      class={{ active: mode === "last" }}
      disabled={spinning}
      onclick={() => changeMode("last")}
    >
      <span class="mode-icon">♜</span>
      {t("wheel.last", $language)}
    </button>
  </div>

  <div class="wheel-stage">
    <div class="stage-glow"></div>

    <div class="pointer">
      <div class="pointer-inner"></div>
    </div>

    <div
      class={{
        "wheel-outer": true,
        spinning,
        empty: alive.length === 0
      }}
    >
      <div
        class="wheel"
        style:background={background}
        style:transform="rotate({rotation}deg)"
      >
        {#each alive as e, i (e.app_id)}
          <span
            class="wheel-label"
            style:transform="rotate({(i + 0.5) * slice - 90}deg)"
          >
            <em>{e.name}</em>

            {#if e.image}
              <img src={e.image} alt="" onerror={hide} />
            {/if}
          </span>
        {/each}
      </div>

      {#if alive.length > 0}
        <div class="wheel-center">
          <div class="center-ring">
            <span class="center-star">✦</span>
            <span class="center-brand">PLAYLE</span>
            <span class="center-sub">ARCADE</span>
          </div>
        </div>
      {/if}
    </div>

    {#if alive.length === 0}
      <div class="empty-wheel">
        <span>✦</span>
        <p>{t("wheel.addGames", $language)}</p>
      </div>
    {/if}
  </div>

  <div class="spin-controls">
    <button
      class="spin-button"
      onclick={spin}
      disabled={spinning || alive.length < 2 || (mode === "last" && !!winner)}
    >
      <span class="spin-button-icon">{spinning ? "◌" : "✦"}</span>
      <span>
        {spinning
          ? t("wheel.deciding", $language)
          : t("wheel.spinButton", $language)}
      </span>
      <span class="spin-button-arrow">↗</span>
    </button>

    <button
      class="reset-button"
      onclick={reset}
      disabled={spinning}
      title={t("wheel.reset", $language)}
    >
      ↺
    </button>
  </div>

  {#if alive.length < 2}
    <p class="wheel-hint">
      {t("wheel.addHint", $language)}
    </p>
  {:else}
    <p class="wheel-hint">
      {mode === "random"
        ? t("wheel.randomHint", $language)
        : t("wheel.lastHint", $language)}
    </p>
  {/if}

  {#if winner}
    {#if $material === "liquid-glass"}
      <LiquidGlass
        radius={18}
        border={0.025}
        aberration={4}
        dim={0.04}
        frost={0.02}
        containerClass="winner-card glass-surface"
        class="wheel-glass-content"
      >
        <div class="winner-card-inner">
          {@render winnerCardBody(winner)}
        </div>
      </LiquidGlass>
    {:else}
      <div class="winner-card">
        {@render winnerCardBody(winner)}
      </div>
    {/if}
  {/if}

  {#if message}
    <div class="message">
      <span>⚠</span>
      {message}
    </div>
  {/if}
{/snippet}

{#snippet selectionCardBody()}
  <div class="side-card-header">
    <div>
      <div class="panel-kicker">{t("wheel.selection", $language)}</div>
      <h3>{t("wheel.onWheel", $language)}</h3>
    </div>

    <span class="count-badge">{entries.length}</span>
  </div>

  <div class="entry-list">
    {#each entries as e, i (e.app_id)}
      <div
        class={{ entry: true, eliminated: outSet.has(e.app_id) }}
      >
        <div class="entry-index">
          {String(i + 1).padStart(2, "0")}
        </div>

        {#if e.image}
          <img
            class="entry-image"
            src={e.image}
            alt=""
            loading="lazy"
            onerror={hide}
          />
        {:else}
          <div class="entry-image-placeholder">🎮</div>
        {/if}

        <div class="entry-info">
          <span class="entry-name">{e.name}</span>
          <span class="entry-status">
            {outSet.has(e.app_id)
              ? t("wheel.eliminated", $language)
              : t("wheel.inPlay", $language)}
          </span>
        </div>

        <button
          class="remove-entry"
          disabled={spinning}
          onclick={() =>
            setEntries(entries.filter((x) => x.app_id !== e.app_id))}
          aria-label={`Remove ${e.name}`}
        >
          ×
        </button>
      </div>
    {:else}
      <div class="empty-list">
        <div class="empty-icon">◈</div>
        <p>{t("wheel.empty", $language)}</p>
        <span>{t("wheel.emptyHint", $language)}</span>
      </div>
    {/each}
  </div>

  {#if entries.length}
    <button
      class="clear-button"
      disabled={spinning}
      onclick={() => setEntries([])}
    >
      <span>↺</span>
      {t("wheel.clear", $language)}
    </button>
  {/if}
{/snippet}

{#snippet libraryCardBody()}
  <div class="side-card-header">
    <div>
      <div class="panel-kicker">{t("wheel.collection", $language)}</div>
      <h3>{t("wheel.library", $language)}</h3>
    </div>

    <span class="count-badge">{available.length}</span>
  </div>

  <div class="search-box">
    <span class="search-icon">⌕</span>
    <input
      placeholder={t("wheel.search", $language)}
      bind:value={search}
    />

    {#if search}
      <button class="clear-search" onclick={() => (search = "")}>
        ×
      </button>
    {/if}
  </div>

  <button
    class="random-add"
    disabled={spinning || !available.length}
    onclick={addRandom}
  >
    <span class="random-add-icon">✦</span>
    {t("wheel.randomAdd", $language)}
    <span class="random-add-arrow">↗</span>
  </button>

  <div class="library-list">
    {#each available as g (g.app_id)}
      <button
        class="library-item"
        disabled={spinning}
        onclick={() => add(g)}
      >
        {#if g.header_image}
          <img
            class="library-image"
            src={g.header_image}
            alt=""
            loading="lazy"
            onerror={hide}
          />
        {:else}
          <div class="library-image-placeholder">🎮</div>
        {/if}

        <span class="library-name">{g.name}</span>
        <span class="add-icon">+</span>
      </button>
    {:else}
      <div class="library-empty">
        {search
          ? t("wheel.noMatch", $language)
          : t("wheel.allAdded", $language)}
      </div>
    {/each}
  </div>
{/snippet}

<div class="arcade">
  <header class="hero">
    <div class="hero-copy">
      <div class="eyebrow">
        <span class="live-dot"></span>
        PLAYLE ARCADE
      </div>

      <h1>{t("wheel.title", $language)}</h1>

      <p>{t("wheel.subtitle", $language)}</p>
    </div>

    <div class="hero-stats">
      <div class="stat">
        <span class="stat-value">{alive.length}</span>
        <span class="stat-label">{t("wheel.inWheel", $language)}</span>
      </div>

      <div class="stat-divider"></div>

      <div class="stat">
        <span class="stat-value">{out.length}</span>
        <span class="stat-label">{t("wheel.eliminated", $language)}</span>
      </div>
    </div>
  </header>

  <div class="main-layout">
    {#if $material === "liquid-glass"}
      <LiquidGlass
        radius={20}
        border={0.02}
        aberration={5}
        dim={0.045}
        frost={0.02}
        containerClass="wheel-panel glass-surface"
        class="wheel-glass-content"
      >
        <section class="wheel-panel-inner">
          {@render wheelPanelBody()}
        </section>
      </LiquidGlass>
    {:else}
      <section class="wheel-panel">
        {@render wheelPanelBody()}
      </section>
    {/if}

    <aside class="arcade-side">
      {#if $material === "liquid-glass"}
        <LiquidGlass
          radius={18}
          border={0.02}
          aberration={4}
          dim={0.04}
          frost={0.02}
          containerClass="side-card glass-surface"
          class="wheel-glass-content"
        >
          <section class="side-card-inner">
            {@render selectionCardBody()}
          </section>
        </LiquidGlass>

        <LiquidGlass
          radius={18}
          border={0.02}
          aberration={4}
          dim={0.04}
          frost={0.02}
          containerClass="side-card library-card glass-surface"
          class="wheel-glass-content"
        >
          <section class="side-card-inner">
            {@render libraryCardBody()}
          </section>
        </LiquidGlass>
      {:else}
        <section class="side-card">
          {@render selectionCardBody()}
        </section>

        <section class="side-card library-card">
          {@render libraryCardBody()}
        </section>
      {/if}
    </aside>
  </div>
</div>