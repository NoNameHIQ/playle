
export type DailyStatus = "playing" | "won" | "lost";

export interface DailyDay {
  date: string;
  guesses: number[];
  status: DailyStatus;
  completedAt: number | null;
}

export interface DailyStats {
  played: number;
  wins: number;
  currentStreak: number;
  maxStreak: number;
  lastPlayedDate: string | null;
  lastWinDate: string | null;
  guessDistribution: Record<number, number>;
}

export interface DailyStorage {
  version: 1;
  days: Record<string, DailyDay>;
  stats: DailyStats;
}

const STORAGE_KEY = "playle-daily";
const STORAGE_VERSION = 1;
export const DAILY_MAX_ATTEMPTS = 6;

function createEmptyStats(): DailyStats {
  return {
    played: 0,
    wins: 0,
    currentStreak: 0,
    maxStreak: 0,
    lastPlayedDate: null,
    lastWinDate: null,
    guessDistribution: {
      1: 0,
      2: 0,
      3: 0,
      4: 0,
      5: 0,
      6: 0,
    },
  };
}

function createEmptyStorage(): DailyStorage {
  return {
    version: STORAGE_VERSION,
    days: {},
    stats: createEmptyStats(),
  };
}

function isDailyDay(value: unknown): value is DailyDay {
  if (!value || typeof value !== "object") return false;

  const day = value as Partial<DailyDay>;

  return (
    typeof day.date === "string" &&
    Array.isArray(day.guesses) &&
    day.guesses.every(
      (id) => Number.isInteger(id) && id > 0,
    ) &&
    day.guesses.length <= DAILY_MAX_ATTEMPTS &&
    ["playing", "won", "lost"].includes(day.status ?? "") &&
    (day.completedAt === null ||
      (typeof day.completedAt === "number" &&
        Number.isFinite(day.completedAt)))
  );
}

function isValidStorage(value: unknown): value is DailyStorage {
  if (!value || typeof value !== "object") return false;

  const data = value as Partial<DailyStorage>;

  if (
    data.version !== STORAGE_VERSION ||
    !data.days ||
    typeof data.days !== "object" ||
    !data.stats ||
    typeof data.stats !== "object"
  ) {
    return false;
  }

  const stats = data.stats as Partial<DailyStats>;

  const validDays = Object.entries(data.days).every(
    ([date, day]) =>
      isDailyDay(day) && day.date === date,
  );

    const distribution = stats.guessDistribution;

    const validStats =
    Number.isInteger(stats.played) &&
    Number.isInteger(stats.wins) &&
    Number.isInteger(stats.currentStreak) &&
    Number.isInteger(stats.maxStreak) &&
    stats.played! >= 0 &&
    stats.wins! >= 0 &&
    stats.wins! <= stats.played! &&
    stats.currentStreak! >= 0 &&
    stats.maxStreak! >= 0 &&
    (stats.lastPlayedDate === null ||
        typeof stats.lastPlayedDate === "string") &&
    (stats.lastWinDate === null ||
        typeof stats.lastWinDate === "string") &&
    !!distribution &&
    [1, 2, 3, 4, 5, 6].every(
        (attempt) =>
        Number.isInteger(distribution[attempt]) &&
        distribution[attempt] >= 0,
    );

  return validDays && validStats;
}

export function loadDailyStorage(): DailyStorage {
  if (typeof localStorage === "undefined") {
    return createEmptyStorage();
  }

  try {
    const raw = localStorage.getItem(STORAGE_KEY);

    if (!raw) return createEmptyStorage();

    const parsed: unknown = JSON.parse(raw);

    if (!isValidStorage(parsed)) {
      return createEmptyStorage();
    }

    return parsed;
  } catch {
    return createEmptyStorage();
  }
}

export function saveDailyStorage(data: DailyStorage): void {
  if (typeof localStorage === "undefined") return;

  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(data));
  } catch (error) {
    console.error("Failed to save PLAYLE Daily data:", error);
  }
}

export function getDailyDay(date: string): DailyDay {
  const storage = loadDailyStorage();
  const day = storage.days[date];

  if (day) {
    return {
      ...day,
      guesses: [...day.guesses],
    };
  }

  return {
    date,
    guesses: [],
    status: "playing",
    completedAt: null,
  };
}

export function saveDailyGuess(
  date: string,
  appId: number,
): DailyDay {
  if (!Number.isInteger(appId) || appId <= 0) {
    return getDailyDay(date);
  }

  const storage = loadDailyStorage();
  const existing = storage.days[date];

  const day: DailyDay = existing
    ? { ...existing, guesses: [...existing.guesses] }
    : {
        date,
        guesses: [],
        status: "playing",
        completedAt: null,
      };

  if (day.status !== "playing") return day;
  if (day.guesses.includes(appId)) return day;
  if (day.guesses.length >= DAILY_MAX_ATTEMPTS) return day;

  day.guesses.push(appId);

  storage.days[date] = day;
  saveDailyStorage(storage);

  return day;
}

export function completeDaily(
  date: string,
  won: boolean,
): DailyDay {
  const storage = loadDailyStorage();
  const existing = storage.days[date];

  if (!existing || existing.status !== "playing") {
    return existing
      ? { ...existing, guesses: [...existing.guesses] }
      : {
          date,
          guesses: [],
          status: "playing",
          completedAt: null,
        };
  }

  const day: DailyDay = {
    ...existing,
    guesses: [...existing.guesses],
    status: won ? "won" : "lost",
    completedAt: Date.now(),
  };

  storage.days[date] = day;
  storage.stats.played += 1;
  storage.stats.lastPlayedDate = date;

  if (won) {
    storage.stats.wins += 1;

    const attempts = day.guesses.length;

    if (attempts >= 1 && attempts <= DAILY_MAX_ATTEMPTS) {
      storage.stats.guessDistribution[attempts] += 1;
    }

    const yesterday = getPreviousDate(date);

    storage.stats.currentStreak =
      storage.stats.lastWinDate === yesterday
        ? storage.stats.currentStreak + 1
        : 1;

    storage.stats.maxStreak = Math.max(
      storage.stats.maxStreak,
      storage.stats.currentStreak,
    );

    storage.stats.lastWinDate = date;
  } else {
    storage.stats.currentStreak = 0;
  }

  saveDailyStorage(storage);

  return day;
}

export function getDailyStats(): DailyStats {
  return loadDailyStorage().stats;
}

export function getPreviousDate(date: string): string {
  const [year, month, day] = date.split("-").map(Number);

  const previous = new Date(
    Date.UTC(year, month - 1, day - 1),
  );

  return previous.toISOString().slice(0, 10);
}
