<script lang="ts">
  import { onMount, onDestroy, type Snippet } from "svelte";
  import { fade } from "svelte/transition";
  import { goto } from "$app/navigation";
  import {
    getLibrary,
    getGameDetails,
    launchGame,
    formatPlaytime,
    getCachedConfig,
    getFavorites,
    getSessionHistory,
    detectEpicGames,
    launchEpicGame,
    type ExternalGame,
    type GameSession,
    type GameDetails,
    type OwnedGame
  } from "$lib/api";
  import LiquidGlass from "$lib/uix/LiquidGlass.svelte";
  import { language, material } from "$lib/store";
  import { t } from "$lib/i18n";
  import "$lib/styles/wave.css";

  type ReasonKind =
    | "genreMatch"
    | "unexplored"
    | "pausedLongAgo"
    | "recentMomentum"
    | "highRated"
    | "installedReady"
    | "comfortPick";

  type Pick = {
    game: GameDetails;
    owned: OwnedGame;
    matches: string[];
    reasons: ReasonKind[];
    description: string;
    score: number;
    priority: number;
    platform?: "steam" | "epic";
    gameId?: string;
  };

  function epicSyntheticId(gameId: string): number {
    let hash = 0;

    for (let i = 0; i < gameId.length; i++) {
      hash = (hash * 31 + gameId.charCodeAt(i)) | 0;
    }

    return -((Math.abs(hash) % 1_000_000_000) + 1);
  }

  function getEpicSessionStats(
    history: GameSession[],
    gameId: string
  ): { minutes: number; lastPlayed: number | null } {
    let seconds = 0;
    let lastPlayed: number | null = null;

    for (const session of history) {
      if (session.platform !== "epic") continue;
      if (session.gameId !== gameId) continue;

      seconds += session.durationSeconds;
      lastPlayed =
        lastPlayed === null
          ? session.startedAt
          : Math.max(lastPlayed, session.startedAt);
    }

    return { minutes: Math.round(seconds / 60), lastPlayed };
  }

  function launchPick(pick: Pick) {
    if (pick.platform === "epic" && pick.gameId) {
      return launchEpicGame(pick.gameId);
    }

    return launchGame(pick.game.app_id);
  }

  function openPickDetails(pick: Pick) {
    if (pick.platform === "epic" && pick.gameId) {
      return goto(`/game/epic/${pick.gameId}`);
    }

    return goto(`/game/${pick.game.app_id}`);
  }

  type Mode = "installed" | "overall";
  type CardPhase = "idle" | "exit" | "enter";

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

  const DETAILS_CACHE_TTL_MS = 15 * 60 * 1000;
  const DETAILS_CACHE_STORAGE_KEY = "playle-wave-details-cache-v1";
  const DETAILS_CACHE_MAX_ENTRIES = 200;

  type DetailsCacheEntry = { data: GameDetails; expiresAt: number };

  function loadDetailsCache(): Map<number, DetailsCacheEntry> {
    const map = new Map<number, DetailsCacheEntry>();

    if (typeof localStorage === "undefined") return map;

    try {
      const raw = localStorage.getItem(DETAILS_CACHE_STORAGE_KEY);
      if (!raw) return map;

      const parsed: unknown = JSON.parse(raw);
      if (!parsed || typeof parsed !== "object") return map;

      const now = Date.now();

      for (const [key, value] of Object.entries(parsed as Record<string, unknown>)) {
        const id = Number(key);
        if (!Number.isInteger(id) || id <= 0) continue;

        const entry = value as Partial<DetailsCacheEntry>;
        if (!entry?.data || typeof entry.expiresAt !== "number") continue;
        if (entry.expiresAt <= now) continue;

        map.set(id, { data: entry.data as GameDetails, expiresAt: entry.expiresAt });
      }
    } catch {
      return new Map();
    }

    return map;
  }

  function persistDetailsCache() {
    if (typeof localStorage === "undefined") return;

    try {
      const now = Date.now();
      const entries = [...detailsCache.entries()]
        .filter(([, entry]) => entry.expiresAt > now)
        .sort((a, b) => a[1].expiresAt - b[1].expiresAt);

      while (entries.length > DETAILS_CACHE_MAX_ENTRIES) {
        entries.shift();
      }

      const payload: Record<string, DetailsCacheEntry> = {};
      for (const [id, entry] of entries) {
        payload[id] = entry;
      }

      localStorage.setItem(DETAILS_CACHE_STORAGE_KEY, JSON.stringify(payload));
    } catch {
      // Ignore quota or privacy mode errors.
    }
  }

  const detailsCache = loadDetailsCache();

  const SKIPPED_STORAGE_KEY = "playle-wave-skipped";
  const RECENT_SHOWN_STORAGE_KEY = "playle-wave-recent";
  const RECENT_SHOWN_MAX = 60;

  type SkippedEntry = { id: number; genres: string[] };

  function loadSkippedEntries(): SkippedEntry[] {
    if (typeof localStorage === "undefined") return [];

    try {
      const raw = localStorage.getItem(SKIPPED_STORAGE_KEY);
      if (!raw) return [];

      const parsed: unknown = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];

      const entries: SkippedEntry[] = [];
      const seen = new Set<number>();

      for (const item of parsed) {
        let id = 0;
        let genres: string[] = [];

        if (typeof item === "number") {
          id = item;
        } else if (item && typeof item === "object") {
          const record = item as { id?: unknown; genres?: unknown };
          if (typeof record.id === "number") id = record.id;
          if (Array.isArray(record.genres)) {
            genres = record.genres.filter(
              (genre): genre is string => typeof genre === "string"
            );
          }
        }

        if (!Number.isInteger(id) || id <= 0 || seen.has(id)) continue;

        seen.add(id);
        entries.push({ id, genres });
      }

      return entries;
    } catch {
      return [];
    }
  }

  function writeSkippedEntries(entries: SkippedEntry[]) {
    if (typeof localStorage === "undefined") return;

    try {
      localStorage.setItem(SKIPPED_STORAGE_KEY, JSON.stringify(entries));
    } catch {
      // Ignore quota or privacy mode errors.
    }
  }

  function loadRecentShown(): number[] {
    if (typeof localStorage === "undefined") return [];

    try {
      const raw = localStorage.getItem(RECENT_SHOWN_STORAGE_KEY);
      if (!raw) return [];

      const parsed: unknown = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];

      return parsed.filter((id): id is number => Number.isInteger(id) && id > 0);
    } catch {
      return [];
    }
  }

  function addRecentShown(ids: number[]) {
    if (typeof localStorage === "undefined") return;

    try {
      const currentIds = loadRecentShown();
      const merged = [
        ...ids,
        ...currentIds.filter((id) => !ids.includes(id))
      ].slice(0, RECENT_SHOWN_MAX);

      localStorage.setItem(RECENT_SHOWN_STORAGE_KEY, JSON.stringify(merged));
    } catch {
      // Ignore quota or privacy mode errors.
    }
  }

  function isActualGame(game: OwnedGame): boolean {
    if (NON_GAME_APP_IDS.has(game.app_id)) return false;
    return !NON_GAME_NAME_PATTERNS.some((pattern) => pattern.test(game.name.trim()));
  }

  function stripHtml(html: string | null | undefined): string {
    if (!html) return "";
    return new DOMParser()
      .parseFromString(html, "text/html")
      .body.textContent?.trim() || "";
  }

  function parseMetacritic(score: string | null | undefined): number | null {
    if (!score) return null;
    const n = Number.parseInt(score, 10);
    return Number.isFinite(n) && n > 0 && n <= 100 ? n : null;
  }

  function formatReason(kind: ReasonKind, pick: Pick, lang: string): string {
    const topGenre = pick.matches[0];
    const isRu = lang === "ru";
    const isPl = lang === "pl";

    switch (kind) {
      case "genreMatch":
        if (topGenre) {
          if (isRu) return `Совпадает с любимым жанром: ${topGenre}`;
          if (isPl) return `Pasuje do ulubionego gatunku: ${topGenre}`;
          return `Matches your top genre: ${topGenre}`;
        }
        return isRu ? "Совпадает с твоим вкусом" : isPl ? "Pasuje do Twojego gustu" : "Matches your taste";

      case "unexplored":
        if (isRu) return "Почти не запускалась — хороший шанс вернуться";
        if (isPl) return "Prawie niegrana — dobra okazja, by wrócić";
        return "Barely played — strong discovery pick";

      case "pausedLongAgo":
        if (isRu) return "Ты давно в неё не заходил — самое время вспомнить";
        if (isPl) return "Dawno w nią nie grałeś — czas przypomnieć";
        return "Paused a while ago — a good time to return";

      case "recentMomentum":
        if (isRu) return "В духе твоих недавних запусков";
        if (isPl) return "Blisko Twoich ostatnich sesji";
        return "Aligns with your recent sessions";

      case "highRated": {
        const mc = parseMetacritic(pick.game.metacritic_score);
        if (isRu) return mc ? `Высокий рейтинг Metacritic (${mc})` : "Высокие оценки игроков";
        if (isPl) return mc ? `Wysoka ocena Metacritic (${mc})` : "Świetne recenzje graczy";
        return mc ? `High Metacritic rating (${mc})` : "Strongly recommended";
      }

      case "installedReady":
        return isRu ? "Уже установлена — запуск в один клик" : isPl ? "Zainstalowana — gotowa do startu" : "Installed and ready to launch";

      case "comfortPick":
        return isRu ? "Проверенный фаворит под настроение" : isPl ? "Sprawdzony faworyt na teraz" : "Reliable comfort pick";
    }
  }

  function formatReasonDetail(kind: ReasonKind, pick: Pick, lang: string): string {
    const topGenre = pick.matches[0];
    const isRu = lang === "ru";
    const isPl = lang === "pl";

    switch (kind) {
      case "genreMatch":
        if (topGenre) {
          if (isRu) return `Жанр «${topGenre}» часто встречается в твоих самых наигранных играх.`;
          if (isPl) return `Gatunek „${topGenre}” często występuje w Twoich najczęściej granych grach.`;
          return `The "${topGenre}" genre appears often in your most played games.`;
        }
        return "";

      case "unexplored":
        if (isRu) return "Ты наиграл в эту игру меньше часа.";
        if (isPl) return "Masz w tej grze mniej niż godzinę.";
        return "You have played this game for less than an hour.";

      case "pausedLongAgo":
        if (isRu) return "Прошло больше двух месяцев с последнего запуска.";
        if (isPl) return "Minęły ponad dwa miesiące od ostatniego uruchomienia.";
        return "It has been over two months since you last played it.";

      case "recentMomentum":
        if (isRu) return "Ты запускал её за последние 30 дней.";
        if (isPl) return "Grałeś w nią w ciągu ostatnich 30 dni.";
        return "You played it in the last 30 days.";

      case "highRated": {
        const mc = parseMetacritic(pick.game.metacritic_score);
        if (mc !== null) {
          if (isRu) return `Оценка Metacritic — ${mc}.`;
          if (isPl) return `Ocena Metacritic to ${mc}.`;
          return `Metacritic score is ${mc}.`;
        }
        if (isRu) return "Более 50 000 рекомендаций в Steam.";
        if (isPl) return "Ponad 50 000 rekomendacji w Steam.";
        return "More than 50,000 Steam recommendations.";
      }

      case "installedReady":
        if (isRu) return "Игра уже установлена на этом компьютере.";
        if (isPl) return "Gra jest już zainstalowana na tym komputerze.";
        return "The game is already installed on this PC.";

      case "comfortPick":
        if (isRu) return "Подходит под твой вкус, даже без сильного совпадения жанров.";
        if (isPl) return "Pasuje do Twojego gustu, nawet bez mocnego dopasowania gatunków.";
        return "Fits your taste even without a strong genre match.";
    }
  }

  let cardPhase = $state<CardPhase>("idle");
  let picks = $state<Pick[]>([]);
  let index = $state(0);
  let loading = $state(true);
  let message = $state("");
  let mode = $state<Mode>("installed");
  let hasCredentials = $state(false);
  let shownIds = $state<number[]>([]);
  let loadingMessageIndex = $state(0);
  let launching = $state(false);
  let skippedEntries = $state<SkippedEntry[]>([]);
  let lastSkippedPick = $state<Pick | null>(null);
  let cardElement = $state<HTMLElement | undefined>(undefined);

  let current = $derived(picks[index]);
  let currentReasonItems = $derived(
    current
      ? current.reasons.map((kind) => ({
          label: formatReason(kind, current, $language),
          detail: formatReasonDetail(kind, current, $language)
        }))
      : []
  );

  const isLiquidGlass = $derived($material === "liquid-glass");

  let loadingTimer: ReturnType<typeof setInterval> | undefined;
  let transitionTimer: ReturnType<typeof setTimeout> | undefined;
  let messageTimer: ReturnType<typeof setTimeout> | undefined;
  let active = true;
  let waveRequestId = 0;

  const loadingMessages = $derived(
    $language === "ru"
      ? [
          "Анализируем библиотеку и время в играх",
          "Строим профиль жанров и недавней активности",
          "Оцениваем рейтинг и новизну кандидатов",
          "Собираем My Wave 2.0 с причинами запуска"
        ]
      : $language === "pl"
        ? [
            "Analizujemy bibliotekę i czas gry",
            "Budujemy profil gatunków i aktywności",
            "Oceniamy oceny i świeżość tytułów",
            "Składamy My Wave 2.0 z powodami do gry"
          ]
        : [
            "Analyzing library and playtime balance",
            "Building genre and recency profile",
            "Scoring ratings and discovery value",
            "Assembling My Wave 2.0 with reasons"
          ]
  );

  async function getCachedGameDetails(id: number): Promise<GameDetails | null> {
    const now = Date.now();
    const cached = detailsCache.get(id);

    if (cached) {
      if (cached.expiresAt > now) {
        return cached.data;
      }

      detailsCache.delete(id);
    }

    try {
      const data = await getGameDetails(id);
      detailsCache.set(id, { data, expiresAt: now + DETAILS_CACHE_TTL_MS });
      persistDetailsCache();
      return data;
    } catch {
      return null;
    }
  }

  async function mapWithConcurrency<T, R>(
    items: T[],
    limit: number,
    worker: (item: T) => Promise<R>
  ): Promise<R[]> {
    const results: R[] = new Array(items.length);
    let cursor = 0;

    async function runWorker() {
      while (cursor < items.length) {
        const currentIdx = cursor++;
        results[currentIdx] = await worker(items[currentIdx]);
      }
    }

    await Promise.all(
      Array.from({ length: Math.min(limit, items.length) }, runWorker)
    );
    return results;
  }

  function startLoadingAnimation() {
    loadingMessageIndex = 0;
    stopLoadingAnimation();

    loadingTimer = setInterval(() => {
      loadingMessageIndex = (loadingMessageIndex + 1) % loadingMessages.length;
    }, 2400);
  }

  function stopLoadingAnimation() {
    if (loadingTimer) {
      clearInterval(loadingTimer);
      loadingTimer = undefined;
    }
  }

  function clearTransitionTimer() {
    if (transitionTimer) {
      clearTimeout(transitionTimer);
      transitionTimer = undefined;
    }
  }

  function clearMessageTimer() {
    if (messageTimer) {
      clearTimeout(messageTimer);
      messageTimer = undefined;
    }
  }

  async function checkCredentials() {
    try {
      const config = await getCachedConfig();
      hasCredentials = !!config.steam_id64?.trim();
    } catch {
      hasCredentials = false;
    }
  }

  async function changeMode(newMode: Mode) {
    if (newMode === "overall" && !hasCredentials) return;
    if (mode === newMode || loading) return;

    mode = newMode;
    await load();
  }

  function isPausedCandidate(owned: OwnedGame, nowSec: number): boolean {
    return (
      owned.playtime_minutes >= 60 &&
      !!owned.last_played &&
      nowSec - owned.last_played > 60 * 86400
    );
  }

  function preRankScore(
    game: OwnedGame,
    favoriteSet: Set<number>,
    recentSet: Set<number>,
    nowSec: number
  ): number {
    let score = 0;

    if (game.installed) score += 0.15;
    if (favoriteSet.has(game.app_id)) score += 0.1;

    score += (1 / Math.sqrt(1 + game.playtime_minutes / 90)) * 0.45;

    if (game.last_played) {
      const daysSince = Math.max(0, (nowSec - game.last_played) / 86400);
      if (daysSince <= 30) {
        score += 0.12 * Math.exp(-daysSince / 15);
      }
    }

    if (isPausedCandidate(game, nowSec)) score += 0.1;
    if (recentSet.has(game.app_id)) score -= 0.18;

    return score + Math.random() * 0.3;
  }

  function buildReasons(
    game: GameDetails,
    owned: OwnedGame,
    matches: string[],
    nowSec: number
  ): ReasonKind[] {
    const reasons: ReasonKind[] = [];
    if (matches.length > 0) reasons.push("genreMatch");

    if (owned.playtime_minutes < 60) {
      reasons.push("unexplored");
    }

    if (isPausedCandidate(owned, nowSec)) {
      reasons.push("pausedLongAgo");
    }

    if (owned.last_played && nowSec - owned.last_played < 30 * 86400) {
      reasons.push("recentMomentum");
    }

    const mc = parseMetacritic(game.metacritic_score);
    if ((mc !== null && mc >= 82) || (game.recommendations_total ?? 0) >= 50000) {
      reasons.push("highRated");
    }

    if (owned.installed) {
      reasons.push("installedReady");
    }

    if (reasons.length === 0) {
      reasons.push("comfortPick");
    }

    return reasons.slice(0, 3);
  }

  async function load() {
    const requestId = ++waveRequestId;

    clearTransitionTimer();
    clearMessageTimer();
    loading = true;
    cardPhase = "idle";
    startLoadingAnimation();

    message = "";
    index = 0;
    picks = [];
    shownIds = [];
    lastSkippedPick = null;

    try {
      await checkCredentials();
      if (!active || requestId !== waveRequestId) return;

      if (mode === "overall" && !hasCredentials) {
        mode = "installed";
      }

      const library = (await getLibrary(false)).filter(isActualGame);
      if (!active || requestId !== waveRequestId) return;

      const [epicGames, sessionHistory] = await Promise.all([
        detectEpicGames().catch(() => [] as ExternalGame[]),
        getSessionHistory().catch(() => [] as GameSession[])
      ]);
      if (!active || requestId !== waveRequestId) return;

      const epicPickData = new Map<
        number,
        { game: GameDetails; owned: OwnedGame; gameId: string }
      >();
      const epicOwned: OwnedGame[] = [];

      for (const epic of epicGames) {
        const syntheticId = epicSyntheticId(epic.id);
        const stats = getEpicSessionStats(sessionHistory, epic.id);
        const banner = epic.banner ?? epic.background ?? null;

        const details: GameDetails = {
          app_id: syntheticId,
          name: epic.name,
          header_image: banner,
          short_description: t("wave.epicDescription", $language),
          price: null,
          discount_percent: null,
          base_price: null,
          is_free: true,
          game_type: null,
          release_year: null,
          genres: [],
          developers: ["Epic Games"],
          publishers: ["Epic Games"],
          release_date: null,
          metacritic_score: null,
          recommendations_total: null,
          supported_languages: null
        };

        const owned: OwnedGame = {
          app_id: syntheticId,
          name: epic.name,
          playtime_minutes: stats.minutes,
          header_image: banner,
          last_played: stats.lastPlayed,
          installed: epic.installed
        };

        epicPickData.set(syntheticId, {
          game: details,
          owned,
          gameId: epic.id
        });
        epicOwned.push(owned);
      }

      const skippedSet = new Set(skippedEntries.map((entry) => entry.id));
      const steamSource = (
        mode === "installed"
          ? library.filter((game) => game.installed)
          : library
      ).filter((game) => !skippedSet.has(game.app_id));

      const source = [
        ...steamSource,
        ...epicOwned.filter(
          (game) =>
            (mode !== "installed" || game.installed) &&
            !skippedSet.has(game.app_id)
        )
      ];

      if (source.length === 0) {
        message =
          skippedEntries.length > 0
            ? t("wave.empty", $language)
            : mode === "installed"
              ? t("wave.noInstalled", $language)
              : t("wave.noLibrary", $language);
        return;
      }

      const nowSec = Math.floor(Date.now() / 1000);
      const favoriteIds = await getFavorites().catch(() => [] as number[]);
      if (!active || requestId !== waveRequestId) return;

      const favoriteSet = new Set(favoriteIds);

      // 1. Genre affinity profile from top playtime, favorites and recency.
      const played = [...source]
        .filter((game) => game.playtime_minutes > 0)
        .sort((a, b) => b.playtime_minutes - a.playtime_minutes)
        .slice(0, 6);

      const playedIds = new Set(played.map((game) => game.app_id));
      const favoriteGames = [...source]
        .filter(
          (game) =>
            favoriteSet.has(game.app_id) && !playedIds.has(game.app_id)
        )
        .slice(0, 4);

      const favourites = [...played, ...favoriteGames];
      const favouriteDetails = await mapWithConcurrency(
        favourites,
        4,
        async (fav) =>
          epicPickData.get(fav.app_id)?.game ??
          (await getCachedGameDetails(fav.app_id))
      );
      if (!active || requestId !== waveRequestId) return;

      const weights = new Map<string, number>();

      favourites.forEach((favourite, i) => {
        const isPlayed = i < played.length;
        const rankBoost = isPlayed ? 1 / (1 + i * 0.25) : 0.8;
        const daysSince = favourite.last_played
          ? Math.max(0, (nowSec - favourite.last_played) / 86400)
          : 180;
        const recencyBoost = 0.65 + 0.35 * Math.exp(-daysSince / 90);
        const favoriteBoost = favoriteSet.has(favourite.app_id) ? 1.25 : 1;
        const base =
          Math.log1p(Math.max(favourite.playtime_minutes, 30)) *
          rankBoost *
          recencyBoost *
          favoriteBoost;

        for (const genre of favouriteDetails[i]?.genres ?? []) {
          weights.set(genre, (weights.get(genre) ?? 0) + base);
        }
      });

      // Skipped games teach the profile: lower the weight of their genres.
      for (const skipped of skippedEntries) {
        for (const genre of skipped.genres) {
          const currentWeight = weights.get(genre);
          if (currentWeight) {
            weights.set(genre, currentWeight * 0.55);
          }
        }
      }

      const totalWeight =
        [...weights.values()].reduce((sum, value) => sum + value, 0) || 1;

      // 2. Rank the whole library before fetching details.
      const recentSet = new Set(loadRecentShown());
      const ranked = source
        .map((game) => ({
          game,
          pre: preRankScore(game, favoriteSet, recentSet, nowSec)
        }))
        .sort((a, b) => b.pre - a.pre)
        .slice(0, 24);

      const candidates = ranked.map((entry) => entry.game);

      const candidateDetails = await mapWithConcurrency(
        candidates,
        6,
        async (candidate) =>
          epicPickData.get(candidate.app_id)?.game ??
          (await getCachedGameDetails(candidate.app_id))
      );
      if (!active || requestId !== waveRequestId) return;

      const found: Pick[] = [];
      candidates.forEach((candidate, i) => {
        const game = candidateDetails[i];
        if (!game) return;

        const matches = game.genres.filter((genre) => weights.has(genre));
        const genreScore = matches.reduce(
          (sum, g) => sum + (weights.get(g) ?? 0),
          0
        );
        const genreAffinity = genreScore / totalWeight;

        const discoveryBonus = 1 / Math.sqrt(1 + candidate.playtime_minutes / 90);
        const mc = parseMetacritic(game.metacritic_score);
        const qualityBonus =
          (mc !== null ? mc / 100 : 0.6) * 0.6 +
          Math.min(1, Math.log1p(game.recommendations_total ?? 0) / 13) * 0.4;
        const installBonus = candidate.installed ? 0.15 : 0;
        const pausedBonus = isPausedCandidate(candidate, nowSec) ? 0.1 : 0;
        const recentPenalty = recentSet.has(candidate.app_id) ? 0.12 : 0;

        const score = genreScore;
        const priority =
          Math.log1p(genreAffinity * 6) * 0.48 +
          discoveryBonus * 0.24 +
          qualityBonus * 0.18 +
          installBonus +
          pausedBonus -
          recentPenalty +
          Math.random() * 0.22;

        const epicInfo = epicPickData.get(candidate.app_id);

        found.push({
          game,
          owned: candidate,
          matches,
          reasons: buildReasons(game, candidate, matches, nowSec),
          description: stripHtml(game.short_description),
          score,
          priority,
          platform: epicInfo ? "epic" : "steam",
          gameId: epicInfo?.gameId
        });
      });

      // 3. Diversity-aware ordering
      const remaining = found.sort((a, b) => b.priority - a.priority);
      const seenGenres = new Map<string, number>();
      const ordered: Pick[] = [];

      while (remaining.length > 0) {
        let bestIdx = 0;
        let bestAdjusted = -Infinity;

        for (let i = 0; i < remaining.length; i++) {
          const item = remaining[i];
          const penalty = item.game.genres.reduce(
            (sum, g) => sum + (seenGenres.get(g) ?? 0) * 0.14,
            0
          );
          const adjusted = item.priority - penalty;
          if (adjusted > bestAdjusted) {
            bestAdjusted = adjusted;
            bestIdx = i;
          }
        }

        const [chosen] = remaining.splice(bestIdx, 1);
        ordered.push(chosen);
        for (const g of chosen.game.genres) {
          seenGenres.set(g, (seenGenres.get(g) ?? 0) + 1);
        }
      }

      if (!active || requestId !== waveRequestId) return;

      picks = ordered;

      if (picks.length === 0) {
        message = t("wave.empty", $language);
        return;
      }

      shownIds = [picks[0].game.app_id];
      addRecentShown(shownIds);
      cardPhase = "enter";
      transitionTimer = setTimeout(() => {
        if (active && requestId === waveRequestId) cardPhase = "idle";
      }, 240);
    } catch (error) {
      if (!active || requestId !== waveRequestId) return;
      picks = [];
      message = String(error);
    } finally {
      if (requestId === waveRequestId) {
        stopLoadingAnimation();
        loading = false;
      }
    }
  }

  function transitionTo(nextIndex: number, nextMessage = "") {
    const requestId = waveRequestId;
    cardPhase = "exit";
    message = nextMessage;
    clearMessageTimer();

    clearTransitionTimer();
    transitionTimer = setTimeout(() => {
      if (!active || requestId !== waveRequestId) return;
      index = nextIndex;
      const shownId = picks[nextIndex].game.app_id;
      shownIds = [...new Set([...shownIds, shownId])];
      addRecentShown([shownId]);
      cardPhase = "enter";

      transitionTimer = setTimeout(() => {
        if (active && requestId === waveRequestId) cardPhase = "idle";
      }, 220);
    }, 150);
  }

  function next() {
    if (loading || picks.length === 0 || cardPhase !== "idle") return;

    const shownSet = new Set(shownIds);
    const nextIndex = picks.findIndex((pick) => !shownSet.has(pick.game.app_id));

    if (nextIndex === -1) {
      message = t("wave.allShown", $language);
      return;
    }

    transitionTo(nextIndex);
  }

  function skipCurrent() {
    if (loading || !current || cardPhase !== "idle") return;

    const pick = current;
    const appId = pick.game.app_id;

    lastSkippedPick = pick;

    if (!skippedEntries.some((entry) => entry.id === appId)) {
      skippedEntries = [
        ...skippedEntries,
        { id: appId, genres: [...pick.game.genres] }
      ];
      writeSkippedEntries(skippedEntries);
    }

    const remaining = picks.filter((item) => item.game.app_id !== appId);

    if (remaining.length === 0) {
      picks = [];
      index = 0;
      message = t("wave.empty", $language);
      return;
    }

    const nextIndex = Math.min(index, remaining.length - 1);
    picks = remaining;
    transitionTo(nextIndex, t("wave.skippedMsg", $language));
  }

  function undoLastSkip() {
    if (!lastSkippedPick || loading) return;

    const pick = lastSkippedPick;
    const appId = pick.game.app_id;

    skippedEntries = skippedEntries.filter((entry) => entry.id !== appId);
    writeSkippedEntries(skippedEntries);
    lastSkippedPick = null;

    if (!picks.some((item) => item.game.app_id === appId)) {
      picks = [...picks, pick];
    }

    const targetIndex = picks.findIndex((item) => item.game.app_id === appId);

    if (targetIndex >= 0) {
      transitionTo(targetIndex);
    }
  }

  function resetSkipped() {
    skippedEntries = [];
    writeSkippedEntries([]);
    lastSkippedPick = null;
    message = "";
  }

  function focusCard() {
    requestAnimationFrame(() => {
      cardElement?.focus({ preventScroll: true });
    });
  }

  function handleKeydown(event: KeyboardEvent) {
    const target = event.target;

    if (
      target instanceof HTMLElement &&
      target.closest("input, textarea, select, [contenteditable='true']")
    ) {
      return;
    }

    const key = event.key.toLowerCase();

    if (key === "enter") {
      if (loading || !current || cardPhase !== "idle" || launching) return;

      if (
        target instanceof HTMLElement &&
        target.closest("button, a, [role='button']")
      ) {
        return;
      }

      event.preventDefault();
      void run(
        () => launchPick(current),
        t("wave.launching", $language),
        2500
      );
      return;
    }

    if (key === "n" || key === "arrowright") {
      event.preventDefault();
      next();
      focusCard();
      return;
    }

    if (key === "s") {
      event.preventDefault();
      skipCurrent();
      focusCard();
    }
  }

  async function run(
    action: () => Promise<unknown>,
    done: string,
    clearAfterMs = 0
  ) {
    if (launching) return;
    launching = true;
    clearMessageTimer();
    try {
      await action();
      message = done;

      if (clearAfterMs > 0) {
        messageTimer = setTimeout(() => {
          if (message === done) message = "";
          messageTimer = undefined;
        }, clearAfterMs);
      }
    } catch (error) {
      message = String(error);
    } finally {
      launching = false;
    }
  }

  // Preload the next card image so switching does not flash empty.
  $effect(() => {
    if (typeof Image === "undefined" || loading || picks.length === 0) return;

    const shownSet = new Set(shownIds);
    const nextPick =
      picks.find(
        (pick, i) => i > index && !shownSet.has(pick.game.app_id)
      ) ?? picks[(index + 1) % picks.length];

    const url = nextPick?.game.header_image;
    if (!url) return;

    const preloader = new Image();
    preloader.src = url;
  });

  onMount(async () => {
    active = true;
    skippedEntries = loadSkippedEntries();
    window.addEventListener("keydown", handleKeydown);
    await load();
  });

  onDestroy(() => {
    active = false;
    waveRequestId++;
    window.removeEventListener("keydown", handleKeydown);
    stopLoadingAnimation();
    clearTransitionTimer();
    clearMessageTimer();
  });
</script>

<div class="wave">
  <div class="header">
    <div>
      <h1>{t("wave.title", $language)}</h1>
      <p class="subtitle">{t("wave.subtitle", $language)}</p>
    </div>

    <div class="mode-switch">
      <button
        type="button"
        class={{ active: mode === "installed" }}
        onclick={() => void changeMode("installed")}
        disabled={loading}
      >
        {t("wave.installed", $language)}
      </button>

      <button
        type="button"
        class={{ active: mode === "overall", locked: !hasCredentials }}
        onclick={() => void changeMode("overall")}
        disabled={!hasCredentials || loading}
        title={
          hasCredentials
            ? t("wave.overallTooltip", $language)
            : t("wave.credentialsTooltip", $language)
        }
      >
        {t("wave.overall", $language)}
        {#if !hasCredentials}
          <span class="lock">🔒</span>
        {/if}
      </button>
    </div>
  </div>

  {#if !hasCredentials}
    {#if $material === "liquid-glass"}
      <LiquidGlass
        radius={16}
        border={0.025}
        aberration={4}
        dim={0}
        frost={0.02}
        containerClass="notice glass-surface"
        class="wave-glass-content"
      >
        <div class="notice-inner">
          <span class="notice-icon">🔒</span>
          <div>
            <strong>{t("wave.lockedTitle", $language)}</strong>
            <p>{t("wave.lockedDescription", $language)}</p>
          </div>
        </div>
      </LiquidGlass>
    {:else}
      <div class="notice glass-surface">
        <span class="notice-icon">🔒</span>
        <div>
          <strong>{t("wave.lockedTitle", $language)}</strong>
          <p>{t("wave.lockedDescription", $language)}</p>
        </div>
      </div>
    {/if}
  {/if}

  {#snippet glassSurface(
    containerClass: string,
    radius: number,
    aberration: number,
    dim: number,
    frost: number,
    content: Snippet
  )}
    {#if isLiquidGlass}
      <LiquidGlass
        {radius}
        border={0.02}
        {aberration}
        {dim}
        {frost}
        {containerClass}
        class="wave-glass-content"
      >
        {@render content()}
      </LiquidGlass>
    {:else}
      <div class={containerClass}>
        {@render content()}
      </div>
    {/if}
  {/snippet}

  {#snippet loadingContent()}
    <article class="loading-card-inner">
      <div class="loading-image">
        <div class="loading-image-glow"></div>
        <div class="loading-image-orb"></div>

        <div class="loading-image-content">
          <div class="loading-wave-icon">
            <span></span><span></span><span></span>
            <span></span><span></span>
          </div>
          <span class="loading-image-label">
            {t("wave.loadingLabel", $language)}
          </span>
        </div>

        <div class="loading-image-bottom">
          <span class="glass-pill">{t("wave.discoverLabel", $language)}</span>
          <span class="glass-pill">{t("wave.nextGameLabel", $language)}</span>
        </div>
      </div>

      <div class="loading-body">
        <div class="loading-heading">
          <div class="skeleton skeleton-eyebrow"></div>
          <div class="skeleton skeleton-title"></div>
        </div>

        <div class="loading-status">
          <span class="loading-indicator"></span>
          <p role="status" aria-live="polite">
            {loadingMessages[loadingMessageIndex]}
          </p>
        </div>

        <div class="loading-description">
          <div class="skeleton skeleton-description"></div>
          <div class="skeleton skeleton-description"></div>
          <div class="skeleton skeleton-description short"></div>
        </div>

        <div class="loading-footer">
          <div class="skeleton skeleton-button primary"></div>
          <div class="skeleton skeleton-button"></div>
          <div class="skeleton skeleton-button"></div>
        </div>
      </div>
    </article>
  {/snippet}

  {#snippet emptyContent()}
    <div class="empty-state-inner" in:fade={{ duration: 300 }}>
      <div class="empty-icon">✦</div>
      <p class="muted" role="status" aria-live="polite">
        {message || t("wave.empty", $language)}
      </p>
      <button type="button" onclick={() => void load()}>
        {t("wave.tryAgain", $language)}
      </button>
    </div>
  {/snippet}

  {#snippet cardContent()}
    <article
      bind:this={cardElement}
      tabindex="-1"
      class={[
        "game-card glass-surface",
        {
          "phase-exit": cardPhase === "exit",
          "phase-enter": cardPhase === "enter"
        }
      ]}
    >
      <div class="image-wrap">
        {#if current.game.header_image}
          <img
            src={current.game.header_image}
            alt={current.game.name}
            class="game-image"
          />
        {:else}
          <div class="image-placeholder">🎮</div>
        {/if}

        <div class="image-overlay"></div>

        <div class="image-top">
          <span class="wave-label glass-pill">
            <span class="wave-label-dot"></span>
            {t("wave.badgeLabel", $language)}
          </span>

          {#if current.owned.installed}
            <span class="installed-badge glass-pill">
              <span class="installed-dot"></span>
              {t("wave.installedBadge", $language)}
            </span>
          {/if}
        </div>

        <div class="image-bottom">
          <span class="image-caption">{t("wave.title", $language)}</span>

          <span class="image-index glass-pill">
            {String(index + 1).padStart(2, "0")}
            <span>/</span>
            {String(picks.length).padStart(2, "0")}
          </span>
        </div>
      </div>

      <div class="body">
        <div class="game-info">
          <div class="game-heading">
            <span class="eyebrow">
              {#if current.matches.length}
                {t("wave.youPlay", $language)}
              {:else}
                {t("wave.played", $language)}
              {/if}
            </span>

            <h2 title={current.game.name}>{current.game.name}</h2>
          </div>

          <div class="game-meta">
            <span class="meta-item glass-chip">
              <span class="meta-icon">◷</span>
              {formatPlaytime(current.owned.playtime_minutes)}
            </span>

            {#each current.matches.slice(0, 3) as genre (genre)}
              <span class="genre-tag glass-chip">{genre}</span>
            {/each}
          </div>

          {#if currentReasonItems.length > 0}
            <ul class="wave-reasons">
              {#each currentReasonItems as reason (reason.label)}
                <li
                  class="glass-chip"
                  title={reason.detail || undefined}
                >
                  {reason.label}
                </li>
              {/each}
            </ul>
          {/if}

          <p class="description muted">
            {current.description}
          </p>
        </div>

        <div class="card-footer">
          <div class="actions">
            <button
              type="button"
              class="play-button"
              onclick={() =>
                void run(
                  () => launchPick(current),
                  t("wave.launching", $language),
                  2500
                )
              }
              disabled={cardPhase !== "idle" || launching}
            >
              <span class="play-icon">
                {current.owned.installed ? "▶" : "↓"}
              </span>
              {current.owned.installed
                ? t("wave.play", $language)
                : t("library.install", $language)}
            </button>

            <button
              type="button"
              class="secondary"
              onclick={() => void openPickDetails(current)}
              disabled={cardPhase !== "idle"}
            >
              {t("wave.details", $language)}
            </button>

            <button
              type="button"
              class="secondary skip-button"
              onclick={skipCurrent}
              disabled={cardPhase !== "idle" || launching}
            >
              {t("wave.notForMe", $language)}
            </button>

            <button
              type="button"
              class="next-button"
              onclick={next}
              disabled={shownIds.length >= picks.length || cardPhase !== "idle"}
            >
              <span>{t("wave.next", $language)}</span>
              <span class="next-arrow">→</span>
            </button>
          </div>

          {#if message}
            <div class="message-row">
              <p class="message muted" role="status" aria-live="polite">
                {message}
              </p>

              {#if lastSkippedPick && message === t("wave.skippedMsg", $language)}
                <button
                  type="button"
                  class="inline-action"
                  onclick={undoLastSkip}
                >
                  {t("wave.undo", $language)}
                </button>
              {/if}
            </div>
          {/if}

          {#if shownIds.length >= picks.length}
            <button type="button" class="try-again" onclick={() => void load()}>
              {t("wave.newWave", $language)}
            </button>
          {/if}

          {#if skippedEntries.length > 0}
            <button
              type="button"
              class="skipped-reset"
              onclick={resetSkipped}
            >
              {t("wave.resetSkipped", $language)} ({skippedEntries.length})
            </button>
          {/if}
        </div>
      </div>
    </article>
  {/snippet}

  {#if loading}
    {@render glassSurface(
      "loading-card glass-surface",
      22,
      20,
      0,
      0.025,
      loadingContent
    )}
  {:else if !current}
    {@render glassSurface(
      "empty-state glass-surface",
      18,
      22,
      0.05,
      0.025,
      emptyContent
    )}
  {:else}
    {@render glassSurface(
      "game-card-shell",
      22,
      6,
      0.04,
      0.02,
      cardContent
    )}
  {/if}
</div>