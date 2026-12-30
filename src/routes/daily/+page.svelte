<script lang="ts">
  import { onMount } from "svelte";

  import {
    DAILY_MAX_ATTEMPTS,
    getDailyPuzzle,
    searchDailyGames,
    type DailyPuzzle,
  } from "$lib/daily/daily";

  import {
    completeDaily,
    getDailyDay,
    getDailyStats,
    saveDailyGuess,
    type DailyDay,
    type DailyStats,
  } from "$lib/daily/storage";

  import {
    getDailyGameDetails,
    type GameDetails,
    type GameSummary,
  } from "$lib/api";

  import { t } from "$lib/i18n";
  import { language } from "$lib/store";

  import "$lib/styles/daily.css";

  type MatchStatus = "correct" | "partial" | "incorrect" | "unknown";
  type GuessEntry = GameDetails;

  const tr = (key: Parameters<typeof t>[0]) => t(key, $language);

  let puzzle = $state<DailyPuzzle | null>(null);
  let day = $state<DailyDay | null>(null);
  let stats = $state<DailyStats>(getDailyStats());

  let guesses = $state<GuessEntry[]>([]);
  let searchResults = $state<GameSummary[]>([]);

  let query = $state("");
  let loading = $state(true);
  let searching = $state(false);
  let submitting = $state(false);

  let errorMessage = $state("");
  let puzzleDate = $state("");

  let searchTimeout: ReturnType<typeof setTimeout>;
  let searchRequest = 0;

  const maxAttempts = DAILY_MAX_ATTEMPTS;
  const guessDistribution = [1, 2, 3, 4, 5, 6];

  const attemptsLeft = $derived(
    Math.max(0, maxAttempts - (day?.guesses.length ?? 0))
  );

  const isFinished = $derived(
    day !== null && day.status !== "playing"
  );

  const isWon = $derived(day?.status === "won");

  const winPercentage = $derived(
    stats.played > 0
      ? Math.round((stats.wins / stats.played) * 100)
      : 0
  );

  const maxDistribution = $derived(
    Math.max(1, ...Object.values(stats.guessDistribution))
  );

  function formatDate(date: string): string {
    return new Date(`${date}T00:00:00Z`).toLocaleDateString(
      $language === "ru" ? "ru-RU" : $language === "pl" ? "pl-PL" : "en-US",
      {
        weekday: "long",
        day: "numeric",
        month: "long",
        year: "numeric",
        timeZone: "UTC",
      }
    );
  }

  function normalizeValue(value: string): string {
    return value
      .trim()
      .toLowerCase()
      .normalize("NFKD")
      .replace(/[\u0300-\u036f]/g, "");
  }

  function getReleaseYear(game: GameDetails): number | null {
    if (game.release_year && game.release_year > 0) {
      return game.release_year;
    }

    if (!game.release_date) return null;

    const match = game.release_date.match(/\b(19|20)\d{2}\b/);

    return match ? Number(match[0]) : null;
  }

  function getMetacritic(game: GameDetails): number | null {
    if (!game.metacritic_score) return null;

    const value = Number.parseInt(game.metacritic_score, 10);

    return Number.isFinite(value) ? value : null;
  }

  function compareNumber(
    guessed: number | null,
    answer: number | null,
    tolerance = 0
  ): MatchStatus {
    if (guessed === null || answer === null) return "unknown";

    if (guessed === answer) return "correct";

    if (Math.abs(guessed - answer) <= tolerance) {
      return "partial";
    }

    return "incorrect";
  }

  function compareLists(
    guessed: string[],
    answer: string[]
  ): MatchStatus {
    if (!guessed.length || !answer.length) return "unknown";

    const guessedSet = new Set(guessed.map(normalizeValue));
    const answerSet = new Set(answer.map(normalizeValue));

    const common = [...guessedSet].filter((value) =>
      answerSet.has(value)
    );

    if (common.length === 0) return "incorrect";

    if (
      common.length === guessedSet.size &&
      common.length === answerSet.size
    ) {
      return "correct";
    }

    return "partial";
  }

  function compareText(
    guessed: string | null,
    answer: string | null
  ): MatchStatus {
    if (!guessed || !answer) return "unknown";

    return normalizeValue(guessed) === normalizeValue(answer)
      ? "correct"
      : "incorrect";
  }

  function comparePrice(
    guessed: GameDetails,
    answer: GameDetails
  ): MatchStatus {
    if (guessed.is_free && answer.is_free) return "correct";

    if (guessed.is_free !== answer.is_free) return "incorrect";

    return compareNumber(
      guessed.base_price,
      answer.base_price,
      Math.max(500, (answer.base_price ?? 0) * 0.1)
    );
  }

  function getDirection(
    guessed: number | null,
    answer: number | null
  ): string {
    if (guessed === null || answer === null || guessed === answer) {
      return "";
    }

    return guessed < answer ? "↑" : "↓";
  }

  function getPriceDirection(
    guessed: GameDetails,
    answer: GameDetails
  ): string {
    if (guessed.is_free || answer.is_free) return "";

    return getDirection(guessed.base_price, answer.base_price);
  }

  function getPriceLabel(game: GameDetails): string {
    if (game.is_free) return tr("daily.free");

    if (game.base_price === null) return tr("daily.unknown");

    return `$${(game.base_price / 100).toFixed(2)}`;
  }

  function getYearLabel(game: GameDetails): string {
    return getReleaseYear(game)?.toString() ?? tr("daily.unknown");
  }

  function getMetacriticLabel(game: GameDetails): string {
    return getMetacritic(game)?.toString() ?? tr("daily.na");
  }

  function getTypeLabel(game: GameDetails): string {
    if (!game.game_type) return tr("daily.unknown");

    return game.game_type.charAt(0).toUpperCase() +
      game.game_type.slice(1);
  }

  function getListLabel(values: string[]): string {
    return values.length ? values.join(", ") : tr("daily.unknown");
  }

  function getStatusLabel(status: MatchStatus): string {
    switch (status) {
      case "correct":
        return tr("daily.matchStatus");
      case "partial":
        return tr("daily.closeStatus");
      case "incorrect":
        return tr("daily.noMatchStatus");
      default:
        return tr("daily.na");
    }
  }

  function getAttemptClass(index: number): string {
    if (index >= guesses.length) return "empty";

    if (guesses[index].app_id === puzzle?.appId) {
      return "correct";
    }

    return "incorrect";
  }

  function getYearStatus(guess: GameDetails): MatchStatus {
    return compareNumber(
      getReleaseYear(guess),
      puzzle ? getReleaseYear(puzzle.details) : null,
      2
    );
  }

  function getPriceStatus(guess: GameDetails): MatchStatus {
    return puzzle
      ? comparePrice(guess, puzzle.details)
      : "unknown";
  }

  function getTypeStatus(guess: GameDetails): MatchStatus {
    return compareText(
      guess.game_type,
      puzzle?.details.game_type ?? null
    );
  }

  function getGenreStatus(guess: GameDetails): MatchStatus {
    return compareLists(
      guess.genres,
      puzzle?.details.genres ?? []
    );
  }

  function getDeveloperStatus(guess: GameDetails): MatchStatus {
    return compareLists(
      guess.developers,
      puzzle?.details.developers ?? []
    );
  }

  function getPublisherStatus(guess: GameDetails): MatchStatus {
    return compareLists(
      guess.publishers,
      puzzle?.details.publishers ?? []
    );
  }

  function getMetacriticStatus(guess: GameDetails): MatchStatus {
    return compareNumber(
      getMetacritic(guess),
      puzzle ? getMetacritic(puzzle.details) : null,
      5
    );
  }

  function getYearDirection(guess: GameDetails): string {
    return getDirection(
      getReleaseYear(guess),
      puzzle ? getReleaseYear(puzzle.details) : null
    );
  }

  function getMetacriticDirection(guess: GameDetails): string {
    return getDirection(
      getMetacritic(guess),
      puzzle ? getMetacritic(puzzle.details) : null
    );
  }

  function getHintYear(): string {
    if (!puzzle) return tr("daily.unknown");

    return getYearLabel(puzzle.details);
  }

  function getDeveloper(): string {
    return puzzle?.details.developers?.[0] ?? tr("daily.unknown");
  }

  function getGenres(): string {
    return puzzle?.details.genres?.join(", ") || tr("daily.unknown");
  }

  function getPublisher(): string {
    return puzzle?.details.publishers?.[0] ?? tr("daily.unknown");
  }

  function getDistributionWidth(attempt: number): string {
    const value = stats.guessDistribution[attempt] ?? 0;

    return `${Math.max(4, (value / maxDistribution) * 100)}%`;
  }

  function createFallbackGame(appId: number): GameDetails {
    return {
      app_id: appId,
      name: `Steam App ${appId}`,
      header_image: null,
      short_description: null,
      price: null,
      discount_percent: null,
      base_price: null,
      is_free: false,
      game_type: null,
      release_year: null,
      genres: [],
      developers: [],
      publishers: [],
      release_date: null,
      metacritic_score: null,
      recommendations_total: null,
      supported_languages: null,
    };
  }

  async function restoreGuesses(
    savedDay: DailyDay
  ): Promise<GuessEntry[]> {
    return Promise.all(
      savedDay.guesses.map(async (appId) => {
        try {
          return await getDailyGameDetails(appId);
        } catch (error) {
          console.error(
            `Failed to restore Daily guess ${appId}:`,
            error
          );

          return createFallbackGame(appId);
        }
      })
    );
  }

  async function initialize() {
    loading = true;
    errorMessage = "";

    try {
      puzzleDate = new Date().toISOString().slice(0, 10);

      const loadedPuzzle = await getDailyPuzzle(puzzleDate);
      puzzle = loadedPuzzle;

      let savedDay = getDailyDay(puzzleDate);

      if (
        savedDay.status === "playing" &&
        savedDay.guesses.includes(loadedPuzzle.appId)
      ) {
        savedDay = completeDaily(puzzleDate, true);
      } else if (
        savedDay.status === "playing" &&
        savedDay.guesses.length >= maxAttempts
      ) {
        savedDay = completeDaily(puzzleDate, false);
      }

      day = savedDay;
      guesses = await restoreGuesses(savedDay);
      stats = getDailyStats();
    } catch (error) {
      console.error("Failed to load PLAYLE Daily:", error);
      errorMessage = tr("daily.loadError");
    } finally {
      loading = false;
    }
  }

  function handleSearch(value: string) {
    query = value;

    clearTimeout(searchTimeout);

    const term = value.trim();

    if (term.length < 2 || isFinished || submitting) {
      searchResults = [];
      searching = false;
      return;
    }

    const requestId = ++searchRequest;

    searchTimeout = setTimeout(async () => {
      searching = true;

      try {
        const results = await searchDailyGames(term, 10);

        if (requestId === searchRequest) {
          const usedIds = new Set(day?.guesses ?? []);

          searchResults = results.filter(
            (game) => !usedIds.has(game.app_id)
          );
        }
      } catch (error) {
        console.error("Daily search failed:", error);

        if (requestId === searchRequest) {
          searchResults = [];
        }
      } finally {
        if (requestId === searchRequest) {
          searching = false;
        }
      }
    }, 300);
  }

  async function submitGuess(game: GameSummary) {
    if (
      !puzzle ||
      !day ||
      day.status !== "playing" ||
      submitting ||
      day.guesses.includes(game.app_id)
    ) {
      return;
    }

    submitting = true;
    errorMessage = "";

    try {
      const details = await getDailyGameDetails(game.app_id);

      const updatedDay = saveDailyGuess(
        puzzle.date,
        game.app_id
      );

      if (updatedDay.guesses.length === day.guesses.length) {
        return;
      }

      guesses = [...guesses, details];
      day = updatedDay;

      if (game.app_id === puzzle.appId) {
        day = completeDaily(puzzle.date, true);
      } else if (updatedDay.guesses.length >= maxAttempts) {
        day = completeDaily(puzzle.date, false);
      }

      stats = getDailyStats();

      query = "";
      searchResults = [];
      searchRequest++;
    } catch (error) {
      console.error("Failed to submit Daily guess:", error);
      errorMessage = tr("daily.submitError");
    } finally {
      submitting = false;
    }
  }

  function retry() {
    void initialize();
  }

  onMount(() => {
    void initialize();

    return () => {
      clearTimeout(searchTimeout);
      searchRequest++;
    };
  });
</script>

<svelte:head>
  <title>PLAYLE Daily</title>
  <meta
    name="description"
    content={tr("daily.subtitle")}
  />
</svelte:head>

<section class="daily">
  <header class="daily-header">
    <div>
      <div class="daily-eyebrow">
        <span class="daily-live-dot"></span>
        PLAYLE ARCADE
      </div>

      <h1>Daily</h1>

      <p class="daily-subtitle">
        {tr("daily.subtitle")}
      </p>
    </div>

    <div class="daily-date">
      <span class="daily-date-label">{tr("daily.todayChallenge")}</span>
      <span class="daily-date-value">
        {puzzleDate ? formatDate(puzzleDate) : tr("daily.loadingDate")}
      </span>
    </div>
  </header>

  {#if loading}
    <div class="daily-loading">
      <div class="daily-spinner"></div>
      <span>{tr("daily.preparing")}</span>
    </div>
  {:else if errorMessage && !puzzle}
    <div class="daily-error">
      <p>{errorMessage}</p>
      <button class="daily-button" onclick={retry}>
        {tr("daily.tryAgain")}
      </button>
    </div>
  {:else if puzzle && day}
    <div class="daily-layout">
      {#if guesses.length > 0}
        <div class="daily-comparison daily-card">
          <div class="daily-comparison-heading">
            <div>
              <span class="daily-section-label">{tr("daily.gameData")}</span>
              <h2>{tr("daily.comparison")}</h2>
            </div>

            <div class="daily-legend">
              <span>
                <i class="legend-correct"></i>
                {tr("daily.match")}
              </span>
              <span>
                <i class="legend-partial"></i>
                {tr("daily.close")}
              </span>
              <span>
                <i class="legend-incorrect"></i>
                {tr("daily.noMatch")}
              </span>
            </div>
          </div>

          <div class="daily-comparison-scroll">
            <div class="daily-comparison-table">
              <div class="daily-comparison-row daily-comparison-header">
                <div class="daily-comparison-game-label">{tr("daily.game")}</div>
                <div>{tr("daily.year")}</div>
                <div>{tr("daily.price")}</div>
                <div>{tr("daily.type")}</div>
                <div>{tr("daily.genres")}</div>
                <div>{tr("daily.developer")}</div>
                <div>{tr("daily.publisher")}</div>
                <div>{tr("daily.metacritic")}</div>
              </div>

              {#each guesses as guess (guess.app_id)}
                <div class="daily-comparison-row">
                  <div class="daily-comparison-game">
                    {#if guess.header_image}
                      <img src={guess.header_image} alt="" />
                    {/if}

                    <span title={guess.name}>{guess.name}</span>
                  </div>

                  <div class={`daily-match-cell match-${getYearStatus(guess)}`}>
                    <span class="daily-match-value">
                      {getYearLabel(guess)} {getYearDirection(guess)}
                    </span>
                    <span class="daily-match-status">
                      {getStatusLabel(getYearStatus(guess))}
                    </span>
                  </div>

                  <div class={`daily-match-cell match-${getPriceStatus(guess)}`}>
                    <span class="daily-match-value">
                      {getPriceLabel(guess)}
                      {getPriceDirection(guess, puzzle.details)}
                    </span>
                    <span class="daily-match-status">
                      {getStatusLabel(getPriceStatus(guess))}
                    </span>
                  </div>

                  <div class={`daily-match-cell match-${getTypeStatus(guess)}`}>
                    <span class="daily-match-value">
                      {getTypeLabel(guess)}
                    </span>
                    <span class="daily-match-status">
                      {getStatusLabel(getTypeStatus(guess))}
                    </span>
                  </div>

                  <div class={`daily-match-cell match-${getGenreStatus(guess)}`}>
                    <span class="daily-match-value">
                      {getListLabel(guess.genres)}
                    </span>
                    <span class="daily-match-status">
                      {getStatusLabel(getGenreStatus(guess))}
                    </span>
                  </div>

                  <div class={`daily-match-cell match-${getDeveloperStatus(guess)}`}>
                    <span class="daily-match-value">
                      {getListLabel(guess.developers)}
                    </span>
                    <span class="daily-match-status">
                      {getStatusLabel(getDeveloperStatus(guess))}
                    </span>
                  </div>

                  <div class={`daily-match-cell match-${getPublisherStatus(guess)}`}>
                    <span class="daily-match-value">
                      {getListLabel(guess.publishers)}
                    </span>
                    <span class="daily-match-status">
                      {getStatusLabel(getPublisherStatus(guess))}
                    </span>
                  </div>

                  <div class={`daily-match-cell match-${getMetacriticStatus(guess)}`}>
                    <span class="daily-match-value">
                      {getMetacriticLabel(guess)}
                      {getMetacriticDirection(guess)}
                    </span>
                    <span class="daily-match-status">
                      {getStatusLabel(getMetacriticStatus(guess))}
                    </span>
                  </div>
                </div>
              {/each}
            </div>
          </div>
        </div>
      {/if}

      <main class="daily-main">
        <div class="daily-game-card daily-card">
          <div class="daily-card-top">
            <div>
              <span class="daily-section-label">
                {tr("daily.mysteryGame")}
              </span>

              <h2>
                {#if isFinished}
                  {isWon ? tr("daily.youGotIt") : tr("daily.gameOver")}
                {:else}
                  {tr("daily.whichGame")}
                {/if}
              </h2>
            </div>

            <div class="daily-attempt-counter">
              <strong>{attemptsLeft}</strong>
              <span>{tr("daily.left")}</span>
            </div>
          </div>

          <div class="daily-cover">
            {#if isFinished}
              {#if puzzle.details.header_image}
                <img
                  src={puzzle.details.header_image}
                  alt={puzzle.details.name}
                />
              {/if}

              <div class="daily-cover-overlay">
                <span class="daily-reveal-label">{tr("daily.todayGame")}</span>
                <strong>{puzzle.details.name}</strong>

                <span>
                  {isWon
                    ? `${tr("daily.solvedIn")} ${day.guesses.length} ${
                        day.guesses.length === 1
                          ? tr("daily.attempt")
                          : tr("daily.attempts")
                      }`
                    : tr("daily.betterLuck")}
                </span>
              </div>
            {:else}
              <div class="daily-hidden-cover">
                <div class="daily-question-mark">?</div>
                <span>{tr("daily.mysterySteamGame")}</span>
              </div>
            {/if}
          </div>

          <div class="daily-attempts">
            {#each Array(maxAttempts) as _, index}
              <div
                class={{
                  "daily-attempt": true,
                  [getAttemptClass(index)]: true
                }}
              >
                <span class="daily-attempt-number">
                  {index + 1}
                </span>

                {#if guesses[index]}
                  <span class="daily-attempt-name">
                    {guesses[index].name}
                  </span>

                  <span class="daily-attempt-status">
                    {guesses[index].app_id === puzzle.appId ? "✓" : "×"}
                  </span>
                {:else}
                  <span class="daily-attempt-placeholder">
                    {tr("daily.attempt")} {index + 1}
                  </span>
                {/if}
              </div>
            {/each}
          </div>

          {#if !isFinished}
            <div class="daily-search">
              <label for="daily-search-input">{tr("daily.findGame")}</label>

              <div class="daily-search-input-wrap">
                <svg viewBox="0 0 24 24" aria-hidden="true">
                  <circle cx="11" cy="11" r="7"></circle>
                  <path d="m16 16 4 4"></path>
                </svg>

                <input
                  id="daily-search-input"
                  type="text"
                  placeholder={tr("daily.searchPlaceholder")}
                  value={query}
                  oninput={(event) =>
                    handleSearch(event.currentTarget.value)}
                  autocomplete="off"
                  disabled={submitting}
                />

                {#if searching || submitting}
                  <div class="daily-input-spinner"></div>
                {/if}
              </div>

              {#if searchResults.length > 0}
                <div class="daily-search-results">
                  {#each searchResults as game (game.app_id)}
                    <button
                      class="daily-search-result"
                      onclick={() => submitGuess(game)}
                      disabled={submitting}
                    >
                      {#if game.header_image}
                        <img
                          src={game.header_image}
                          alt=""
                          loading="lazy"
                        />
                      {:else}
                        <div class="daily-result-placeholder">?</div>
                      {/if}

                      <span>{game.name}</span>
                      <span class="daily-result-add">+</span>
                    </button>
                  {/each}
                </div>
              {:else if query.trim().length >= 2 && !searching}
                <div class="daily-search-empty">
                  {tr("daily.noGamesFound")}
                </div>
              {/if}
            </div>
          {:else}
            <div class="daily-result-message">
              <div class="daily-result-icon">
                {isWon ? "✓" : "!"}
              </div>

              <div>
                <strong>
                  {isWon
                    ? tr("daily.challengeCompleted")
                    : tr("daily.challengeFinished")}
                </strong>

                <span>
                  {isWon
                    ? tr("daily.comeBackTomorrow")
                    : tr("daily.answerRevealed")}
                </span>
              </div>
            </div>
          {/if}

          {#if errorMessage}
            <p class="daily-inline-error">{errorMessage}</p>
          {/if}
        </div>
      </main>

      <aside class="daily-sidebar">
        <div class="daily-hints-card daily-card">
          <div class="daily-card-heading">
            <div>
              <span class="daily-section-label">{tr("daily.intelligence")}</span>
              <h2>{tr("daily.hints")}</h2>
            </div>

            <span class="daily-hint-progress">
              {Math.min(day.guesses.length, 4)} / 4 {tr("daily.unlocked")}
            </span>
          </div>

          <div class="daily-hints">
            <div class="daily-hint">
              <div class="daily-hint-icon">01</div>

              <div class="daily-hint-content">
                <strong>{tr("daily.developerHint")}</strong>

                {#if day.guesses.length >= 1 || isFinished}
                  <span>{getDeveloper()}</span>
                {:else}
                  <span class="daily-hint-locked">
                    {tr("daily.firstGuessUnlock")}
                  </span>
                {/if}
              </div>

              <span class="daily-hint-state">
                {day.guesses.length >= 1 || isFinished ? "✓" : tr("daily.locked")}
              </span>
            </div>

            <div class="daily-hint">
              <div class="daily-hint-icon">02</div>

              <div class="daily-hint-content">
                <strong>{tr("daily.releaseYear")}</strong>

                {#if day.guesses.length >= 2 || isFinished}
                  <span>{getHintYear()}</span>
                {:else}
                  <span class="daily-hint-locked">
                    {tr("daily.twoGuessesUnlock")}
                  </span>
                {/if}
              </div>

              <span class="daily-hint-state">
                {day.guesses.length >= 2 || isFinished ? "✓" : tr("daily.locked")}
              </span>
            </div>

            <div class="daily-hint">
              <div class="daily-hint-icon">03</div>

              <div class="daily-hint-content">
                <strong>{tr("daily.genres")}</strong>

                {#if day.guesses.length >= 3 || isFinished}
                  <span>{getGenres()}</span>
                {:else}
                  <span class="daily-hint-locked">
                    {tr("daily.threeGuessesUnlock")}
                  </span>
                {/if}
              </div>

              <span class="daily-hint-state">
                {day.guesses.length >= 3 || isFinished ? "✓" : tr("daily.locked")}
              </span>
            </div>

            <div class="daily-hint">
              <div class="daily-hint-icon">04</div>

              <div class="daily-hint-content">
                <strong>{tr("daily.publisherHint")}</strong>

                {#if day.guesses.length >= 4 || isFinished}
                  <span>{getPublisher()}</span>
                {:else}
                  <span class="daily-hint-locked">
                    {tr("daily.fourGuessesUnlock")}
                  </span>
                {/if}
              </div>

              <span class="daily-hint-state">
                {day.guesses.length >= 4 || isFinished ? "✓" : tr("daily.locked")}
              </span>
            </div>
          </div>
        </div>

        <div class="daily-stats-card daily-card">
          <div class="daily-card-heading">
            <div>
              <span class="daily-section-label">{tr("daily.yourProgress")}</span>
              <h2>{tr("daily.statistics")}</h2>
            </div>

            <div class="daily-stats-icon">↗</div>
          </div>

          <div class="daily-stats-grid">
            <div class="daily-stat">
              <strong>{stats.played}</strong>
              <span>{tr("daily.played")}</span>
            </div>

            <div class="daily-stat">
              <strong>{winPercentage}%</strong>
              <span>{tr("daily.winRate")}</span>
            </div>

            <div class="daily-stat">
              <strong>{stats.currentStreak}</strong>
              <span>{tr("daily.currentStreak")}</span>
            </div>

            <div class="daily-stat">
              <strong>{stats.maxStreak}</strong>
              <span>{tr("daily.bestStreak")}</span>
            </div>
          </div>

          <div class="daily-distribution">
            <div class="daily-distribution-heading">
              <strong>{tr("daily.guessDistribution")}</strong>
              <span>{tr("daily.wins")}</span>
            </div>

            {#each guessDistribution as attempt}
              <div class="daily-distribution-row">
                <span>{attempt}</span>

                <div class="daily-distribution-track">
                  <div
                    class={{
                      "daily-distribution-bar": true,
                      highlighted: isWon &&
                        day.guesses.length === attempt
                    }}
                    style={`width: ${getDistributionWidth(attempt)}`}
                  ></div>
                </div>

                <span class="daily-distribution-value">
                  {stats.guessDistribution[attempt] ?? 0}
                </span>
              </div>
            {/each}
          </div>
        </div>

        <div class="daily-info-card daily-card">
          <span class="daily-section-label">{tr("daily.howToPlay")}</span>

          <h3>{tr("daily.knowLibrary")}</h3>

          <p>
            {tr("daily.instructions")}
          </p>

          <div class="daily-info-divider"></div>

          <div class="daily-info-rule">
            <span>01</span>
            <p>{tr("daily.rule1")}</p>
          </div>

          <div class="daily-info-rule">
            <span>02</span>
            <p>{tr("daily.rule2")}</p>
          </div>

          <div class="daily-info-rule">
            <span>03</span>
            <p>{tr("daily.rule3")}</p>
          </div>

          <div class="daily-info-rule">
            <span>04</span>
            <p>{tr("daily.rule4")}</p>
          </div>
        </div>
      </aside>
    </div>
  {/if}
</section>