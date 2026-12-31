
import { invoke } from "@tauri-apps/api/core";
import { get } from "svelte/store";
import { currency, getCurrencyCountryCode } from "./store";
import type {
  UggRankResponse,
  UggLiveGameResponse,
  UggMatchHistoryResponse,
  UggOpenProfileResponse
} from "$lib/types/ugg";

function getSelectedCountryCode(): string {
  return getCurrencyCountryCode(get(currency));
}

export interface ActiveSession {
  appId: number;
  gameName: string;
  startedAt: number | null;
  detected: boolean;
  elapsedSeconds: number;
  platform: "steam" | "riot";
  gameId: string;
}

export interface GameSession {
  appId: number;
  gameName: string;
  startedAt: number;
  endedAt: number | null;
  durationSeconds: number;
  platform: "steam" | "riot";
  gameId: string;
}

export interface GameSummary {
  app_id: number;
  name: string;
  header_image: string | null;
  price: string | null;
  discount_percent: number | null;
  metacritic_score: string | null;
}

export interface GameDetails {
  app_id: number;
  name: string;
  header_image: string | null;
  short_description: string | null;
  price: string | null;
  discount_percent: number | null;

  // PLAYLE Daily comparison fields
  base_price: number | null;
  is_free: boolean;
  game_type: string | null;
  release_year: number | null;

  genres: string[];
  developers: string[];
  publishers: string[];
  release_date: string | null;
  metacritic_score: string | null;
  recommendations_total: number | null;
  supported_languages: string | null;
}

export type OwnedGame = {
  app_id: number;
  name: string;
  playtime_minutes: number;
  header_image: string | null;
  last_played: number | null;
  installed: boolean;
};

export interface Achievement {
  name: string;
  display_name: string;
  description: string;
  icon: string | null;
  icon_gray: string | null;
  hidden: boolean;
  achieved: boolean;
  unlock_time: number | null;
}

export interface AchievementStats {
  app_id: number;
  total: number;
  achieved: number;
  percentage: number;
  achievements: Achievement[];
}

export interface PlayleConfig {
  steam_api_key: string | null;
  steam_id64: string | null;
  steam_install_path: string | null;

  riot_user_name: string | null;
  riot_tag_line: string | null;
  riot_region: string | null;

  experimental_tray: boolean;
  experimental_session_tracking: boolean;
}

export interface WishlistEntry {
  app_id: number;
  name: string;
  header_image: string | null;
  price: string | null;
  discount_percent: number | null;
  metacritic_score: string | null;
  added_at: number;
}

export interface ExternalGame {
  id: string;
  name: string;
  platform: string;
  installPath: string;
  executablePath: string;
  installed: boolean;
  banner: string;
  background: string;
  logo: string;
}

// Store commands — selected Steam region is passed automatically.
export const searchGames = (term: string, limit = 20) =>
  invoke<GameSummary[]>("search_games", {
    term,
    limit,
    countryCode: getSelectedCountryCode(),
  });

export const getGameDetails = (appId: number) =>
  invoke<GameDetails>("get_game_details", {
    appId,
    countryCode: getSelectedCountryCode(),
  });

// PLAYLE Daily always uses US pricing for consistent comparisons.
export const getDailyGameDetails = (appId: number) =>
  invoke<GameDetails>("get_game_details", {
    appId,
    countryCode: "us",
  });

export async function getLibrary(showDlc = false): Promise<OwnedGame[]> {
  return invoke<OwnedGame[]>("get_library", { showDlc });
}

export const getAchievements = (appId: number) =>
  invoke<AchievementStats>("get_achievements", { appId });

export const detectRiotGames = () =>
  invoke<ExternalGame[]>("detect_riot_games");

export const launchRiotGame = (gameId: string) =>
  invoke<void>("launch_riot_game", { gameId });

export const getPlaytime = (appId: number) =>
  invoke<number>("get_playtime", { appId });

export const launchGame = (appId: number) =>
  invoke<void>("launch_game", { appId });

export const getConfig = () => invoke<PlayleConfig>("get_config");

export const saveConfig = (cfg: PlayleConfig) =>
  invoke<void>("save_config_cmd", { cfg });

let configPromise: Promise<PlayleConfig> | null = null;

export function getCachedConfig(forceRefresh = false): Promise<PlayleConfig> {
  if (forceRefresh || !configPromise) {
    configPromise = getConfig().catch((err) => {
      configPromise = null;
      throw err;
    });
  }
  return configPromise;
}

export const detectSteam = () => invoke<string | null>("detect_steam");

// Wishlist
export const getWishlist = () => invoke<WishlistEntry[]>("get_wishlist");

export const addToWishlist = (game: GameSummary) =>
  invoke<WishlistEntry[]>("add_to_wishlist_cmd", { game });

export const removeFromWishlist = (appId: number) =>
  invoke<WishlistEntry[]>("remove_from_wishlist_cmd", { appId });

export const isInWishlist = (appId: number) =>
  invoke<boolean>("is_in_wishlist_cmd", { appId });

// Favorites
export const getFavorites = () =>
  invoke<number[]>("get_favorites");

export const addToFavorites = (appId: number) =>
  invoke<number[]>("add_to_favorites", { appId });

export const removeFromFavorites = (appId: number) =>
  invoke<number[]>("remove_from_favorites", { appId });

export const isFavorite = (appId: number) =>
  invoke<boolean>("is_favorite", { appId });

// Live Session
export const getActiveSession = () =>
  invoke<ActiveSession | null>("get_active_session");

export const getSessionHistory = () =>
  invoke<GameSession[]>("get_session_history");

// Helpers
export function formatPlaytime(minutes: number): string {
  if (minutes < 60) return `${minutes}m`;

  const hours = Math.floor(minutes / 60);
  const mins = minutes % 60;

  if (hours < 24) {
    return mins > 0 ? `${hours}h ${mins}m` : `${hours}h`;
  }

  const days = Math.floor(hours / 24);
  const remHours = hours % 24;

  return remHours > 0 ? `${days}d ${remHours}h` : `${days}d`;
}

export const getTopSellers = (limit: number) =>
  invoke<GameSummary[]>("get_top_sellers", {
    limit,
    countryCode: getSelectedCountryCode(),
  });


// U.GG — League of Legends

async function getRiotProfile() {
  const config = await getConfig();

  const riotUserName = config.riot_user_name?.trim();
  const riotTagLine = config.riot_tag_line?.trim();
  const regionId = config.riot_region || "eun1";

  if (!riotUserName || !riotTagLine) {
    throw new Error("Configure your Riot ID in PLAYLE Settings first.");
  }

  return {
    riotUserName,
    riotTagLine,
    regionId,
  };
}

export const uggOpenProfile = async (anonId?: string) => {
  const profile = await getRiotProfile();

  return invoke<UggOpenProfileResponse>("ugg_open_profile", {
    ...profile,
    anonId
  });
};

export const uggGetRankSnapshots = async (queueType?: number[]) => {
  const profile = await getRiotProfile();

  return invoke<UggRankResponse>("ugg_get_rank_snapshots", {
    ...profile,
    queueType
  });
};

export const uggLiveGameExists = async () => {
  const profile = await getRiotProfile();

  return invoke<boolean>("ugg_live_game_exists", profile);
};

export const uggGetMatchHistory = async (
  seasonIds: number[] = [26, 25],
  page = 1,
  queueType: number[] = [],
  championId: number[] = [],
  role: number[] = [],
  duoRiotUserName = "",
  duoRiotTagLine = ""
) => {
  const profile = await getRiotProfile();

  return invoke<UggMatchHistoryResponse>("ugg_get_match_history", {
    ...profile,
    seasonIds,
    page,
    queueType,
    championId,
    role,
    duoRiotUserName,
    duoRiotTagLine
  });
};