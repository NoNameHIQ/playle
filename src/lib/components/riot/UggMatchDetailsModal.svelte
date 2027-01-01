<script lang="ts">
  import { getQueueNameFromMatch, type UggMatch } from "$lib/types/ugg";
  import { loadDdragonBundle, type DdragonBundle } from "$lib/types/ddragon";
  import { buildUggPlayerUrl, openUggPlayerProfile } from "./uggBrowser";
  import { getCachedConfig, type PlayleConfig } from "$lib/api";

  type ChampionInfo = {
    name: string;
    image: string;
  };

  type TeamPlayer = UggMatch["teamA"][number];

  let {
    match,
    champions,
    region,
    onclose
  }: {
    match: UggMatch;
    champions: Record<number, ChampionInfo>;
    region?: string;
    onclose: () => void;
  } = $props();

  let activeTab = $state<"overview" | "build" | "teams">("overview");
  let dialogElement: HTMLDialogElement;
  let loadedConfig = $state<PlayleConfig | null>(null);
  let ddragon = $state<DdragonBundle | null>(null);

  $effect(() => {
    let cancelled = false;

    getCachedConfig()
      .then((cfg) => {
        if (!cancelled) loadedConfig = cfg;
      })
      .catch(() => {
        // fall back to match metadata below
      });

    return () => {
      cancelled = true;
    };
  });

  $effect(() => {
    const ver = match.version;
    let cancelled = false;

    loadDdragonBundle(ver)
      .then((bundle) => {
        if (!cancelled) ddragon = bundle;
      })
      .catch(() => {});

    return () => {
      cancelled = true;
    };
  });

  const matchRegion = $derived.by(() => {
    const fromProp = region?.trim();
    if (fromProp) return fromProp;

    const fromConfig = loadedConfig?.riot_region?.trim();
    if (fromConfig) return fromConfig;

    const matchMeta = match as { region?: string; platformId?: string };
    return matchMeta.region?.trim() || matchMeta.platformId?.trim() || "eun1";
  });

  const ddragonVersion = $derived(ddragon?.version ?? match.version ?? "15.1.1");
  const playerChampion = $derived(champions[match.championId]);

  const kda = $derived(
    ((match.kills + match.assists) / Math.max(match.deaths, 1)).toFixed(2)
  );

  const killParticipation = $derived(
    Math.round(
      match.killParticipation <= 1
        ? match.killParticipation * 100
        : match.killParticipation
    )
  );

  function getItemName(itemId: number) {
    return ddragon?.items[itemId] ?? `Item ${itemId}`;
  }

  function getItemIcon(itemId: number) {
    return `https://ddragon.leagueoflegends.com/cdn/${ddragonVersion}/img/item/${itemId}.png`;
  }

  function getSpellInfo(spellId: number) {
    return (
      ddragon?.spells[spellId] ?? {
        id: spellId,
        name: `Spell ${spellId}`,
        icon: ""
      }
    );
  }

  function getStyleInfo(styleId: number) {
    return (
      ddragon?.styles[styleId] ?? {
        id: styleId,
        name: `Style ${styleId}`,
        icon: ""
      }
    );
  }

  function formatDuration(seconds: number) {
    const minutes = Math.floor(seconds / 60);
    const remaining = seconds % 60;
    return `${minutes}:${String(remaining).padStart(2, "0")}`;
  }

  function formatDate(timestamp: number) {
    return new Date(timestamp).toLocaleString();
  }

  function getChampion(player: TeamPlayer) {
    return champions[player.championId];
  }

  function getRole(role: number | string | null | undefined) {
    if (typeof role === "string") {
      const normalized = role.toUpperCase();
      const byName: Record<string, string> = {
        TOP: "Top",
        JUNGLE: "Jungle",
        JNG: "Jungle",
        MIDDLE: "Middle",
        MID: "Middle",
        BOTTOM: "Bottom",
        BOT: "Bottom",
        ADC: "Bottom",
        UTILITY: "Support",
        SUPPORT: "Support",
        SUP: "Support"
      };
      return byName[normalized] ?? role;
    }

    const roles: Record<number, string> = {
      1: "Jungle",
      2: "Support",
      3: "Bottom",
      4: "Top",
      5: "Middle"
    };

    return roles[Number(role)] ?? `Role ${role}`;
  }

  function normalizeRiotId(name?: string | null, tag?: string | null) {
    const n = name?.trim().toLowerCase() ?? "";
    const t = tag?.trim().toLowerCase() ?? "";
    return n && t ? `${n}#${t}` : "";
  }

  const currentRiotId = $derived(
    normalizeRiotId(match.riotUserName, match.riotTagLine)
  );

  function isCurrentPlayer(player: TeamPlayer) {
    const playerRiotId = normalizeRiotId(
      player.riotUserName,
      player.riotTagLine
    );

    if (currentRiotId && playerRiotId) {
      return playerRiotId === currentRiotId;
    }

    return player.championId === match.championId;
  }

  const ROLE_ORDER: Record<number, number> = {
    4: 0,
    1: 1,
    5: 2,
    3: 3,
    2: 4
  };

  function getRoleSortIndex(role: number | string | null | undefined) {
    if (typeof role === "string") {
      const normalized = role.toUpperCase();
      if (normalized === "TOP") return 0;
      if (normalized === "JUNGLE" || normalized === "JNG") return 1;
      if (normalized === "MIDDLE" || normalized === "MID") return 2;
      if (normalized === "BOTTOM" || normalized === "BOT" || normalized === "ADC") return 3;
      if (normalized === "UTILITY" || normalized === "SUPPORT" || normalized === "SUP") return 4;
      return 99;
    }

    return ROLE_ORDER[Number(role)] ?? 99;
  }

  function sortTeamByRole(players: TeamPlayer[] | null | undefined) {
    return [...(players ?? [])].sort(
      (a, b) => getRoleSortIndex(a.role) - getRoleSortIndex(b.role)
    );
  }

  const teamASorted = $derived(sortTeamByRole(match.teamA));
  const teamBSorted = $derived(sortTeamByRole(match.teamB));

  function handleKeydown(event: KeyboardEvent) {
    if (event.key === "Escape") {
      onclose();
    }
  }

  async function handleUggClick(event: MouseEvent, player: TeamPlayer) {
    event.preventDefault();
    try {
      await openUggPlayerProfile(player, matchRegion);
    } catch {
      // ignore opener errors inside modal
    }
  }

  const spellRows = $derived(
    (match.summonerSpells ?? [])
      .filter((id) => id > 0)
      .map((spellId) => ({
        id: spellId,
        spell: getSpellInfo(spellId)
      }))
  );

  const runeStyleRows = $derived(
    [
      { label: "Primary style", id: match.primaryStyle },
      { label: "Secondary style", id: match.subStyle }
    ].map((entry) => ({
      ...entry,
      style: getStyleInfo(entry.id)
    }))
  );

  $effect(() => {
    if (dialogElement && !dialogElement.open) {
      dialogElement.showModal();
    }
  });
</script>

<svelte:window onkeydown={handleKeydown} />

<div
  class="modal-backdrop"
  role="presentation"
  onclick={(event) => {
    if (event.target === event.currentTarget) onclose();
  }}
>
  <dialog
    bind:this={dialogElement}
    class="match-modal"
    aria-label="Match details"
    onclose={onclose}
  >
    <header class="modal-header">
      <div>
        <span class="eyebrow">MATCH DETAILS</span>
        <h2>{match.win ? "Victory" : "Defeat"}</h2>
        <p>
          {getQueueNameFromMatch(match.queueType)}
          <span>·</span>
          {formatDuration(match.matchDuration)}
          <span>·</span>
          {formatDate(match.matchCreationTime)}
        </p>
      </div>

      <button
        type="button"
        class="close-button"
        onclick={onclose}
        aria-label="Close match details"
      >
        ✕
      </button>
    </header>

    <div class="player-summary">
      {#if playerChampion}
        <img
          class="player-champion"
          src={playerChampion.image}
          alt={playerChampion.name}
        />
      {:else}
        <div class="player-champion placeholder">
          {match.championId}
        </div>
      {/if}

      <div class="player-info">
        <strong>{playerChampion?.name ?? `Champion #${match.championId}`}</strong>
        <span>Level {match.level} · {match.riotUserName}#{match.riotTagLine}</span>
      </div>

      <div class="player-kda">
        <strong>{match.kills} / {match.deaths} / {match.assists}</strong>
        <span>{kda} KDA</span>
      </div>
    </div>

    <nav class="modal-tabs" aria-label="Match detail sections">
      <button
        type="button"
        class={{ active: activeTab === "overview" }}
        onclick={() => (activeTab = "overview")}
      >
        Overview
      </button>
      <button
        type="button"
        class={{ active: activeTab === "build" }}
        onclick={() => (activeTab = "build")}
      >
        Build & Runes
      </button>
      <button
        type="button"
        class={{ active: activeTab === "teams" }}
        onclick={() => (activeTab = "teams")}
      >
        Teams
      </button>
    </nav>

    <div class="modal-content">
      {#if activeTab === "overview"}
        <div class="stats-grid">
          <div class="stat"><span>CS</span><strong>{match.cs}</strong></div>
          <div class="stat"><span>Damage</span><strong>{match.damage.toLocaleString()}</strong></div>
          <div class="stat"><span>Gold</span><strong>{match.gold.toLocaleString()}</strong></div>
          <div class="stat"><span>Vision</span><strong>{match.visionScore}</strong></div>
          <div class="stat"><span>KP</span><strong>{killParticipation}%</strong></div>
          <div class="stat"><span>Streak</span><strong>{match.maximumKillStreak}</strong></div>
          <div class="stat"><span>Jungle CS</span><strong>{match.jungleCs}</strong></div>
          <div class="stat"><span>Queue</span><strong>{getQueueNameFromMatch(match.queueType)}</strong></div>
        </div>

        <div class="extra-stats">
          <div><span>Hard Carry</span><strong>{match.psHardCarry}</strong></div>
          <div><span>Team Play</span><strong>{match.psTeamPlay}</strong></div>
          <div><span>Lane</span><strong>{match.laneResult ?? "—"}</strong></div>
        </div>

        {#if match.lpInfo}
          <div class="lp-section">
            <h3>Ranked progress</h3>
            <div class="lp-info">
              <strong>{match.lpInfo.lp} LP</strong>
              <span>
                {match.lpInfo.promotedTo
                  ? `${match.lpInfo.promotedTo.tier} ${match.lpInfo.promotedTo.rank}`
                  : "Rank progress"}
              </span>
            </div>
          </div>
        {/if}
      {:else if activeTab === "build"}
        <section class="build-section">
          <h3>Items</h3>
          <div class="item-list">
            {#each (match.items ?? []).filter((id) => id > 0) as item}
              <div class="item-chip" title={getItemName(item)}>
                <img
                  src={getItemIcon(item)}
                  alt={getItemName(item)}
                  onerror={(event) => {
                    (event.currentTarget as HTMLImageElement).style.display = "none";
                  }}
                />
                <span>{getItemName(item)}</span>
              </div>
            {/each}
            {#if !(match.items ?? []).some((id) => id > 0)}
              <span class="muted">No item data available.</span>
            {/if}
          </div>
        </section>

        <section class="build-section">
          <h3>Summoner spells</h3>
          <div class="id-list">
            {#each spellRows as row (row.id)}
              <div class="spell-chip" title={row.spell.name}>
                {#if row.spell.icon}
                  <img
                    src={row.spell.icon}
                    alt={row.spell.name}
                    onerror={(event) => {
                      (event.currentTarget as HTMLImageElement).style.display = "none";
                    }}
                  />
                {/if}
                <span>{row.spell.name}</span>
              </div>
            {/each}
            {#if spellRows.length === 0}
              <span class="muted">No spell data available.</span>
            {/if}
          </div>
        </section>

        <section class="build-section">
          <h3>Additional</h3>
          <div class="extra-stats">
            {#each runeStyleRows as row (row.label)}
              <div>
                <span>{row.label}</span>
                <div class="style-value">
                  {#if row.style.icon}
                    <img
                      src={row.style.icon}
                      alt={row.style.name}
                      onerror={(event) => {
                        (event.currentTarget as HTMLImageElement).style.display = "none";
                      }}
                    />
                  {/if}
                  <strong>{row.style.name}</strong>
                </div>
              </div>
            {/each}
            <div>
              <span>Role</span>
              <strong>{getRole(match.role)}</strong>
            </div>
          </div>
        </section>
      {:else}
        <div class="teams">
          <section class="team-section">
            <h3 class="team-blue">Team A</h3>
            {#each teamASorted as player}
              <div class={{ "team-player": true, "current-player": isCurrentPlayer(player) }}>
                {#if getChampion(player)}
                  <img src={getChampion(player)!.image} alt={getChampion(player)!.name} />
                {:else}
                  <div class="team-placeholder">{player.championId}</div>
                {/if}

                <div class="team-player-info">
                  {#if buildUggPlayerUrl(player, matchRegion)}
                    <a
                      class="player-link"
                      href={buildUggPlayerUrl(player, matchRegion)!}
                      target="_blank"
                      rel="noopener noreferrer"
                      title={`Open ${player.riotUserName}#${player.riotTagLine} on u.gg`}
                      onclick={(event) => void handleUggClick(event, player)}
                    >
                      <strong>{player.riotUserName}#{player.riotTagLine}</strong>
                      <span class="external-arrow">↗</span>
                    </a>
                  {:else}
                    <strong>{player.riotUserName}#{player.riotTagLine}</strong>
                  {/if}
                  <span>{getRole(player.role)} · {player.teamplay}</span>
                </div>

                <div class="team-score">
                  <strong>{player.hardCarry}</strong>
                  <span>Carry</span>
                </div>
              </div>
            {/each}
          </section>

          <section class="team-section">
            <h3 class="team-red">Team B</h3>
            {#each teamBSorted as player}
              <div class={{ "team-player": true, "current-player": isCurrentPlayer(player) }}>
                {#if getChampion(player)}
                  <img src={getChampion(player)!.image} alt={getChampion(player)!.name} />
                {:else}
                  <div class="team-placeholder">{player.championId}</div>
                {/if}

                <div class="team-player-info">
                  {#if buildUggPlayerUrl(player, matchRegion)}
                    <a
                      class="player-link"
                      href={buildUggPlayerUrl(player, matchRegion)!}
                      target="_blank"
                      rel="noopener noreferrer"
                      title={`Open ${player.riotUserName}#${player.riotTagLine} on u.gg`}
                      onclick={(event) => void handleUggClick(event, player)}
                    >
                      <strong>{player.riotUserName}#{player.riotTagLine}</strong>
                      <span class="external-arrow">↗</span>
                    </a>
                  {:else}
                    <strong>{player.riotUserName}#{player.riotTagLine}</strong>
                  {/if}
                  <span>{getRole(player.role)} · {player.teamplay}</span>
                </div>

                <div class="team-score">
                  <strong>{player.hardCarry}</strong>
                  <span>Carry</span>
                </div>
              </div>
            {/each}
          </section>
        </div>
      {/if}
    </div>

    <footer class="modal-footer">
      <span>Match ID: {match.matchId} · {matchRegion.toUpperCase()}</span>
      <button type="button" onclick={onclose}>Close</button>
    </footer>
  </dialog>
</div>

<style>
  .modal-backdrop {
    position: fixed;
    inset: 0;
    z-index: 1000;
    isolation: isolate;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 18px;
    background:
      radial-gradient(
        circle at 50% 35%,
        color-mix(in srgb, var(--accent) 12%, transparent) 0%,
        transparent 65%
      ),
      rgba(4, 7, 13, 0.84);
    backdrop-filter: blur(20px) saturate(140%);
    -webkit-backdrop-filter: blur(20px) saturate(140%);
    animation: fade-in 0.16s ease;
  }

  .match-modal {
    position: relative;
    margin: auto;
    padding: 0;
    display: flex;
    flex-direction: column;
    width: min(860px, 100%);
    max-width: 860px;
    max-height: min(86dvh, 760px);
    overflow: hidden;
    border: 1px solid color-mix(in srgb, var(--border) 75%, #ffffff 25%);
    border-radius: 18px;
    background: color-mix(in srgb, var(--surface) 78%, transparent);
    backdrop-filter: blur(20px) saturate(155%);
    -webkit-backdrop-filter: blur(20px) saturate(155%);
    color: var(--text);
    box-shadow:
      0 24px 64px rgba(0, 0, 0, 0.55),
      inset 0 1px 0 rgba(255, 255, 255, 0.08);
    animation: modal-in 0.18s cubic-bezier(0.16, 1, 0.3, 1);
  }

  .match-modal::backdrop {
    background:
      radial-gradient(
        circle at 50% 35%,
        color-mix(in srgb, var(--accent) 14%, transparent) 0%,
        transparent 68%
      ),
      rgba(3, 6, 12, 0.82);
    backdrop-filter: blur(18px) saturate(135%);
    -webkit-backdrop-filter: blur(18px) saturate(135%);
  }

  .modal-header {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 12px;
    padding: 16px 20px 12px;
    border-bottom: 1px solid var(--border);
    background: linear-gradient(
      180deg,
      rgba(255, 255, 255, 0.05) 0%,
      transparent 100%
    );
    flex-shrink: 0;
  }

  .eyebrow {
    color: var(--accent);
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 1.4px;
    text-transform: uppercase;
  }

  .modal-header h2 {
    margin: 2px 0 4px;
    font-size: 20px;
    font-weight: 700;
    line-height: 1.15;
  }

  .modal-header p {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 0;
    color: var(--text-muted);
    font-size: 11px;
  }

  .close-button {
    width: 30px;
    height: 30px;
    flex-shrink: 0;
    border: 1px solid var(--border);
    border-radius: 9px;
    background: rgba(255, 255, 255, 0.05);
    color: var(--text-muted);
    cursor: pointer;
    transition: border-color 0.15s ease, color 0.15s ease;
  }

  .close-button:hover {
    border-color: var(--accent);
    color: var(--text);
  }

  .player-summary {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 20px;
    border-bottom: 1px solid var(--border);
    background: color-mix(in srgb, var(--accent) 10%, transparent);
    flex-shrink: 0;
  }

  .player-champion {
    width: 48px;
    height: 48px;
    flex-shrink: 0;
    border: 1px solid var(--border);
    border-radius: 11px;
    object-fit: cover;
  }

  .player-champion.placeholder {
    display: grid;
    place-items: center;
    background: var(--hover-bg);
    color: var(--text-muted);
    font-size: 11px;
    font-weight: 700;
  }

  .player-info {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .player-info strong {
    font-size: 14px;
    font-weight: 700;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .player-info span,
  .player-kda span {
    overflow: hidden;
    color: var(--text-muted);
    font-size: 11px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .player-kda {
    display: flex;
    flex-direction: column;
    gap: 2px;
    text-align: right;
    flex-shrink: 0;
  }

  .player-kda strong {
    font-size: 16px;
    font-weight: 800;
  }

  .modal-tabs {
    display: flex;
    flex-direction: row;
    flex-wrap: nowrap;
    gap: 4px;
    padding: 4px 20px 0;
    border-bottom: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.02);
    overflow-x: auto;
    scrollbar-width: none;
    flex-shrink: 0;
  }

  .modal-tabs::-webkit-scrollbar {
    display: none;
  }

  .modal-tabs button {
    flex: 0 0 auto;
    white-space: nowrap;
    padding: 9px 13px;
    border: 0;
    border-bottom: 2px solid transparent;
    background: transparent;
    color: var(--text-muted);
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
    transition: color 0.15s ease, border-color 0.15s ease;
  }

  .modal-tabs button:hover {
    color: var(--text);
  }

  .modal-tabs button.active {
    border-bottom-color: var(--accent);
    color: var(--text);
  }

  .modal-content {
    flex: 1;
    min-height: 180px;
    padding: 16px 20px;
    overflow-y: auto;
  }

  .stats-grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 8px;
  }

  .stat {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 10px 12px;
    border: 1px solid var(--border);
    border-radius: 11px;
    background: rgba(255, 255, 255, 0.03);
  }

  .stat span,
  .extra-stats span,
  .team-score span {
    color: var(--text-muted);
    font-size: 10px;
  }

  .stat strong {
    font-size: 15px;
    font-weight: 700;
  }

  .extra-stats {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 8px;
    margin-top: 10px;
  }

  .extra-stats > div {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 10px 12px;
    border: 1px solid var(--border);
    border-radius: 11px;
    background: rgba(255, 255, 255, 0.025);
  }

  .extra-stats strong {
    font-size: 12px;
  }

  .style-value {
    display: flex;
    align-items: center;
    gap: 7px;
  }

  .style-value img {
    width: 20px;
    height: 20px;
    object-fit: contain;
    flex-shrink: 0;
  }

  .lp-section {
    margin-top: 14px;
  }

  .lp-section h3,
  .build-section h3,
  .team-section h3 {
    margin: 0 0 8px;
    font-size: 12px;
    font-weight: 700;
  }

  .lp-info {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 11px 13px;
    border: 1px solid var(--border);
    border-radius: 11px;
    background: color-mix(in srgb, var(--accent) 10%, transparent);
  }

  .lp-info strong {
    color: var(--accent);
  }

  .lp-info span,
  .muted {
    color: var(--text-muted);
    font-size: 11px;
  }

  .build-section + .build-section {
    margin-top: 16px;
  }

  .item-list,
  .id-list {
    display: flex;
    flex-wrap: wrap;
    gap: 7px;
  }

  .item-chip,
  .spell-chip {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    padding: 4px 9px 4px 4px;
    border: 1px solid var(--border);
    border-radius: 9px;
    background: rgba(255, 255, 255, 0.04);
    font-size: 11px;
  }

  .item-chip img,
  .spell-chip img {
    width: 26px;
    height: 26px;
    border: 1px solid var(--border);
    border-radius: 6px;
    object-fit: cover;
    flex-shrink: 0;
  }

  .teams {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px;
  }

  .team-section {
    padding: 11px 12px;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.025);
  }

  .team-blue {
    color: #62a9ff;
  }

  .team-red {
    color: #ed7777;
  }

  .team-player {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 7px 0;
    border-bottom: 1px solid var(--border);
  }

  .team-player:last-child {
    border-bottom: none;
    padding-bottom: 0;
  }

  .team-player.current-player {
    margin: 2px -5px;
    padding: 7px 9px;
    border: 1px solid color-mix(in srgb, var(--accent) 48%, var(--border));
    border-left: 3px solid var(--accent);
    border-radius: 9px;
    background: color-mix(in srgb, var(--accent) 14%, transparent);
  }

  .team-player.current-player + .team-player,
  .team-player:has(+ .team-player.current-player) {
    border-bottom-color: transparent;
  }

  .team-player img,
  .team-placeholder {
    width: 30px;
    height: 30px;
    flex-shrink: 0;
    border: 1px solid var(--border);
    border-radius: 8px;
    object-fit: cover;
  }

  .team-placeholder {
    display: grid;
    place-items: center;
    background: var(--hover-bg);
    color: var(--text-muted);
    font-size: 10px;
  }

  .team-player-info {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .player-link {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    min-width: 0;
    color: inherit;
    text-decoration: none;
  }

  .player-link:hover {
    color: var(--accent);
  }

  .team-player-info strong {
    overflow: hidden;
    font-size: 11px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .external-arrow {
    flex-shrink: 0;
    color: var(--text-muted);
    font-size: 10px;
  }

  .team-player-info span {
    overflow: hidden;
    color: var(--text-muted);
    font-size: 10px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .team-score {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 1px;
    flex-shrink: 0;
  }

  .team-score strong {
    font-size: 11px;
  }

  .modal-footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 11px 20px;
    border-top: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.02);
    flex-shrink: 0;
  }

  .modal-footer span {
    overflow: hidden;
    color: var(--text-muted);
    font-size: 10px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .modal-footer button {
    padding: 7px 14px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.05);
    color: var(--text);
    font-size: 11px;
    font-weight: 600;
    cursor: pointer;
  }

  .modal-footer button:hover {
    border-color: var(--accent);
  }

  @keyframes fade-in {
    from { opacity: 0; }
    to { opacity: 1; }
  }

  @keyframes modal-in {
    from {
      opacity: 0;
      transform: translateY(8px) scale(0.99);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  @media (max-width: 640px) {
    .modal-backdrop {
      padding: 10px;
    }

    .match-modal {
      max-height: 92dvh;
      border-radius: 14px;
    }

    .stats-grid {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }

    .extra-stats,
    .teams {
      grid-template-columns: 1fr;
    }
  }

  .match-modal::backdrop {
    background:
      radial-gradient(
        circle at 50% 35%,
        color-mix(in srgb, var(--accent) 14%, transparent) 0%,
        transparent 68%
      ),
      rgba(3, 6, 12, 0.82);
    backdrop-filter: blur(18px) saturate(135%);
    -webkit-backdrop-filter: blur(18px) saturate(135%);
  }

  /* Dark */
  :global(:root[data-theme="dark"]),
  :global(:root.dark) {
    --modal-backdrop-bg: rgba(4, 7, 13, 0.84);
    --modal-dialog-backdrop-bg: rgba(3, 6, 12, 0.82);
  }

  :global(:root[data-theme="dark"]) .modal-backdrop,
  :global(:root.dark) .modal-backdrop {
    background:
      radial-gradient(
        circle at 50% 35%,
        color-mix(in srgb, var(--accent) 14%, transparent) 0%,
        transparent 65%
      ),
      var(--modal-backdrop-bg, rgba(4, 7, 13, 0.84));
  }

  :global(:root[data-theme="dark"]) .match-modal::backdrop,
  :global(:root.dark) .match-modal::backdrop {
    background:
      radial-gradient(
        circle at 50% 35%,
        color-mix(in srgb, var(--accent) 16%, transparent) 0%,
        transparent 68%
      ),
      var(--modal-dialog-backdrop-bg, rgba(3, 6, 12, 0.82));
  }

  /* Light */
  :global(:root:is([data-theme="light"], [data-theme="cherry"], [data-theme="arctic-frost"])) .modal-backdrop,
  :global(:root.light) .modal-backdrop {
    background:
      radial-gradient(
        circle at 50% 35%,
        color-mix(in srgb, var(--accent) 10%, transparent) 0%,
        transparent 65%
      ),
      rgba(226, 232, 240, 0.72);
    backdrop-filter: blur(18px) saturate(135%);
    -webkit-backdrop-filter: blur(18px) saturate(135%);
  }

  :global(:root:is([data-theme="light"], [data-theme="cherry"], [data-theme="arctic-frost"])) .match-modal::backdrop,
  :global(:root.light) .match-modal::backdrop {
    background:
      radial-gradient(
        circle at 50% 35%,
        color-mix(in srgb, var(--accent) 12%, transparent) 0%,
        transparent 68%
      ),
      rgba(203, 213, 225, 0.68);
  }

  :global(:root:is([data-theme="light"], [data-theme="cherry"], [data-theme="arctic-frost"])) .match-modal,
  :global(:root.light) .match-modal {
    border-color: color-mix(in srgb, var(--border) 75%, #0f172a 25%);
    background: color-mix(in srgb, var(--surface) 88%, #ffffff 12%);
    box-shadow:
      0 24px 64px rgba(15, 23, 42, 0.22),
      inset 0 1px 0 rgba(255, 255, 255, 0.65);
  }

  /* Системный fallback, если data-theme не задан */
  @media (prefers-color-scheme: light) {
    :global(:root:not([data-theme])) .modal-backdrop {
      background:
        radial-gradient(
          circle at 50% 35%,
          color-mix(in srgb, var(--accent) 10%, transparent) 0%,
          transparent 65%
        ),
        rgba(226, 232, 240, 0.72);
    }

    :global(:root:not([data-theme])) .match-modal::backdrop {
      background: rgba(203, 213, 225, 0.68);
    }
  }

  /* Сочетание light + solid */
  :global(:root:is([data-theme="light"], [data-theme="cherry"], [data-theme="arctic-frost"])[data-material="solid"]) .modal-backdrop,
  :global(:root:is([data-theme="light"], [data-theme="cherry"], [data-theme="arctic-frost"])[data-material="solid"]) .match-modal::backdrop {
    background: rgba(203, 213, 225, 0.9);
    backdrop-filter: none;
    -webkit-backdrop-filter: none;
  }

  /* Сочетание dark + solid */
  :global(:root[data-theme="dark"][data-material="solid"]) .modal-backdrop,
  :global(:root[data-theme="dark"][data-material="solid"]) .match-modal::backdrop {
    background: rgba(4, 6, 11, 0.92);
    backdrop-filter: none;
    -webkit-backdrop-filter: none;
  }
</style>