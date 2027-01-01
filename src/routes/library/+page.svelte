
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { goto } from "$app/navigation";
  import {
    getLibrary,
    getCachedConfig,
    launchGame,
    formatPlaytime,
    getFavorites,
    addToFavorites,
    removeFromFavorites,
    type OwnedGame,
    detectRiotGames,
    type ExternalGame,
    launchRiotGame,
    detectEpicGames,
    launchEpicGame,
    getSessionHistory,
    type GameSession
  } from "$lib/api";

  import LiquidGlass from "$lib/uix/LiquidGlass.svelte";
  import { language, material, setPanoramaMode } from "$lib/store";
  import { t } from "$lib/i18n";
  import "$lib/styles/library.css";
  import "$lib/styles/panorama.css";

  type FilterMode = "all" | "installed" | "favorites";
  type PlatformFilter = "all" | "steam" | "riot" | "epic";
  type SortMode = "playtime" | "name" | "recent";

  type PanoramaPreview = {
    key: string;
    id: number | string;
    title: string;
    banner: string | null;
    platform: "Steam" | "Riot" | "Epic";
    installed: boolean;
  };

  const RIOT_FAVORITES_STORAGE_KEY = "playle-riot-favorites";
  const EPIC_FAVORITES_STORAGE_KEY = "playle-epic-favorites";
  const PLATFORM_FILTER_STORAGE_KEY = "playle-platform-filter";
  const FILTER_BY_STORAGE_KEY = "playle-filter-by";
  const SHOW_DLC_STORAGE_KEY = "playle-show-dlc";
  const PANORAMA_MODE_STORAGE_KEY = "playle-panorama-view";

  const NON_GAME_APP_IDS = new Set([228980]);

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

    const name = game.name.trim();

    return !NON_GAME_NAME_PATTERNS.some((pattern) => pattern.test(name));
  }

  function formatError(e: unknown, fallback: string): string {
    if (typeof e === "string") return e;
    if (e instanceof Error) return e.message;
    return fallback;
  }

  function readStorage(key: string): string | null {
    try {
      return localStorage.getItem(key);
    } catch {
      return null;
    }
  }

  function writeStorage(key: string, value: string): void {
    try {
      localStorage.setItem(key, value);
    } catch {
      // Ignore storage quota / private mode errors.
    }
  }

  function loadExternalFavorites(key: string): string[] {
    const raw = readStorage(key);

    if (!raw) return [];

    try {
      const parsed = JSON.parse(raw);

      return Array.isArray(parsed)
        ? parsed.filter((item): item is string => typeof item === "string")
        : [];
    } catch {
      return [];
    }
  }

  function loadPlatformFilter(): PlatformFilter {
    const saved = readStorage(PLATFORM_FILTER_STORAGE_KEY);

    return saved === "all" || saved === "steam" || saved === "riot" || saved === "epic"
      ? saved
      : "all";
  }

  function loadFilterBy(): FilterMode {
    const saved = readStorage(FILTER_BY_STORAGE_KEY);

    return saved === "all" || saved === "installed" || saved === "favorites"
      ? saved
      : "all";
  }

  function dateLocale(lang: string): string {
    if (lang === "ru") return "ru-RU";
    if (lang === "pl") return "pl-PL";
    return "en-US";
  }

  let games = $state<OwnedGame[]>([]);
  let favorites = $state<number[]>([]);
  let riotFavorites = $state<string[]>([]);
  let epicFavorites = $state<string[]>([]);

  let loading = $state(true);
  let dlcLoading = $state(false);
  let error = $state<string | null>(null);

  let search = $state("");
  let sortBy = $state<SortMode>("playtime");
  let filterBy = $state<FilterMode>("all");
  let platformFilter = $state<PlatformFilter>("all");

  let needsSteamId = $state(false);

  let favoriteLoading = $state<Set<number>>(new Set());
  let actionLoading = $state<Set<number>>(new Set());
  let riotActionLoading = $state<Set<string>>(new Set());

  let showDlc = $state(false);
  let panoramaMode = $state(false);

  let selectedPanoramaKey = $state<string | null>(null);

  type BackdropLayer = {
    id: number;
    url: string;
    direction: 1 | -1 | 0;
    leaving: boolean;
  };

  let backdropLayers = $state<BackdropLayer[]>([]);
  let backdropLayerSeq = 0;
  let lastBackdropKey = "";
  let lastBackdropIndex = -1;
  let lastBackdropSwitchAt = 0;
  let backdropCleanupTimer: ReturnType<typeof setTimeout> | undefined;

  let riotGames = $state<ExternalGame[]>([]);
  let epicGames = $state<ExternalGame[]>([]);
  let sessionHistory = $state<GameSession[]>([]);
  let domMaterial = $state<string | undefined>(undefined);

  let libraryRequestId = 0;

  const isLiquidGlass = $derived(
    ($material || domMaterial) === "liquid-glass"
  );

  const normalizedQuery = $derived(search.trim().toLowerCase());

  const favoriteSet = $derived(new Set(favorites));
  const riotFavoriteSet = $derived(new Set(riotFavorites));
  const epicFavoriteSet = $derived(new Set(epicFavorites));

  function setPanoramaState(next: boolean, persist = true) {
    panoramaMode = next;

    if (!next) {
      selectedPanoramaKey = null;
    }

    if (persist) {
      writeStorage(PANORAMA_MODE_STORAGE_KEY, String(next));
    }

    setPanoramaMode(next);
  }

  function exitPanorama() {
    setPanoramaState(false, true);
  }

  function togglePanorama() {
    setPanoramaState(!panoramaMode, true);
  }

  onMount(() => {
    let active = true;

    domMaterial = document.documentElement.dataset.material;

    riotFavorites = loadExternalFavorites(RIOT_FAVORITES_STORAGE_KEY);
    epicFavorites = loadExternalFavorites(EPIC_FAVORITES_STORAGE_KEY);
    platformFilter = loadPlatformFilter();
    filterBy = loadFilterBy();

    const savedPanorama =
      readStorage(PANORAMA_MODE_STORAGE_KEY) === "true";

    setPanoramaState(savedPanorama, false);

    const observer = new MutationObserver(() => {
      domMaterial = document.documentElement.dataset.material;
    });

    observer.observe(document.documentElement, {
      attributes: true,
      attributeFilter: ["data-material"]
    });

    function handleKeydown(event: KeyboardEvent) {
      if (!panoramaMode) return;

      const target = event.target;

      if (
        target instanceof HTMLElement &&
        target.closest(
          "input, textarea, select, [contenteditable='true']"
        )
      ) {
        return;
      }

      const key = event.key.toLowerCase();

      if (key === "escape") {
        event.preventDefault();
        exitPanorama();
        return;
      }

      if (
        key === "arrowleft" ||
        key === "arrowright" ||
        key === "a" ||
        key === "d"
      ) {
        if (panoramaItems.length === 0) return;

        const step =
          key === "arrowright" || key === "d" ? 1 : -1;

        event.preventDefault();
        stepPanorama(step);
        return;
      }

      if (key === "enter" && !event.repeat) {
        const interactive =
          target instanceof HTMLElement &&
          target.closest(
            "button, a, input, textarea, select, [role='button'], [contenteditable='true']"
          );

        if (interactive) return;

        event.preventDefault();
        playPanoramaGame();
      }
    }

    window.addEventListener("keydown", handleKeydown);

    async function loadLibrary() {
      const requestId = ++libraryRequestId;

      try {
        const config = await getCachedConfig();

        if (!active || requestId !== libraryRequestId) return;

        needsSteamId = !config.steam_id64?.trim();
        showDlc = readStorage(SHOW_DLC_STORAGE_KEY) === "true";

        const [
          library,
          favoriteIds,
          detectedRiotGames,
          detectedEpicGames,
          sessions
        ] = await Promise.all([
          getLibrary(showDlc),
          getFavorites(),
          detectRiotGames(),
          detectEpicGames(),
          getSessionHistory().catch(() => [] as GameSession[])
        ]);

        if (!active || requestId !== libraryRequestId) return;

        games = library.filter(isActualGame);
        favorites = favoriteIds;
        riotGames = detectedRiotGames;
        epicGames = detectedEpicGames;
        sessionHistory = sessions;
      } catch (e) {
        if (!active || requestId !== libraryRequestId) return;

        error = formatError(
          e,
          t("library.loadError", $language)
        );
      } finally {
        if (active && requestId === libraryRequestId) {
          loading = false;
        }
      }
    }

    void loadLibrary();

    return () => {
      active = false;

      if (parallaxFrame !== 0) {
        cancelAnimationFrame(parallaxFrame);
        parallaxFrame = 0;
      }

      observer.disconnect();
      window.removeEventListener("keydown", handleKeydown);
    };
  });

  $effect(() => {
    writeStorage(PLATFORM_FILTER_STORAGE_KEY, platformFilter);
  });

  $effect(() => {
    writeStorage(FILTER_BY_STORAGE_KEY, filterBy);
  });

  let filtered = $derived.by(() => {
    if (platformFilter === "riot" || platformFilter === "epic") return [];

    const list = games.filter((game) => {
      if (filterBy === "installed" && !game.installed) return false;

      if (
        filterBy === "favorites" &&
        !favoriteSet.has(game.app_id)
      ) {
        return false;
      }

      if (
        normalizedQuery &&
        !game.name.toLowerCase().includes(normalizedQuery)
      ) {
        return false;
      }

      return true;
    });

    if (sortBy === "playtime") {
      list.sort(
        (a, b) => b.playtime_minutes - a.playtime_minutes
      );
    } else if (sortBy === "name") {
      list.sort((a, b) => a.name.localeCompare(b.name));
    } else if (sortBy === "recent") {
      list.sort(
        (a, b) => (b.last_played ?? 0) - (a.last_played ?? 0)
      );
    }

    return list;
  });

  let filteredRiot = $derived.by(() => {
    if (platformFilter === "steam" || platformFilter === "epic") return [];

    const list = riotGames.filter((game) => {
      if (filterBy === "installed" && !game.installed) {
        return false;
      }

      if (
        filterBy === "favorites" &&
        !riotFavoriteSet.has(game.id)
      ) {
        return false;
      }

      if (
        normalizedQuery &&
        !game.name.toLowerCase().includes(normalizedQuery)
      ) {
        return false;
      }

      return true;
    });

    if (sortBy === "name") {
      list.sort((a, b) => a.name.localeCompare(b.name));
    }

    return list;
  });

  const epicSessionStats = $derived.by(() => {
    const map = new Map<
      string,
      { seconds: number; lastPlayed: number | null }
    >();

    for (const session of sessionHistory) {
      if (session.platform !== "epic") continue;

      const key = session.gameId || session.gameName;
      const current = map.get(key) ?? {
        seconds: 0,
        lastPlayed: null
      };

      current.seconds += session.durationSeconds;
      current.lastPlayed =
        current.lastPlayed === null
          ? session.startedAt
          : Math.max(current.lastPlayed, session.startedAt);

      map.set(key, current);
    }

    return map;
  });

  function getEpicMinutes(gameId: string): number {
    const stats = epicSessionStats.get(gameId);
    return stats ? Math.round(stats.seconds / 60) : 0;
  }

  function getEpicLastPlayed(gameId: string): number | null {
    return epicSessionStats.get(gameId)?.lastPlayed ?? null;
  }

  let filteredEpic = $derived.by(() => {
    if (platformFilter === "steam" || platformFilter === "riot") return [];

    const list = epicGames.filter((game) => {
      if (filterBy === "installed" && !game.installed) {
        return false;
      }

      if (
        filterBy === "favorites" &&
        !epicFavoriteSet.has(game.id)
      ) {
        return false;
      }

      if (
        normalizedQuery &&
        !game.name.toLowerCase().includes(normalizedQuery)
      ) {
        return false;
      }

      return true;
    });

    if (sortBy === "playtime") {
      list.sort(
        (a, b) => getEpicMinutes(b.id) - getEpicMinutes(a.id)
      );
    } else if (sortBy === "recent") {
      list.sort(
        (a, b) =>
          (getEpicLastPlayed(b.id) ?? 0) -
          (getEpicLastPlayed(a.id) ?? 0)
      );
    } else if (sortBy === "name") {
      list.sort((a, b) => a.name.localeCompare(b.name));
    }

    return list;
  });

  let stats = $derived.by(() => {
    let totalPlaytime = 0;
    let steamInstalled = 0;
    let steamFavorites = 0;

    for (const game of games) {
      totalPlaytime += game.playtime_minutes;

      if (game.installed) steamInstalled++;
      if (favoriteSet.has(game.app_id)) steamFavorites++;
    }

    let riotInstalled = 0;
    let riotFavs = 0;

    for (const game of riotGames) {
      if (game.installed) riotInstalled++;
      if (riotFavoriteSet.has(game.id)) riotFavs++;
    }

    let epicInstalled = 0;
    let epicFavs = 0;

    for (const game of epicGames) {
      if (game.installed) epicInstalled++;
      if (epicFavoriteSet.has(game.id)) epicFavs++;
      totalPlaytime += getEpicMinutes(game.id);
    }

    return {
      totalPlaytime,
      totalGamesCount: games.length + riotGames.length + epicGames.length,
      installedCount: steamInstalled + riotInstalled + epicInstalled,
      favoriteCount: steamFavorites + riotFavs + epicFavs
    };
  });

  let filteredCount = $derived(
    filtered.length + filteredRiot.length + filteredEpic.length
  );

  const panoramaItems = $derived.by<PanoramaPreview[]>(() => {
    const steamItems: PanoramaPreview[] = filtered.map((game) => ({
      key: `steam-${game.app_id}`,
      id: game.app_id,
      title: game.name,
      banner: game.header_image ?? null,
      platform: "Steam",
      installed: game.installed
    }));

    const riotItems: PanoramaPreview[] = filteredRiot.map((game) => ({
      key: `riot-${game.id}`,
      id: game.id,
      title: game.name,
      banner: game.banner ?? null,
      platform: "Riot",
      installed: game.installed
    }));

    const epicItems: PanoramaPreview[] = filteredEpic.map((game) => ({
      key: `epic-${game.id}`,
      id: game.id,
      title: game.name,
      banner: game.banner ?? null,
      platform: "Epic",
      installed: game.installed
    }));

    if (platformFilter === "steam") return steamItems;
    if (platformFilter === "riot") return riotItems;
    if (platformFilter === "epic") return epicItems;

    return [...steamItems, ...riotItems, ...epicItems];
  });

  const heroPanorama = $derived.by<PanoramaPreview | null>(() => {
    if (!panoramaMode || panoramaItems.length === 0) {
      return null;
    }

    return (
      panoramaItems.find(
        (item) => item.key === selectedPanoramaKey
      ) ?? panoramaItems[0]
    );
  });

  function getHeroBackdropUrl(item: PanoramaPreview): string {
    return item.platform === "Steam"
      ? getBanner(String(item.id))
      : (item.banner ?? "");
  }

  $effect(() => {
    const hero = heroPanorama;

    if (!hero) {
      if (backdropCleanupTimer) clearTimeout(backdropCleanupTimer);
      backdropLayers = [];
      lastBackdropKey = "";
      lastBackdropIndex = -1;
      return;
    }

    const url = getHeroBackdropUrl(hero);

    if (!url) {
      if (backdropCleanupTimer) clearTimeout(backdropCleanupTimer);
      backdropLayers = [];
      lastBackdropKey = hero.key;
      return;
    }

    if (hero.key === lastBackdropKey) return;

    const items = panoramaItems;
    const index = items.findIndex((item) => item.key === hero.key);
    const now = performance.now();
    const fast = now - lastBackdropSwitchAt < 320;

    let direction: 1 | -1 | 0 = 1;

    if (fast) {
      direction = 0;
    } else if (lastBackdropIndex >= 0 && index >= 0) {
      direction = index >= lastBackdropIndex ? 1 : -1;
    }

    const entering: BackdropLayer = {
      id: ++backdropLayerSeq,
      url,
      direction,
      leaving: false
    };

    backdropLayers = untrack(() =>
      [
        ...backdropLayers.map((layer) => ({ ...layer, leaving: true })),
        entering
      ].slice(-2)
    );

    lastBackdropKey = hero.key;
    lastBackdropIndex = index;
    lastBackdropSwitchAt = now;

    if (backdropCleanupTimer) clearTimeout(backdropCleanupTimer);
    backdropCleanupTimer = setTimeout(() => {
      backdropLayers = backdropLayers.filter((layer) => !layer.leaving);
    }, 1400);
  });

  // Preload the backdrops next to the current game for a smooth switch.
  const preloadedBackdrops = new Set<string>();

  $effect(() => {
    const hero = heroPanorama;

    if (!hero || !panoramaMode) return;

    const items = panoramaItems;
    const index = items.findIndex((item) => item.key === hero.key);

    for (const offset of [-1, 1]) {
      const item = items[index + offset];
      if (!item) continue;

      const url = getHeroBackdropUrl(item);
      if (!url || preloadedBackdrops.has(url)) continue;

      preloadedBackdrops.add(url);

      const preloader = new Image();
      preloader.src = url;
    }
  });

  const panoramaPosition = $derived(
    heroPanorama
      ? panoramaItems.findIndex((item) => item.key === heroPanorama.key) + 1
      : 0
  );

  function stepPanorama(step: number) {
    if (panoramaItems.length === 0) return;

    const currentIndex = panoramaItems.findIndex(
      (item) => item.key === heroPanorama?.key
    );
    const nextIndex =
      (currentIndex + step + panoramaItems.length) %
      panoramaItems.length;

    selectPanoramaItem(panoramaItems[nextIndex].key);
  }

  function selectPanoramaItem(key: string) {
    selectedPanoramaKey = key;

    requestAnimationFrame(() => {
      const strip = document.querySelector<HTMLElement>(
        ".panorama-strip"
      );

      if (!strip) return;

      const cards = strip.querySelectorAll<HTMLElement>(
        "[data-panorama-key]"
      );

      const selectedCard = Array.from(cards).find(
        (card) => card.dataset.panoramaKey === key
      );

      selectedCard?.scrollIntoView({
        behavior: "smooth",
        block: "nearest",
        inline: "nearest"
      });
    });
  }

  function pickRandomPanoramaGame() {
    if (panoramaItems.length === 0) return;

    const others = panoramaItems.filter(
      (item) => item.key !== heroPanorama?.key
    );
    const pool = others.length > 0 ? others : panoramaItems;
    const pick = pool[Math.floor(Math.random() * pool.length)];

    selectPanoramaItem(pick.key);
  }

  let parallaxFrame = 0;
  let parallaxElement: HTMLElement | null = null;
  let parallaxPointer: { x: number; y: number } | null = null;

  function applyPanoramaParallax() {
    parallaxFrame = 0;

    const element = parallaxElement;
    const pointer = parallaxPointer;
    parallaxPointer = null;

    if (!element || !pointer) return;

    const width = window.innerWidth;
    const height = window.innerHeight;

    if (width === 0 || height === 0) return;

    const x = (pointer.x / width - 0.5) * 2;
    const y = (pointer.y / height - 0.5) * 2;

    element.style.setProperty("--panorama-px", x.toFixed(3));
    element.style.setProperty("--panorama-py", y.toFixed(3));
  }

  function handlePanoramaPointerMove(event: MouseEvent) {
    if (!panoramaMode) return;

    parallaxElement = event.currentTarget as HTMLElement;
    parallaxPointer = { x: event.clientX, y: event.clientY };

    if (parallaxFrame !== 0) return;

    parallaxFrame = requestAnimationFrame(applyPanoramaParallax);
  }

  function handlePanoramaPointerLeave(event: MouseEvent) {
    const element = event.currentTarget as HTMLElement;

    parallaxPointer = null;

    if (parallaxFrame !== 0) {
      cancelAnimationFrame(parallaxFrame);
      parallaxFrame = 0;
    }

    element.style.setProperty("--panorama-px", "0");
    element.style.setProperty("--panorama-py", "0");
  }

  function setBusy<T>(
    target: Set<T>,
    key: T,
    busy: boolean
  ): Set<T> {
    const next = new Set(target);

    if (busy) next.add(key);
    else next.delete(key);

    return next;
  }

  async function toggleFavorite(appId: number) {
    if (favoriteLoading.has(appId)) return;

    favoriteLoading = setBusy(favoriteLoading, appId, true);

    try {
      favorites = favoriteSet.has(appId)
        ? await removeFromFavorites(appId)
        : await addToFavorites(appId);
    } catch (e) {
      error = formatError(
        e,
        t("library.loadError", $language)
      );
    } finally {
      favoriteLoading = setBusy(
        favoriteLoading,
        appId,
        false
      );
    }
  }

  function toggleRiotFavorite(id: string) {
    const next = riotFavoriteSet.has(id)
      ? riotFavorites.filter((item) => item !== id)
      : [...riotFavorites, id];

    riotFavorites = next;

    writeStorage(
      RIOT_FAVORITES_STORAGE_KEY,
      JSON.stringify(next)
    );
  }

  function toggleEpicFavorite(id: string) {
    const next = epicFavoriteSet.has(id)
      ? epicFavorites.filter((item) => item !== id)
      : [...epicFavorites, id];

    epicFavorites = next;

    writeStorage(
      EPIC_FAVORITES_STORAGE_KEY,
      JSON.stringify(next)
    );
  }

  async function toggleDlc() {
    const nextShowDlc = !showDlc;
    const requestId = ++libraryRequestId;

    showDlc = nextShowDlc;

    writeStorage(
      SHOW_DLC_STORAGE_KEY,
      String(nextShowDlc)
    );

    dlcLoading = true;
    error = null;

    try {
      const library = await getLibrary(nextShowDlc);

      if (requestId !== libraryRequestId) return;

      games = library.filter(isActualGame);
    } catch (e) {
      if (requestId !== libraryRequestId) return;

      error = formatError(
        e,
        t("library.loadError", $language)
      );
    } finally {
      if (requestId === libraryRequestId) {
        dlcLoading = false;
      }
    }
  }

  function handlePanoramaWheel(event: WheelEvent) {
    if (!panoramaMode) return;

    const element = event.currentTarget as HTMLElement | null;

    if (!element || element.scrollWidth <= element.clientWidth) {
      return;
    }

    if (Math.abs(event.deltaY) > Math.abs(event.deltaX)) {
      element.scrollLeft += event.deltaY;
      event.preventDefault();
    }
  }

  async function play(appId: number) {
    if (actionLoading.has(appId)) return;

    actionLoading = setBusy(actionLoading, appId, true);
    error = null;

    try {
      await launchGame(appId);
    } catch (e) {
      error = formatError(
        e,
        t("library.launchError", $language)
      );
    } finally {
      actionLoading = setBusy(
        actionLoading,
        appId,
        false
      );
    }
  }

  async function playRiot(game: ExternalGame) {
    if (riotActionLoading.has(game.id)) return;

    riotActionLoading = setBusy(
      riotActionLoading,
      game.id,
      true
    );

    error = null;

    try {
      await launchRiotGame(game.id);
    } catch (e) {
      error = formatError(
        e,
        t("library.launchError", $language)
      );
    } finally {
      riotActionLoading = setBusy(
        riotActionLoading,
        game.id,
        false
      );
    }
  }

  async function playEpic(game: ExternalGame) {
    if (riotActionLoading.has(game.id)) return;

    riotActionLoading = setBusy(
      riotActionLoading,
      game.id,
      true
    );

    error = null;

    try {
      await launchEpicGame(game.id);
    } catch (e) {
      error = formatError(
        e,
        t("library.launchError", $language)
      );
    } finally {
      riotActionLoading = setBusy(
        riotActionLoading,
        game.id,
        false
      );
    }
  }

  function playPanoramaGame() {
    if (!heroPanorama) return;

    if (heroPanorama.platform === "Steam") {
      void play(Number(heroPanorama.id));
      return;
    }

    if (heroPanorama.platform === "Epic") {
      const game = epicGames.find(
        (item) => item.id === heroPanorama.id
      );

      if (game) void playEpic(game);
      return;
    }

    const game = riotGames.find(
      (item) => item.id === heroPanorama.id
    );

    if (game) void playRiot(game);
  }

  function openPanoramaGame() {
    if (!heroPanorama) return;

    if (heroPanorama.platform === "Steam") {
      void goto(`/game/${heroPanorama.id}`);
    } else if (heroPanorama.platform === "Epic") {
      void goto(`/game/epic/${heroPanorama.id}`);
    } else {
      void goto(`/game/riot/${heroPanorama.id}`);
    }
  }

  function openGame(appId: number) {
    void goto(`/game/${appId}`);
  }

  function openRiotGame(appId: string) {
    void goto(`/game/riot/${appId}`);
  }

  function openEpicGame(appId: string) {
    void goto(`/game/epic/${appId}`);
  }

  function handleCardKeydown(
    event: KeyboardEvent,
    game: OwnedGame
  ) {
    if (event.key !== "Enter" && event.key !== " ") return;

    event.preventDefault();

    if (panoramaMode) {
      selectPanoramaItem(`steam-${game.app_id}`);
    } else {
      openGame(game.app_id);
    }
  }

  function handleRiotCardKeydown(
    event: KeyboardEvent,
    game: ExternalGame
  ) {
    if (event.key !== "Enter" && event.key !== " ") return;

    event.preventDefault();

    if (panoramaMode) {
      selectPanoramaItem(`riot-${game.id}`);
    } else {
      openRiotGame(game.id);
    }
  }

  function handleEpicCardKeydown(
    event: KeyboardEvent,
    game: ExternalGame
  ) {
    if (event.key !== "Enter" && event.key !== " ") return;

    event.preventDefault();

    if (panoramaMode) {
      selectPanoramaItem(`epic-${game.id}`);
    } else {
      openEpicGame(game.id);
    }
  }

  function hideImage(event: Event) {
    if (event.currentTarget instanceof HTMLImageElement) {
      event.currentTarget.style.display = "none";
    }
  }

  function getBanner(gameId: string){
    return `https://cdn.cloudflare.steamstatic.com/steam/apps/${Number(gameId)}/library_hero.jpg`
  }

  
</script>

{#snippet gameCard(game: OwnedGame, index: number)}
  <!-- svelte-ignore a11y_no_noninteractive_element_to_interactive_role -->
  <article
    class={{
      "game-card": true,
      "panorama-selected":
        panoramaMode &&
        heroPanorama?.key === `steam-${game.app_id}`
    }}
    data-panorama-key={`steam-${game.app_id}`}
    onclick={() => {
      if (panoramaMode) {
        selectPanoramaItem(`steam-${game.app_id}`);
      } else {
        openGame(game.app_id);
      }
    }}
    onkeydown={(event) => handleCardKeydown(event, game)}
    role="button"
    tabindex="0"
    aria-label={`${t("library.openGame", $language)} ${game.name}`}
    aria-pressed={
      panoramaMode &&
      heroPanorama?.key === `steam-${game.app_id}`
    }
  >
    <div class="image-wrap">
      {#if game.header_image}
        <img
          src={panoramaMode
            ? heroPanorama?.key === `steam-${game.app_id}`
              ? getBanner(String(game.app_id))
              : `https://cdn.cloudflare.steamstatic.com/steam/apps/${game.app_id}/library_600x900.jpg`
            : game.header_image}
          alt={game.name}
          loading="lazy"
          onerror={(event) => {
            const img = event.currentTarget as HTMLImageElement;

            const fallback =
              `https://cdn.cloudflare.steamstatic.com/steam/apps/${game.app_id}/header.jpg`;

            if (img.src !== fallback) {
              img.src = fallback;
            } else {
              hideImage(event);
            }
          }}
        />
      {:else}
        <div class="placeholder"><span>🎮</span></div>
      {/if}

      <div class="image-gradient"></div>

      <button
        type="button"
        class={{
          "favorite-button": true,
          "is-favorite": favoriteSet.has(game.app_id)
        }}
        disabled={favoriteLoading.has(game.app_id)}
        aria-label={favoriteSet.has(game.app_id)
          ? t("library.unfavorite", $language)
          : t("library.favorite", $language)}
        title={favoriteSet.has(game.app_id)
          ? t("library.unfavorite", $language)
          : t("library.favorite", $language)}
        onclick={(event) => {
          event.stopPropagation();
          void toggleFavorite(game.app_id);
        }}
        onkeydown={(event) => event.stopPropagation()}
      >
        {favoriteSet.has(game.app_id) ? "★" : "☆"}
      </button>

      {#if game.installed}
        <div class="installed-badge">
          <span class="installed-dot"></span>
          {t("library.installed", $language)}
        </div>
      {/if}

      {#if !panoramaMode &&
        sortBy === "playtime" &&
        index < 3 &&
        game.playtime_minutes > 0}
        <div class="rank-badge">
          <span class="rank-number">#{index + 1}</span>
          {t("library.mostPlayedBadge", $language)}
        </div>
      {/if}

      <div class="image-play"><span>▶</span></div>
    </div>

    <div class="info">
      <div class="game-heading">
        <h3 class="name">{game.name}</h3>
      </div>

      <div class="meta">
        <div class="playtime">
          <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <circle cx="12" cy="12" r="9"></circle>
            <path d="M12 7v5l3 2"></path>
          </svg>

          <span>{formatPlaytime(game.playtime_minutes)}</span>
        </div>

        {#if game.last_played}
          <span class="last">
            {t("library.lastPlayed", $language)}
            {new Date(game.last_played * 1000).toLocaleDateString(
              dateLocale($language)
            )}
          </span>
        {:else}
          <span class="last never-played">
            {t("library.neverPlayed", $language)}
          </span>
        {/if}
      </div>

      <button
        type="button"
        class={{
          "play-btn": true,
          installed: game.installed
        }}
        disabled={actionLoading.has(game.app_id)}
        onclick={(event) => {
          event.stopPropagation();
          void play(game.app_id);
        }}
      >
        <span class="play-btn-icon">
          {actionLoading.has(game.app_id)
            ? "…"
            : game.installed
              ? "▶"
              : "↓"}
        </span>

        {game.installed
          ? t("library.play", $language)
          : t("library.install", $language)}

        <svg
          class="play-arrow"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <path d="M5 12h14"></path>
          <path d="m12 5 7 7-7 7"></path>
        </svg>
      </button>
    </div>
  </article>
{/snippet}

{#snippet riotGameCard(game: ExternalGame)}
  <!-- svelte-ignore a11y_no_noninteractive_element_to_interactive_role -->
  <article
    class={{
      "game-card": true,
      "riot-game-card": true,
      "panorama-selected":
        panoramaMode &&
        heroPanorama?.key === `riot-${game.id}`
    }}
    data-panorama-key={`riot-${game.id}`}
    onclick={() => {
      if (panoramaMode) {
        selectPanoramaItem(`riot-${game.id}`);
      } else {
        openRiotGame(game.id);
      }
    }}
    onkeydown={(event) => handleRiotCardKeydown(event, game)}
    role="button"
    tabindex="0"
    aria-label={`${t("library.openGame", $language)} ${game.name}`}
    aria-pressed={
      panoramaMode &&
      heroPanorama?.key === `riot-${game.id}`
    }
  >
    <div class="image-wrap">
      {#if game.banner}
        <img
          src={game.banner}
          alt={game.name}
          class="riot-cover"
          loading="lazy"
          onerror={hideImage}
        />
      {:else}
        <div class="riot-placeholder">🎮</div>
      {/if}

      <div class="image-gradient"></div>

      <button
        type="button"
        class={{
          "favorite-button": true,
          "is-favorite": riotFavoriteSet.has(game.id)
        }}
        aria-label={riotFavoriteSet.has(game.id)
          ? t("library.unfavorite", $language)
          : t("library.favorite", $language)}
        title={riotFavoriteSet.has(game.id)
          ? t("library.unfavorite", $language)
          : t("library.favorite", $language)}
        onclick={(event) => {
          event.stopPropagation();
          toggleRiotFavorite(game.id);
        }}
        onkeydown={(event) => event.stopPropagation()}
      >
        {riotFavoriteSet.has(game.id) ? "★" : "☆"}
      </button>

      {#if game.installed}
        <div class="installed-badge">
          <span class="installed-dot"></span>
          {t("library.installed", $language)}
        </div>
      {/if}

      <div class="riot-platform-badge">
        {game.platform || "RIOT GAMES"}
      </div>

      <div class="image-play"><span>▶</span></div>
    </div>

    <div class="info">
      <div class="game-heading">
        <h3 class="name">{game.name}</h3>
      </div>

      <div class="meta">
        <span class="last">Windows · Riot Client</span>
      </div>

      <button
        type="button"
        class={{
          "play-btn": true,
          installed: game.installed
        }}
        disabled={riotActionLoading.has(game.id)}
        onclick={(event) => {
          event.stopPropagation();
          void playRiot(game);
        }}
      >
        <span class="play-btn-icon">
          {riotActionLoading.has(game.id) ? "…" : "▶"}
        </span>

        {riotActionLoading.has(game.id)
          ? "LAUNCHING..."
          : t("library.play", $language)}

        <svg
          class="play-arrow"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <path d="M5 12h14"></path>
          <path d="m12 5 7 7-7 7"></path>
        </svg>
      </button>
    </div>
  </article>
{/snippet}

{#snippet epicGameCard(game: ExternalGame)}
  <!-- svelte-ignore a11y_no_noninteractive_element_to_interactive_role -->
  <article
    class={{
      "game-card": true,
      "riot-game-card": true,
      "epic-game-card": true,
      "panorama-selected":
        panoramaMode &&
        heroPanorama?.key === `epic-${game.id}`
    }}
    data-panorama-key={`epic-${game.id}`}
    onclick={() => {
      if (panoramaMode) {
        selectPanoramaItem(`epic-${game.id}`);
      } else {
        openEpicGame(game.id);
      }
    }}
    onkeydown={(event) => handleEpicCardKeydown(event, game)}
    role="button"
    tabindex="0"
    aria-label={`${t("library.openGame", $language)} ${game.name}`}
    aria-pressed={
      panoramaMode &&
      heroPanorama?.key === `epic-${game.id}`
    }
  >
    <div class="image-wrap">
      {#if game.banner}
        <img
          src={game.banner}
          alt={game.name}
          class="riot-cover"
          loading="lazy"
          onerror={hideImage}
        />
      {:else}
        <div class="riot-placeholder">🎮</div>
      {/if}

      <div class="image-gradient"></div>

      <button
        type="button"
        class={{
          "favorite-button": true,
          "is-favorite": epicFavoriteSet.has(game.id)
        }}
        aria-label={epicFavoriteSet.has(game.id)
          ? t("library.unfavorite", $language)
          : t("library.favorite", $language)}
        title={epicFavoriteSet.has(game.id)
          ? t("library.unfavorite", $language)
          : t("library.favorite", $language)}
        onclick={(event) => {
          event.stopPropagation();
          toggleEpicFavorite(game.id);
        }}
        onkeydown={(event) => event.stopPropagation()}
      >
        {epicFavoriteSet.has(game.id) ? "★" : "☆"}
      </button>

      {#if game.installed}
        <div class="installed-badge">
          <span class="installed-dot"></span>
          {t("library.installed", $language)}
        </div>
      {/if}

      <div class="riot-platform-badge epic-platform-badge">
        {game.platform || "EPIC GAMES"}
      </div>

      <div class="image-play"><span>▶</span></div>
    </div>

    <div class="info">
      <div class="game-heading">
        <h3 class="name">{game.name}</h3>
      </div>

      <div class="meta">
        <div class="playtime">
          <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <circle cx="12" cy="12" r="9"></circle>
            <path d="M12 7v5l3 2"></path>
          </svg>

          <span>{formatPlaytime(getEpicMinutes(game.id))}</span>
        </div>

        {#if getEpicLastPlayed(game.id)}
          <span class="last">
            {t("library.lastPlayed", $language)}
            {new Date(
              (getEpicLastPlayed(game.id) ?? 0) * 1000
            ).toLocaleDateString(dateLocale($language))}
          </span>
        {:else}
          <span class="last never-played">
            {t("library.neverPlayed", $language)}
          </span>
        {/if}
      </div>

      <button
        type="button"
        class={{
          "play-btn": true,
          installed: game.installed
        }}
        disabled={riotActionLoading.has(game.id)}
        onclick={(event) => {
          event.stopPropagation();
          void playEpic(game);
        }}
      >
        <span class="play-btn-icon">
          {riotActionLoading.has(game.id) ? "…" : "▶"}
        </span>

        {riotActionLoading.has(game.id)
          ? "LAUNCHING..."
          : t("library.play", $language)}

        <svg
          class="play-arrow"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <path d="M5 12h14"></path>
          <path d="m12 5 7 7-7 7"></path>
        </svg>
      </button>
    </div>
  </article>
{/snippet}

{#snippet headerContent()}
  <header class="header-inner">
    {#if !loading && needsSteamId}
      <div class="library-warning">
        <div class="warning-icon">ⓘ</div>

        <div class="warning-content">
          <strong>
            {t("library.fullLibraryUnavailable", $language)}
          </strong>

          <p>
            {t("library.localOnlyDescription", $language)}
          </p>
        </div>

        <button
          type="button"
          onclick={() => void goto("/settings")}
        >
          {t("nav.settings", $language)}
        </button>
      </div>
    {/if}

    <div class="heading">
      <div class="eyebrow">
        <span class="eyebrow-dot"></span>
        {t("library.collection", $language)}
      </div>

      <h1>{t("library.title", $language)}</h1>

      <p class="subtitle">
        {t("library.subtitle", $language)}
      </p>
    </div>

    <div class="stats">
      <div class="stat">
        <span class="stat-value">{filteredCount}</span>
        <span class="stat-label">
          {t("library.games", $language)}
        </span>
      </div>

      <div class="stat-divider"></div>

      <div class="stat">
        <span class="stat-value">{stats.installedCount}</span>
        <span class="stat-label">
          {t("library.installed", $language)}
        </span>
      </div>

      <div class="stat-divider"></div>

      <div class="stat">
        <span class="stat-value">
          {formatPlaytime(stats.totalPlaytime)}
        </span>

        <span class="stat-label">
          {t("library.totalPlaytime", $language)}
        </span>
      </div>
    </div>
  </header>
{/snippet}

{#snippet toolbarContent()}
  <div class="toolbar-inner">
    <div class="filter-tabs">
      <button
        type="button"
        class={{ active: filterBy === "all" }}
        onclick={() => (filterBy = "all")}
      >
        {t("library.filterAll", $language)}
        <span>{stats.totalGamesCount}</span>
      </button>

      <button
        type="button"
        class={{ active: filterBy === "installed" }}
        onclick={() => (filterBy = "installed")}
      >
        {t("library.filterInstalled", $language)}
        <span>{stats.installedCount}</span>
      </button>

      <button
        type="button"
        class={{ active: filterBy === "favorites" }}
        onclick={() => (filterBy = "favorites")}
      >
        <span class="filter-star">★</span>
        {t("library.filterFavorites", $language)}
        <span>{stats.favoriteCount}</span>
      </button>

      <div class="search-wrap">
        <svg
          class="search-icon"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <circle cx="11" cy="11" r="7"></circle>
          <path d="m20 20-4-4"></path>
        </svg>

        <input
          type="text"
          placeholder={t("library.search", $language)}
          bind:value={search}
        />

        {#if search}
          <button
            type="button"
            class="clear-search"
            onclick={() => (search = "")}
            aria-label={t("library.clearSearch", $language)}
          >
            ×
          </button>
        {/if}
      </div>

      <div class="sort-wrap">
        <svg
          class="sort-icon"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <path d="M3 6h18"></path>
          <path d="M6 12h12"></path>
          <path d="M10 18h4"></path>
        </svg>

        <select
          bind:value={sortBy}
          aria-label={t("library.sort", $language)}
        >
          <option value="playtime">
            {t("library.mostPlayed", $language)}
          </option>

          <option value="recent">
            {t("library.recentlyPlayed", $language)}
          </option>

          <option value="name">
            {t("library.nameAZ", $language)}
          </option>
        </select>
      </div>
    </div>
  </div>
{/snippet}

{#snippet platformBarContent()}
  <div class="platform-bar-inner">
    <div
      class="platform-filter"
      role="group"
      aria-label="Platform filter"
    >
      <button
        type="button"
        data-platform="all"
        class={{ active: platformFilter === "all" }}
        onclick={() => (platformFilter = "all")}
      >
        <svg
          viewBox="0 0 24 24"
          width="14"
          height="14"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          aria-hidden="true"
        >
          <rect x="3" y="3" width="7" height="7" rx="1.5"></rect>
          <rect x="14" y="3" width="7" height="7" rx="1.5"></rect>
          <rect x="3" y="14" width="7" height="7" rx="1.5"></rect>
          <rect x="14" y="14" width="7" height="7" rx="1.5"></rect>
        </svg>

        <span>{t("library.filterAll", $language)}</span>
        <span>{stats.totalGamesCount}</span>
      </button>

      <button
        type="button"
        data-platform="steam"
        class={{ active: platformFilter === "steam" }}
        onclick={() => (platformFilter = "steam")}
        title="Steam"
        aria-label="Steam"
      >
        <svg
          viewBox="0 0 24 24"
          width="14"
          height="14"
          fill="currentColor"
          aria-hidden="true"
        >
          <path d="M12 2a10 10 0 0 0-9.95 9.1l5.36 2.22a2.83 2.83 0 0 1 1.6-.49l2.38-3.45v-.05a3.78 3.78 0 1 1 3.78 3.78h-.09l-3.4 2.43a2.84 2.84 0 0 1-5.66-.16L2.7 15.2A10 10 0 1 0 12 2Zm3.17 8.43a1.9 1.9 0 1 0 0-3.8 1.9 1.9 0 0 0 0 3.8Z"></path>
        </svg>

        <span>{games.length}</span>
      </button>

      <button
        type="button"
        data-platform="riot"
        class={{ active: platformFilter === "riot" }}
        onclick={() => (platformFilter = "riot")}
        title="Riot Games"
        aria-label="Riot Games"
      >
        <svg
          viewBox="0 0 24 24"
          width="14"
          height="14"
          fill="currentColor"
          aria-hidden="true"
        >
          <path d="M12.6 2.5 3 6.6l2.1 10.6 2.6-.7-1.1-5.7 1.7-.4 1.3 6.7 2.8-.7-1.4-7.2 1.8-.4 1.6 8.2 5.1-1.3L21 4.8 12.6 2.5Z"></path>
        </svg>

        <span>{riotGames.length}</span>
      </button>

      <button
        type="button"
        data-platform="epic"
        class={{ active: platformFilter === "epic" }}
        onclick={() => (platformFilter = "epic")}
        title="Epic Games"
        aria-label="Epic Games"
      >
        <svg
          viewBox="0 0 24 24"
          width="14"
          height="14"
          fill="currentColor"
          aria-hidden="true"
        >
          <path d="M3.537 0C2.165 0 1.66.506 1.66 1.879V18.44a4.262 4.262 0 00.02.433c.031.3.037.59.316.92.027.033.311.245.311.245.153.075.258.13.43.2l8.335 3.491c.433.199.614.276.928.27h.002c.314.006.495-.071.928-.27l8.335-3.492c.172-.07.277-.124.43-.2 0 0 .284-.211.311-.243.28-.33.285-.621.316-.92a4.261 4.261 0 00.02-.434V1.879c0-1.373-.506-1.88-1.878-1.88zm13.366 3.11h.68c1.138 0 1.688.553 1.688 1.696v1.88h-1.374v-1.8c0-.369-.17-.54-.523-.54h-.235c-.367 0-.537.17-.537.539v5.81c0 .369.17.54.537.54h.262c.353 0 .523-.171.523-.54V8.619h1.373v2.143c0 1.144-.562 1.71-1.7 1.71h-.694c-1.138 0-1.7-.566-1.7-1.71V4.82c0-1.144.562-1.709 1.7-1.709zm-12.186.08h3.114v1.274H6.117v2.603h1.648v1.275H6.117v2.774h1.74v1.275h-3.14zm3.816 0h2.198c1.138 0 1.7.564 1.7 1.708v2.445c0 1.144-.562 1.71-1.7 1.71h-.799v3.338h-1.4zm4.53 0h1.4v9.201h-1.4zm-3.13 1.235v3.392h.575c.354 0 .523-.171.523-.54V4.965c0-.368-.17-.54-.523-.54zm-3.74 10.147a1.708 1.708 0 01.591.108 1.745 1.745 0 01.49.299l-.452.546a1.247 1.247 0 00-.308-.195.91.91 0 00-.363-.068.658.658 0 00-.28.06.703.703 0 00-.224.163.783.783 0 00-.151.243.799.799 0 00-.056.299v.008a.852.852 0 00.056.31.7.7 0 00.157.245.736.736 0 00.238.16.774.774 0 00.303.058.79.79 0 00.445-.116v-.339h-.548v-.565H7.37v1.255a2.019 2.019 0 01-.524.307 1.789 1.789 0 01-.683.123 1.642 1.642 0 01-.602-.107 1.46 1.46 0 01-.478-.3 1.371 1.371 0 01-.318-.455 1.438 1.438 0 01-.115-.58v-.008a1.426 1.426 0 01.113-.57 1.449 1.449 0 01.312-.46 1.418 1.418 0 01.474-.309 1.58 1.58 0 01.598-.111 1.708 1.708 0 01.045 0zm11.963.008a2.006 2.006 0 01.612.094 1.61 1.61 0 01.507.277l-.386.546a1.562 1.562 0 00-.39-.205 1.178 1.178 0 00-.388-.07.347.347 0 00-.208.052.154.154 0 00-.07.127v.008a.158.158 0 00.022.084.198.198 0 00.076.066.831.831 0 00.147.06c.062.02.14.04.236.061a3.389 3.389 0 01.43.122 1.292 1.292 0 01.328.17.678.678 0 01.207.24.739.739 0 01.071.337v.008a.865.865 0 01-.081.382.82.82 0 01-.229.285 1.032 1.032 0 01-.353.18 1.606 1.606 0 01-.46.061 2.16 2.16 0 01-.71-.116 1.718 1.718 0 01-.593-.346l.43-.514c.277.223.578.335.9.335a.457.457 0 00.236-.05.157.157 0 00.082-.142v-.008a.15.15 0 00-.02-.077.204.204 0 00-.073-.066.753.753 0 00-.143-.062 2.45 2.45 0 00-.233-.062 5.036 5.036 0 01-.413-.113 1.26 1.26 0 01-.331-.16.72.72 0 01-.222-.243.73.73 0 01-.082-.36v-.008a.863.863 0 01.074-.359.794.794 0 01.214-.283 1.007 1.007 0 01.34-.185 1.423 1.423 0 01.448-.066 2.006 2.006 0 01.025 0zm-9.358.025h.742l1.183 2.81h-.825l-.203-.499H8.623l-.198.498h-.81zm2.197.02h.814l.663 1.08.663-1.08h.814v2.79h-.766v-1.602l-.711 1.091h-.016l-.707-1.083v1.593h-.754zm3.469 0h2.235v.658h-1.473v.422h1.334v.61h-1.334v.442h1.493v.658h-2.255zm-5.3.897l-.315.793h.624zm-1.145 5.19h8.014l-4.09 1.348z"></path>
        </svg>

        <span>{epicGames.length}</span>
      </button>
    </div>

    <div class="bar-controls">
      <button
        type="button"
        class={{
          "dlc-toggle": true,
          "panorama-toggle": true,
          active: panoramaMode
        }}
        onclick={togglePanorama}
        role="switch"
        aria-checked={panoramaMode}
        title="Experimental Panorama view"
      >
        <span class="dlc-toggle-label">
          {t("library.panorama", $language)}
        </span>

        <span class="dlc-switch">
          <span class="dlc-switch-thumb"></span>
        </span>
      </button>

      <button
        type="button"
        class={{
          "dlc-toggle": true,
          active: showDlc
        }}
        onclick={() => void toggleDlc()}
        role="switch"
        aria-checked={showDlc}
        title={showDlc
          ? t("library.hideDlcTools", $language)
          : t("library.showDlcTools", $language)}
      >
        <span class="dlc-toggle-label">
          {showDlc
            ? t("library.hideDlcTools", $language)
            : t("library.showDlcTools", $language)}
        </span>

        <span class="dlc-switch">
          <span class="dlc-switch-thumb"></span>
        </span>
      </button>
    </div>
  </div>
{/snippet}

{#snippet emptyStateBody()}
  <div class="empty-icon">
    {filterBy === "favorites" ? "★" : "🎮"}
  </div>

  <h2>
    {#if filterBy === "favorites"}
      {t("library.noFavorites", $language)}
    {:else if search}
      {t("library.noGamesFound", $language)}
    {:else if filterBy === "installed"}
      {t("library.noInstalled", $language)}
    {:else}
      {t("library.empty", $language)}
    {/if}
  </h2>

  <p>
    {#if filterBy === "favorites"}
      {t("library.noFavoritesHint", $language)}
    {:else if search}
      {t("library.tryAnotherSearch", $language)}
    {:else if filterBy === "installed"}
      {t("library.noInstalledHint", $language)}
    {:else}
      {t("library.emptyHint", $language)}
    {/if}
  </p>

  {#if search}
    <button
      type="button"
      class="reset-search"
      onclick={() => (search = "")}
    >
      {t("library.clearSearch", $language)}
    </button>
  {:else if filterBy !== "all" || platformFilter !== "all"}
    <button
      type="button"
      class="reset-search"
      onclick={() => {
        filterBy = "all";
        platformFilter = "all";
      }}
    >
      {t("library.filterAll", $language)}
    </button>
  {/if}
{/snippet}

<div
  class={{ library: true, "is-panorama": panoramaMode }}
  role="region"
  aria-label={t("nav.library", $language)}
  onmousemove={handlePanoramaPointerMove}
  onmouseleave={handlePanoramaPointerLeave}
>
  {#if backdropLayers.length > 0}
    <div class="panorama-backdrop" aria-hidden="true">
      {#each backdropLayers as layer (layer.id)}
        <div
          class={{
            "panorama-backdrop-layer": true,
            "is-leaving": layer.leaving,
            "is-fast": layer.direction === 0,
            "dir-forward": layer.direction === 1,
            "dir-backward": layer.direction === -1
          }}
        >
          <img src={layer.url} alt="" class="panorama-backdrop-image" />
        </div>
      {/each}

      <div class="panorama-backdrop-vignette"></div>
    </div>
  {/if}

  {#if !panoramaMode}
    {#if isLiquidGlass}
      <LiquidGlass
        border={0.015}
        radius={20}
        aberration={5}
        dim={0.06}
        frost={0.025}
        containerClass="header glass-surface"
        class="library-glass-content"
      >
        {@render headerContent()}
      </LiquidGlass>

      <LiquidGlass
        radius={16}
        aberration={4}
        dim={0.045}
        frost={0.02}
        containerClass="toolbar glass-surface"
        class="library-glass-content"
      >
        {@render toolbarContent()}
      </LiquidGlass>

      <LiquidGlass
        radius={16}
        aberration={4}
        dim={0.045}
        frost={0.02}
        containerClass="platform-bar glass-surface"
        class="library-glass-content"
      >
        {@render platformBarContent()}
      </LiquidGlass>
    {:else}
      <div class="header glass-surface">
        {@render headerContent()}
      </div>

      <div class="toolbar glass-surface">
        {@render toolbarContent()}
      </div>

      <div class="platform-bar glass-surface">
        {@render platformBarContent()}
      </div>
    {/if}
  {/if}

  
  {#if panoramaMode && heroPanorama && !loading}
    <section class="panorama-hero">
      <div class="panorama-hero-content">
        {#key heroPanorama.key}
          <div class="panorama-hero-title-wrap">
            <h1 class="panorama-title">
              {heroPanorama.title}
            </h1>

            <div class="panorama-meta">
              <span class="panorama-position">
                <strong>{panoramaPosition}</strong>
                <i>/</i>
                {panoramaItems.length}
              </span>

              {#if heroPanorama.installed}
                <span class="panorama-status">
                  <span class="installed-dot"></span>
                  {t("library.installed", $language)}
                </span>
              {:else}
                <span class="panorama-status">
                  {t("library.install", $language)}
                </span>
              {/if}
            </div>
          </div>
        {/key}

        <div class="panorama-actions">
          <button
            type="button"
            class="panorama-surprise"
            onclick={pickRandomPanoramaGame}
            title={t("library.surprise", $language)}
          >
            <span>🎲</span>
            {t("library.surprise", $language)}
          </button>

          <button
            type="button"
            class="panorama-play"
            onclick={playPanoramaGame}
          >
            <span>{heroPanorama.installed ? "▶" : "↓"}</span>
            {heroPanorama.installed
              ? t("library.play", $language)
              : t("library.install", $language)}
          </button>

          <button
            type="button"
            class="panorama-open"
            onclick={openPanoramaGame}
          >
            {t("library.openGame", $language)}
            <span>↗</span>
          </button>

          <button
            type="button"
            class="panorama-exit"
            onclick={exitPanorama}
          >
            ESC
            <span>{t("library.exitPanorama", $language) || "Exit"}</span>
          </button>
        </div>
      </div>
    </section>
  {/if}

  {#if panoramaMode && heroPanorama && !loading}
    <nav class="panorama-nav" aria-label="Panorama">
      <button
        type="button"
        class="panorama-arrow panorama-arrow-prev"
        onclick={() => stepPanorama(-1)}
        title={`${t("library.prevGame", $language)} (← / A)`}
        aria-label={t("library.prevGame", $language)}
      >
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path d="M15 5l-7 7 7 7" />
        </svg>
        <span class="panorama-keybind" aria-hidden="true">
          <kbd>←</kbd>
          <kbd>A</kbd>
        </span>
      </button>

      <button
        type="button"
        class="panorama-arrow panorama-arrow-next"
        onclick={() => stepPanorama(1)}
        title={`${t("library.nextGame", $language)} (→ / D)`}
        aria-label={t("library.nextGame", $language)}
      >
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path d="M9 5l7 7-7 7" />
        </svg>
        <span class="panorama-keybind" aria-hidden="true">
          <kbd>→</kbd>
          <kbd>D</kbd>
        </span>
      </button>
    </nav>
  {/if}


  {#if error}
    <div class="error-box glass-surface">
      <div class="error-icon">!</div>

      <div>
        <p class="error-title">{error}</p>
        <p class="hint">{t("library.errorHint", $language)}</p>
      </div>
    </div>
  {:else if loading || dlcLoading}
    <div class="loading-state glass-surface">
      <div class="loader"></div>
      <p>{t("library.loading", $language)}</p>
    </div>
  {:else if filteredCount === 0}
    <div class="empty-state glass-surface">
      {@render emptyStateBody()}
    </div>
  {:else}
    {#if panoramaMode}
      <div class="panorama-queue-heading">
        <span>{t("library.collection", $language)}</span>
        <span>{panoramaItems.length} {t("library.games", $language)}</span>
      </div>
    {/if}

    <div
      class={{
        grid: true,
        "panorama-strip": panoramaMode
      }}
      onwheel={handlePanoramaWheel}
    >
      {#each filtered as game, i (`steam-${game.app_id}`)}
        {@render gameCard(game, i)}
      {/each}

      {#each filteredRiot as game (game.id)}
        {@render riotGameCard(game)}
      {/each}

      {#each filteredEpic as game (game.id)}
        {@render epicGameCard(game)}
      {/each}
    </div>
  {/if}
</div>
