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
  import { language } from "$lib/store";
  import { t } from "$lib/i18n";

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

  let alive = $derived(entries.filter((e) => !out.includes(e.app_id)));
  let slice = $derived(360 / Math.max(alive.length, 1));

  let available = $derived(
    library.filter(
      (g) =>
        !entries.some((e) => e.app_id === g.app_id) &&
        g.name.toLowerCase().includes(search.toLowerCase())
    )
  );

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

  onMount(async () => {
    try {
      library = (await getLibrary()).sort((a, b) =>
        a.name.localeCompare(b.name)
      );
    } catch (e) {
      message = String(e);
    }
  });

  onDestroy(() => {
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
    (e.currentTarget as HTMLImageElement).style.display = "none";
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
    <section class="wheel-panel">
      <div class="panel-top">
        <div>
          <div class="panel-kicker">{t("wheel.selector", $language)}</div>
          <h2>{t("wheel.spin", $language)}</h2>
        </div>

        <div class="status-pill" class:spinning>
          <span class="status-dot"></span>
          {spinning
            ? t("wheel.spinning", $language)
            : t("wheel.ready", $language)}
        </div>
      </div>

      <div class="mode-switch">
        <button
          class:active={mode === "random"}
          disabled={spinning}
          onclick={() => changeMode("random")}
        >
          <span class="mode-icon">✦</span>
          {t("wheel.random", $language)}
        </button>

        <button
          class:active={mode === "last"}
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
          class="wheel-outer"
          class:spinning
          class:empty={alive.length === 0}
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
        <div class="winner-card">
          <div class="winner-glow"></div>

          <div class="winner-topline">
            <span class="winner-badge">✦ {t("wheel.winner", $language)}</span>
            <span class="winner-caption">{t("wheel.chosen", $language)}</span>
          </div>

          <div class="winner-content">
            {#if winner.image}
              <img
                class="winner-image"
                src={winner.image}
                alt={winner.name}
                onerror={hide}
              />
            {/if}

            <div class="winner-info">
              <span class="winner-label">{t("wheel.nextGame", $language)}</span>
              <h2>{winner.name}</h2>

              <button
                class="play-button"
                onclick={() => play(winner!.app_id)}
              >
                {#if isInstalled(winner.app_id)}
                  <span>▶</span>
                  {t("wheel.launch", $language)}
                {:else}
                  <span>↓</span>
                  Install
                {/if}
              </button>
            </div>
          </div>
        </div>
      {/if}

      {#if message}
        <div class="message">
          <span>⚠</span>
          {message}
        </div>
      {/if}
    </section>

    <aside class="sidebar">
      <section class="side-card">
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
              class="entry"
              class:eliminated={out.includes(e.app_id)}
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
                  {out.includes(e.app_id)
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
      </section>

      <section class="side-card library-card">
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
      </section>
    </aside>
  </div>
</div>

<style>
.arcade {
  --arcade-surface: var(--card-bg);
  --arcade-border: var(--border);

  width: 100%;
  max-width: 1500px;
  margin: 0 auto;
  padding-bottom: 36px;
  color: var(--text);
}

.hero {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 24px;
  margin-bottom: 28px;
  padding: 8px 2px;
}

.eyebrow {
  display: flex;
  align-items: center;
  gap: 8px;
  color: var(--accent-text);
  font-size: 10px;
  font-weight: 850;
  letter-spacing: 2px;
  margin-bottom: 12px;
}

.live-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--accent);
  box-shadow: 0 0 12px var(--accent);
}

.hero h1 {
  margin: 0;
  font-size: clamp(30px, 4vw, 42px);
  font-weight: 900;
  letter-spacing: -1.8px;
  line-height: 1.1;
  color: var(--text);
}

.hero h1 span {
  color: var(--accent);
}

.hero p {
  margin: 10px 0 0;
  color: var(--text-secondary);
  font-size: 13px;
  line-height: 1.6;
}

.hero-stats {
  display: flex;
  align-items: center;
  gap: 22px;
  padding: 16px 22px;
  border-radius: 14px;
  border: 1px solid var(--border);
  background: var(--card-bg);
}

.stat {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.stat-value {
  font-size: 23px;
  font-weight: 850;
  color: var(--text);
  line-height: 1;
}

.stat-label {
  color: var(--text-secondary);
  font-size: 9px;
  font-weight: 750;
  letter-spacing: 1px;
  white-space: nowrap;
}

.stat-divider {
  width: 1px;
  height: 32px;
  background: var(--border);
}

.main-layout {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 340px;
  gap: 22px;
  align-items: start;
}

.wheel-panel,
.side-card {
  border: 1px solid var(--border);
  background: var(--card-bg);
  border-radius: 18px;
}

.wheel-panel {
  min-width: 0;
  padding: 26px 26px 36px;
  overflow: hidden;
  position: relative;
}

.panel-top,
.side-card-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 14px;
}

.panel-kicker {
  font-size: 9px;
  font-weight: 850;
  letter-spacing: 1.7px;
  color: var(--text-secondary);
  margin-bottom: 7px;
}

.panel-top h2,
.side-card-header h3 {
  margin: 0;
  color: var(--text);
  font-size: 18px;
  font-weight: 800;
  letter-spacing: -0.4px;
}

.status-pill {
  display: flex;
  align-items: center;
  gap: 7px;
  padding: 7px 10px;
  border-radius: 8px;
  border: 1px solid var(--border);
  color: var(--text-secondary);
  font-size: 9px;
  font-weight: 850;
  letter-spacing: 1px;
  background: var(--hover-bg);
}

.status-dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: #22c55e;
}

.status-pill.spinning .status-dot {
  background: var(--accent);
  animation: blink 0.7s infinite alternate;
}

@keyframes blink {
  from { opacity: 0.3; }
  to { opacity: 1; }
}

.mode-switch {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 5px;
  padding: 5px;
  margin-top: 24px;
  border-radius: 11px;
  border: 1px solid var(--border);
  background: var(--input-bg);
}

.mode-switch button {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 9px;
  min-height: 39px;
  padding: 8px 10px;
  border: 1px solid transparent;
  border-radius: 8px;
  background: transparent;
  color: var(--text-secondary);
  font-size: 11px;
  font-weight: 750;
  cursor: pointer;
  transition: all 0.2s ease;
}

.mode-switch button.active {
  background: var(--accent-soft);
  color: var(--accent-text);
  border-color: color-mix(in srgb, var(--accent), transparent 70%);
  box-shadow: 0 2px 8px color-mix(in srgb, var(--accent), transparent 90%);
}

.mode-switch button:hover:not(:disabled):not(.active) {
  background: var(--hover-bg);
  color: var(--text);
}

.mode-icon {
  font-size: 14px;
}

/* Adaptive wheel */
.wheel-stage {
  position: relative;
  display: grid;
  place-items: center;
  width: min(100%, 480px, calc(100vh - 390px));
  aspect-ratio: 1;
  margin: 22px auto 16px;
  flex-shrink: 0;
}

.stage-glow {
  position: absolute;
  inset: 12%;
  border-radius: 50%;
  background: var(--accent);
  opacity: 0.12;
  filter: blur(42px);
  pointer-events: none;
}

.pointer {
  position: absolute;
  top: 0;
  left: 50%;
  transform: translateX(-50%);
  z-index: 5;
  width: 34px;
  height: 48px;
  display: grid;
  place-items: center;
  filter: drop-shadow(0 4px 8px rgba(0,0,0,0.5));
}

.pointer-inner {
  width: 0;
  height: 0;
  border-left: 15px solid transparent;
  border-right: 15px solid transparent;
  border-top: 34px solid var(--text);
}

.wheel-outer {
  position: absolute;
  inset: 5%;
  border-radius: 50%;
  padding: 9px;
  background: linear-gradient(
    145deg,
    color-mix(in srgb, var(--accent), white 30%),
    var(--accent),
    color-mix(in srgb, var(--accent), black 35%)
  );
  box-shadow:
    0 0 0 2px color-mix(in srgb, var(--accent), transparent 55%),
    0 0 30px color-mix(in srgb, var(--accent), transparent 75%),
    0 18px 40px rgba(0,0,0,0.22);
}

.wheel-outer.empty {
  background: var(--hover-bg);
  box-shadow: none;
  border: 1px solid var(--border);
}

.wheel {
  position: absolute;
  inset: 9px;
  border-radius: 50%;
  overflow: hidden;
  transition: transform 4s cubic-bezier(0.15, 0.8, 0.1, 1);
  border: 3px solid rgba(255,255,255,0.22);
  box-shadow: inset 0 0 0 2px rgba(0,0,0,0.18);
}

.wheel-outer.empty .wheel {
  display: none;
}

.wheel-label {
  position: absolute;
  top: calc(50% - 14px);
  left: 50%;
  width: 47%;
  height: 28px;
  padding: 0 8px 0 12%;
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 5px;
  box-sizing: border-box;
  transform-origin: 0 50%;
  font-size: 11px;
  font-weight: 800;
  color: #fff;
  text-shadow: 0 1px 3px rgba(0,0,0,0.5);
}

.wheel-label em {
  font-style: normal;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  min-width: 0;
}

.wheel-label img {
  width: 38px;
  height: 22px;
  object-fit: cover;
  border-radius: 3px;
  flex-shrink: 0;
  box-shadow: 0 2px 5px rgba(0,0,0,0.25);
}

.wheel-center {
  position: absolute;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  z-index: 3;
  width: 25%;
  aspect-ratio: 1;
  border-radius: 50%;
  padding: 5px;
  background: linear-gradient(145deg, #ffffff, #a5a5a5, #444);
  box-shadow:
    0 0 0 5px rgba(0,0,0,0.2),
    0 0 25px rgba(0,0,0,0.45);
}

.center-ring {
  width: 100%;
  height: 100%;
  border-radius: 50%;
  background: radial-gradient(circle at 30% 20%, #282832, #101014 75%);
  border: 2px solid rgba(255,255,255,0.14);
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 2px;
}

.center-star {
  color: var(--accent);
  font-size: 20px;
  text-shadow: 0 0 12px var(--accent);
}

.center-brand {
  font-size: 9px;
  font-weight: 950;
  letter-spacing: 1.4px;
  color: white;
}

.center-sub {
  font-size: 6px;
  font-weight: 850;
  letter-spacing: 2px;
  color: var(--accent);
}

.empty-wheel {
  position: absolute;
  inset: 5%;
  z-index: 4;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  text-align: center;
  pointer-events: none;
}

.empty-wheel span {
  font-size: 38px;
  color: var(--accent);
  text-shadow: 0 0 24px var(--accent);
}

.empty-wheel p {
  margin: 10px 0 0;
  color: var(--text-secondary);
  font-weight: 750;
  font-size: 13px;
}

.spin-controls {
  display: flex;
  gap: 10px;
  width: min(100%, 480px);
  margin: 0 auto;
}

.spin-button {
  position: relative;
  flex: 1;
  min-height: 54px;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 12px;
  padding: 12px 18px;
  border-radius: 11px;
  border: 1px solid color-mix(in srgb, var(--accent), white 20%);
  background: linear-gradient(
    135deg,
    color-mix(in srgb, var(--accent), white 10%),
    var(--accent),
    color-mix(in srgb, var(--accent), black 18%)
  );
  color: #fff;
  font-size: 11px;
  font-weight: 900;
  letter-spacing: 1.1px;
  cursor: pointer;
  overflow: hidden;
  box-shadow:
    0 5px 18px color-mix(in srgb, var(--accent), transparent 75%),
    inset 0 1px 0 rgba(255,255,255,0.2);
  transition: transform 0.2s ease, box-shadow 0.2s ease;
}

.spin-button::before {
  content: "";
  position: absolute;
  inset: 0;
  background: linear-gradient(
    110deg,
    transparent 25%,
    rgba(255,255,255,0.15) 50%,
    transparent 75%
  );
  transform: translateX(-100%);
  transition: transform 0.5s ease;
}

.spin-button:hover:not(:disabled) {
  transform: translateY(-2px);
  box-shadow: 0 8px 28px color-mix(in srgb, var(--accent), transparent 60%);
}

.spin-button:hover:not(:disabled)::before {
  transform: translateX(100%);
}

.spin-button:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.spin-button-icon {
  font-size: 18px;
}

.spin-button-arrow {
  position: absolute;
  right: 16px;
  font-size: 16px;
}

.reset-button {
  width: 54px;
  min-width: 54px;
  border-radius: 11px;
  border: 1px solid var(--border);
  background: var(--hover-bg);
  color: var(--text);
  font-size: 24px;
  cursor: pointer;
  transition: all 0.2s ease;
}

.reset-button:hover:not(:disabled) {
  color: var(--accent-text);
  border-color: var(--accent);
  background: var(--accent-soft);
  transform: rotate(-15deg);
}

.reset-button:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}

.wheel-hint {
  margin: 12px 0 0;
  text-align: center;
  color: var(--text-secondary);
  font-size: 10px;
  letter-spacing: 0.3px;
}

.winner-card {
  position: relative;
  margin-top: 24px;
  padding: 18px;
  border-radius: 14px;
  border: 1px solid color-mix(in srgb, var(--accent), transparent 45%);
  background: linear-gradient(
    145deg,
    var(--accent-soft),
    var(--card-bg) 65%
  );
  overflow: hidden;
  animation: winner-enter 0.45s cubic-bezier(0.2, 0.8, 0.2, 1);
}

@keyframes winner-enter {
  from {
    opacity: 0;
    transform: translateY(12px) scale(0.98);
  }
  to {
    opacity: 1;
    transform: translateY(0) scale(1);
  }
}

.winner-glow {
  position: absolute;
  top: -50px;
  right: -40px;
  width: 150px;
  height: 150px;
  border-radius: 50%;
  background: var(--accent);
  opacity: 0.14;
  filter: blur(40px);
  pointer-events: none;
}

.winner-topline {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  margin-bottom: 16px;
}

.winner-badge {
  padding: 6px 9px;
  border-radius: 6px;
  background: var(--accent);
  color: white;
  font-size: 9px;
  font-weight: 900;
  letter-spacing: 1px;
}

.winner-caption {
  font-size: 8px;
  color: var(--text-secondary);
  font-weight: 850;
  letter-spacing: 1.2px;
}

.winner-content {
  display: flex;
  align-items: center;
  gap: 16px;
  position: relative;
}

.winner-image {
  width: 125px;
  max-width: 35%;
  aspect-ratio: 460 / 215;
  object-fit: cover;
  border-radius: 9px;
  border: 1px solid var(--border);
  box-shadow: 0 5px 16px rgba(0,0,0,0.2);
}

.winner-info {
  min-width: 0;
  flex: 1;
}

.winner-label {
  display: block;
  font-size: 8px;
  font-weight: 850;
  color: var(--accent-text);
  letter-spacing: 1.2px;
  margin-bottom: 6px;
}

.winner-info h2 {
  margin: 0 0 13px;
  font-size: 18px;
  line-height: 1.25;
  font-weight: 850;
  color: var(--text);
  overflow-wrap: anywhere;
}

.play-button {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 9px 13px;
  border-radius: 8px;
  border: 1px solid transparent;
  background: var(--accent);
  color: white;
  font-size: 10px;
  font-weight: 850;
  cursor: pointer;
  transition: all 0.2s ease;
}

.play-button:hover {
  background: var(--accent-hover);
  transform: translateY(-1px);
}

.message {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: 14px;
  padding: 10px 12px;
  border-radius: 9px;
  background: color-mix(in srgb, #ef4444, transparent 90%);
  color: #ef4444;
  font-size: 11px;
  overflow-wrap: anywhere;
}

.sidebar {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.side-card {
  padding: 18px;
  min-width: 0;
}

.side-card-header {
  margin-bottom: 16px;
}

.side-card-header h3 {
  font-size: 15px;
}

.count-badge {
  min-width: 27px;
  height: 27px;
  padding: 0 7px;
  display: grid;
  place-items: center;
  border-radius: 8px;
  background: var(--accent-soft);
  color: var(--accent-text);
  font-size: 11px;
  font-weight: 850;
}

.entry-list {
  display: flex;
  flex-direction: column;
  gap: 5px;
  max-height: 340px;
  overflow-y: auto;
  scrollbar-width: thin;
  scrollbar-color: var(--border) transparent;
}

.entry {
  display: flex;
  align-items: center;
  gap: 9px;
  min-width: 0;
  padding: 8px;
  border-radius: 9px;
  border: 1px solid transparent;
  background: var(--hover-bg);
  transition: all 0.18s ease;
}

.entry:hover {
  border-color: var(--border);
  background: var(--input-bg);
}

.entry.eliminated {
  opacity: 0.42;
}

.entry-index {
  width: 20px;
  min-width: 20px;
  font-size: 9px;
  font-weight: 850;
  color: var(--text-secondary);
  font-family: monospace;
}

.entry-image,
.entry-image-placeholder {
  width: 58px;
  height: 30px;
  object-fit: cover;
  border-radius: 5px;
  flex-shrink: 0;
  background: var(--input-bg);
}

.entry-image-placeholder {
  display: grid;
  place-items: center;
  font-size: 13px;
}

.entry-info {
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-width: 0;
  flex: 1;
}

.entry-name {
  font-size: 10px;
  font-weight: 750;
  color: var(--text);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.entry-status {
  font-size: 7px;
  font-weight: 850;
  letter-spacing: 1px;
  color: var(--accent-text);
}

.entry.eliminated .entry-status {
  color: var(--text-secondary);
}

.remove-entry {
  width: 23px;
  min-width: 23px;
  height: 23px;
  border: 1px solid transparent;
  border-radius: 6px;
  background: transparent;
  color: var(--text-secondary);
  font-size: 17px;
  line-height: 1;
  cursor: pointer;
  transition: all 0.15s ease;
}

.remove-entry:hover:not(:disabled) {
  background: color-mix(in srgb, #ef4444, transparent 85%);
  border-color: color-mix(in srgb, #ef4444, transparent 70%);
  color: #ef4444;
}

.remove-entry:disabled {
  opacity: 0.3;
  cursor: not-allowed;
}

.clear-button {
  width: 100%;
  display: flex;
  justify-content: center;
  align-items: center;
  gap: 8px;
  margin-top: 12px;
  padding: 9px;
  border-radius: 8px;
  border: 1px solid var(--border);
  background: transparent;
  color: var(--text-secondary);
  font-size: 10px;
  font-weight: 750;
  cursor: pointer;
  transition: all 0.18s ease;
}

.clear-button:hover:not(:disabled) {
  color: #ef4444;
  border-color: color-mix(in srgb, #ef4444, transparent 65%);
  background: color-mix(in srgb, #ef4444, transparent 92%);
}

.clear-button:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}

.empty-list {
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  padding: 28px 12px;
}

.empty-icon {
  display: grid;
  place-items: center;
  width: 42px;
  height: 42px;
  border-radius: 12px;
  background: var(--hover-bg);
  color: var(--accent);
  font-size: 20px;
  margin-bottom: 12px;
}

.empty-list p {
  margin: 0;
  color: var(--text);
  font-size: 11px;
  font-weight: 800;
}

.empty-list span {
  margin-top: 5px;
  color: var(--text-secondary);
  font-size: 9px;
}

.library-card {
  overflow: hidden;
}

.search-box {
  display: flex;
  align-items: center;
  gap: 9px;
  padding: 0 11px;
  border: 1px solid var(--border);
  border-radius: 9px;
  background: var(--input-bg);
  transition: border-color 0.18s ease;
}

.search-box:focus-within {
  border-color: var(--accent);
}

.search-icon {
  color: var(--text-secondary);
  font-size: 19px;
  line-height: 1;
}

.search-box input {
  width: 100%;
  min-width: 0;
  padding: 11px 0;
  border: none;
  outline: none;
  background: transparent;
  color: var(--text);
  font-size: 11px;
}

.search-box input::placeholder {
  color: var(--text-secondary);
}

.clear-search {
  border: none;
  background: transparent;
  color: var(--text-secondary);
  font-size: 17px;
  cursor: pointer;
}

.random-add {
  display: flex;
  align-items: center;
  gap: 9px;
  width: 100%;
  margin: 10px 0 12px;
  padding: 10px 11px;
  border: 1px solid color-mix(in srgb, var(--accent), transparent 65%);
  border-radius: 9px;
  background: var(--accent-soft);
  color: var(--accent-text);
  font-size: 10px;
  font-weight: 850;
  cursor: pointer;
  transition: all 0.18s ease;
}

.random-add:hover:not(:disabled) {
  background: color-mix(in srgb, var(--accent), transparent 82%);
  border-color: var(--accent);
}

.random-add:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}

.random-add-icon {
  font-size: 14px;
}

.random-add-arrow {
  margin-left: auto;
  font-size: 14px;
}

.library-list {
  display: flex;
  flex-direction: column;
  gap: 5px;
  max-height: 390px;
  overflow-y: auto;
  scrollbar-width: thin;
  scrollbar-color: var(--border) transparent;
}

.library-item {
  display: flex;
  align-items: center;
  gap: 9px;
  width: 100%;
  min-width: 0;
  padding: 7px;
  border: 1px solid transparent;
  border-radius: 8px;
  background: transparent;
  text-align: left;
  cursor: pointer;
  transition: all 0.16s ease;
}

.library-item:hover:not(:disabled) {
  background: var(--hover-bg);
  border-color: var(--border);
}

.library-item:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}

.library-image,
.library-image-placeholder {
  width: 62px;
  height: 30px;
  object-fit: cover;
  border-radius: 5px;
  flex-shrink: 0;
  background: var(--input-bg);
}

.library-image-placeholder {
  display: grid;
  place-items: center;
  font-size: 13px;
}

.library-name {
  flex: 1;
  min-width: 0;
  color: var(--text);
  font-size: 10px;
  font-weight: 700;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.add-icon {
  display: grid;
  place-items: center;
  width: 22px;
  min-width: 22px;
  height: 22px;
  border-radius: 6px;
  background: var(--hover-bg);
  color: var(--text-secondary);
  font-size: 16px;
  transition: all 0.16s ease;
}

.library-item:hover:not(:disabled) .add-icon {
  background: var(--accent);
  color: white;
}

.library-empty {
  padding: 20px 10px;
  text-align: center;
  color: var(--text-secondary);
  font-size: 10px;
  line-height: 1.6;
}

button {
  font-family: inherit;
}

button:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 3px;
}

@media (max-width: 1100px) {
  .main-layout {
    grid-template-columns: minmax(0, 1fr) 300px;
    gap: 16px;
  }

  .wheel-panel {
    padding: 20px;
  }

  .side-card {
    padding: 14px;
  }

  .wheel-label {
    font-size: 9px;
  }

  .wheel-label img {
    width: 30px;
    height: 18px;
  }
}

@media (max-width: 850px) {
  .main-layout {
    grid-template-columns: 1fr;
  }

  .sidebar {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    align-items: start;
  }

  .hero {
    align-items: flex-start;
  }

  .hero-stats {
    padding: 12px 16px;
  }
}

@media (max-width: 580px) {
  .hero {
    flex-direction: column;
    gap: 18px;
  }

  .hero-stats {
    width: 100%;
    box-sizing: border-box;
  }

  .wheel-panel {
    padding: 15px;
    border-radius: 14px;
  }

  .sidebar {
    grid-template-columns: 1fr;
  }

  .wheel-stage {
    width: min(100%, 380px);
    margin-top: 20px;
  }

  .wheel-label {
    font-size: 8px;
    padding-left: 8%;
  }

  .wheel-label img {
    width: 24px;
    height: 15px;
  }

  .center-star {
    font-size: 15px;
  }

  .center-brand {
    font-size: 7px;
  }

  .center-sub {
    font-size: 5px;
  }

  .winner-content {
    align-items: flex-start;
  }

  .winner-image {
    width: 100px;
  }

  .winner-info h2 {
    font-size: 15px;
  }

  .spin-button {
    font-size: 9px;
    letter-spacing: 0.5px;
    gap: 7px;
    padding: 10px;
  }

  .spin-button-arrow {
    right: 10px;
  }
}

/* Compact window height */
@media (max-height: 800px) {
  .wheel-stage {
    width: min(100%, 380px, calc(100vh - 340px));
    margin-top: 12px;
    margin-bottom: 10px;
  }

  .hero {
    margin-bottom: 16px;
  }

  .mode-switch {
    margin-top: 16px;
  }
}

@media (prefers-reduced-motion: reduce) {
  *,
  *::before,
  *::after {
    animation-duration: 0.01ms !important;
    transition-duration: 0.01ms !important;
  }
}

@media (max-height: 800px) {
  .wheel-panel {
    padding: 16px;
  }

  .wheel-stage {
    width: min(100%, 360px, calc(100vh - 390px));
    margin: 10px auto 16px;
  }

  .hero {
    margin-bottom: 12px;
  }

  .mode-switch {
    margin-top: 12px;
  }
}
</style>
