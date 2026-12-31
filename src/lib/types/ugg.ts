
export interface UggRankSnapshot {
  __typename: "RankSnapshot";
  insertedAt: number;
  losses: number;
  lp: number;
  promoProgress: string | null;
  queueId: number;
  rank: string;
  tier: string;
  wins: number;
}

export interface UggRankResponse {
  getSummonerRankSnapshots: UggRankSnapshot[];
}

export interface UggLiveGameResponse {
  liveGameExists: boolean;
}

export interface UggPromotedRank {
  tier: string;
  rank: string;
}

export interface UggLpInfo {
  lp: number;
  placement: number;
  promoProgress: string | null;
  promoTarget: string | null;
  promotedTo: UggPromotedRank | null;
}

export interface UggTeamPlayer {
  championId: number;
  summonerName: string | null;
  riotUserName: string;
  riotTagLine: string;
  teamId: number;
  role: number;
  hardCarry: number;
  teamplay: number;
  placement: number;
  playerSubteamId: number;
}

export interface UggMatch {
  matchId: number;
  regionId: string;
  version: string;
  queueType: string;

  matchCreationTime: number;
  matchDuration: number;

  championId: number;

  kills: number;
  deaths: number;
  assists: number;
  win: boolean;

  cs: number;
  jungleCs: number;
  damage: number;
  gold: number;
  visionScore: number;
  level: number;

  killParticipation: number;
  maximumKillStreak: number;

  primaryStyle: number;
  subStyle: number;
  runes: number[];
  summonerSpells: number[];
  items: number[];
  augments: number[];

  riotUserName: string;
  riotTagLine: string;
  summonerName: string | null;

  role: number;
  laneResult: string | null;

  roleQuestCompletion: number;
  roleBoundItem: number;

  psHardCarry: number;
  psTeamPlay: number;

  lpInfo: UggLpInfo | null;

  teamA: UggTeamPlayer[];
  teamB: UggTeamPlayer[];
}

export interface UggMatchHistory {
  __typename: "PlayerMatchSummaries";
  finishedMatchSummaries: boolean;
  totalNumMatches: number;
  matchSummaries: UggMatch[];
}

export interface UggMatchHistoryResponse {
  fetchPlayerMatchSummaries: UggMatchHistory;
}

export interface UggOpenProfileResponse {
  url: {
    success: boolean;
    __typename?: string;
  };
}

// ---------- Helpers ----------

export function getKda(
  kills: number,
  deaths: number,
  assists: number
): number {
  return Number(
    ((kills + assists) / Math.max(deaths, 1)).toFixed(2)
  );
}

export function getWinRate(
  wins: number,
  losses: number
): number {
  const total = wins + losses;
  return total === 0 ? 0 : Math.round((wins / total) * 100);
}

export function formatMatchDuration(seconds: number): string {
  const minutes = Math.floor(seconds / 60);
  const remaining = seconds % 60;

  return `${minutes}:${remaining.toString().padStart(2, "0")}`;
}

export function getQueueName(queueId: number): string {
  switch (queueId) {
    case 420:
      return "Ranked Solo/Duo";
    case 440:
      return "Ranked Flex";
    default:
      return `Queue ${queueId}`;
  }
}

export function getQueueNameFromMatch(queueType: string): string {
  switch (queueType) {
    case "ranked_solo_5x5":
      return "Ranked Solo/Duo";
    case "ranked_flex_sr":
      return "Ranked Flex";
    case "normal_draft_5x5":
      return "Normal Draft";
    case "normal_blind_5x5":
      return "Normal Blind";
    case "aram_unranked":
      return "ARAM";
    default:
      return queueType;
  }
}

