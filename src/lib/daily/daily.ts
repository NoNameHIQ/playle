import {
  getDailyGameDetails,
  searchGames,
  type GameDetails,
  type GameSummary,
} from "../api";

import {
  DAILY_GAMES,
  DAILY_POOL_VERSION,
} from "./games";

export const DAILY_MAX_ATTEMPTS = 6;

export interface DailyPuzzle {
  date: string;
  appId: number;
  details: GameDetails;
}

export type MatchStatus =
  | "correct"
  | "partial"
  | "incorrect"
  | "unknown";

export type MatchDirection = "higher" | "lower" | null;

export interface AttributeComparison {
  status: MatchStatus;
  direction: MatchDirection;
  matched: string[];
}

export interface DailyComparison {
  genres: AttributeComparison;
  developers: AttributeComparison;
  publishers: AttributeComparison;
  releaseYear: AttributeComparison;
  basePrice: AttributeComparison;
  metacritic: AttributeComparison;
  recommendations: AttributeComparison;
  gameType: AttributeComparison;
}

function getUtcDate(): string {
  return new Date().toISOString().slice(0, 10);
}

function getDayNumber(date: string): number {
  const timestamp = Date.parse(`${date}T00:00:00Z`);
  return Math.floor(timestamp / 86_400_000);
}

function hashString(value: string): number {
  let hash = 2166136261;

  for (let i = 0; i < value.length; i++) {
    hash ^= value.charCodeAt(i);
    hash = Math.imul(hash, 16777619);
  }

  return hash >>> 0;
}

function seededShuffle<T>(items: readonly T[], seed: number): T[] {
  const result = [...items];
  let state = seed >>> 0;

  for (let i = result.length - 1; i > 0; i--) {
    state = (state + 0x6D2B79F5) >>> 0;

    let value = state;
    value = Math.imul(value ^ (value >>> 15), value | 1);
    value ^= value + Math.imul(value ^ (value >>> 7), value | 61);

    const random = ((value ^ (value >>> 14)) >>> 0) / 4294967296;
    const j = Math.floor(random * (i + 1));

    [result[i], result[j]] = [result[j], result[i]];
  }

  return result;
}

function getDailySequence(): number[] {
  const uniqueGames = [...new Set(DAILY_GAMES)];

  if (uniqueGames.length === 0) {
    throw new Error("PLAYLE Daily game pool is empty.");
  }

  const seed = hashString(`PLAYLE_DAILY_V${DAILY_POOL_VERSION}`);
  return seededShuffle(uniqueGames, seed);
}

export function getDailyAppId(date = getUtcDate()): number {
  const sequence = getDailySequence();
  const dayNumber = getDayNumber(date);
  const startDay = getDayNumber("2026-01-01");

  const index =
    ((dayNumber - startDay) % sequence.length + sequence.length) %
    sequence.length;

  return sequence[index];
}

export async function getDailyPuzzle(
  date = getUtcDate(),
): Promise<DailyPuzzle> {
  const appId = getDailyAppId(date);
  const details = await getDailyGameDetails(appId);

  return {
    date,
    appId,
    details,
  };
}

export async function searchDailyGames(
  query: string,
  limit = 10,
): Promise<GameSummary[]> {
  const term = query.trim();

  if (term.length < 2) {
    return [];
  }

  return searchGames(term, limit);
}

function normalizeValue(value: string): string {
  return value
    .toLowerCase()
    .normalize("NFKD")
    .replace(/[\u0300-\u036f]/g, "")
    .replace(/[^a-z0-9]+/g, " ")
    .trim();
}

function compareLists(
  guessed: string[],
  answer: string[],
): AttributeComparison {
  if (!guessed.length || !answer.length) {
    return {
      status: "unknown",
      direction: null,
      matched: [],
    };
  }

  const guessSet = new Set(guessed.map(normalizeValue));
  const answerSet = new Set(answer.map(normalizeValue));

  const matched = guessed.filter((value) =>
    answerSet.has(normalizeValue(value)),
  );

  const allMatch =
    guessSet.size === answerSet.size &&
    [...guessSet].every((value) => answerSet.has(value));

  if (allMatch) {
    return {
      status: "correct",
      direction: null,
      matched,
    };
  }

  return {
    status: matched.length > 0 ? "partial" : "incorrect",
    direction: null,
    matched,
  };
}

function compareText(
  guessed: string | null,
  answer: string | null,
): AttributeComparison {
  if (!guessed || !answer) {
    return {
      status: "unknown",
      direction: null,
      matched: [],
    };
  }

  const same = normalizeValue(guessed) === normalizeValue(answer);

  return {
    status: same ? "correct" : "incorrect",
    direction: null,
    matched: same ? [guessed] : [],
  };
}

function compareNumbers(
  guessed: number | null,
  answer: number | null,
  tolerance = 0,
  relativeTolerance = 0,
): AttributeComparison {
  if (
    guessed === null ||
    answer === null ||
    !Number.isFinite(guessed) ||
    !Number.isFinite(answer)
  ) {
    return {
      status: "unknown",
      direction: null,
      matched: [],
    };
  }

  if (guessed === answer) {
    return {
      status: "correct",
      direction: null,
      matched: [],
    };
  }

  const difference = Math.abs(answer - guessed);
  const allowedDifference = Math.max(
    tolerance,
    Math.abs(guessed) * relativeTolerance,
  );

  return {
    status: difference <= allowedDifference ? "partial" : "incorrect",
    direction: answer > guessed ? "higher" : "lower",
    matched: [],
  };
}

function parseScore(value: string | null): number | null {
  if (!value) return null;

  const score = Number.parseInt(value, 10);

  return Number.isFinite(score) ? score : null;
}

/**
 * Compares a guessed game against today's answer.
 * Only returns information about the guessed game's attributes.
 */
export function compareDailyGames(
  guess: GameDetails,
  answer: GameDetails,
): DailyComparison {
  return {
    genres: compareLists(guess.genres, answer.genres),

    developers: compareLists(
      guess.developers,
      answer.developers,
    ),

    publishers: compareLists(
      guess.publishers,
      answer.publishers,
    ),

    releaseYear: compareNumbers(
      guess.release_year,
      answer.release_year,
      2,
    ),

    basePrice: compareNumbers(
      guess.base_price,
      answer.base_price,
      500,
      0.2,
    ),

    metacritic: compareNumbers(
      parseScore(guess.metacritic_score),
      parseScore(answer.metacritic_score),
      5,
    ),

    recommendations: compareNumbers(
      guess.recommendations_total,
      answer.recommendations_total,
      0,
      0.2,
    ),

    gameType: compareText(
      guess.game_type,
      answer.game_type,
    ),
  };
}

export function normalizeGameName(name: string): string {
  return name
    .toLowerCase()
    .normalize("NFKD")
    .replace(/[\u0300-\u036f]/g, "")
    .replace(/[^a-z0-9]+/g, " ")
    .trim();
}
