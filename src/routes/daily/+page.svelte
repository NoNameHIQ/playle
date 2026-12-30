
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

  import "$lib/styles/daily.css";

  type MatchStatus = "correct" | "partial" | "incorrect" | "unknown";
  type GuessEntry = GameDetails;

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
      undefined,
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
    if (game.is_free) return "Free";

    if (game.base_price === null) return "Unknown";

    return `$${(game.base_price / 100).toFixed(2)}`;
  }

  function getYearLabel(game: GameDetails): string {
    return getReleaseYear(game)?.toString() ?? "Unknown";
  }

  function getMetacriticLabel(game: GameDetails): string {
    return getMetacritic(game)?.toString() ?? "N/A";
  }

  function getTypeLabel(game: GameDetails): string {
    if (!game.game_type) return "Unknown";

    return game.game_type.charAt(0).toUpperCase() +
      game.game_type.slice(1);
  }

  function getListLabel(values: string[]): string {
    return values.length ? values.join(", ") : "Unknown";
  }

  function getStatusLabel(status: MatchStatus): string {
    switch (status) {
      case "correct":
        return "MATCH";
      case "partial":
        return "CLOSE";
      case "incorrect":
        return "NO MATCH";
      default:
        return "N/A";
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
    if (!puzzle) return "Unknown";

    return getYearLabel(puzzle.details);
  }

  function getDeveloper(): string {
    return puzzle?.details.developers?.[0] ?? "Unknown";
  }

  function getGenres(): string {
    return puzzle?.details.genres?.join(", ") || "Unknown";
  }

  function getPublisher(): string {
    return puzzle?.details.publishers?.[0] ?? "Unknown";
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
      errorMessage = "Couldn't load today's game. Please try again.";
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
      errorMessage = "Couldn't load or save this game. Please try again.";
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
    content="Guess today's Steam game in PLAYLE Daily."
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
        One game. Six attempts. Every day.
      </p>
    </div>

    <div class="daily-date">
      <span class="daily-date-label">TODAY'S CHALLENGE</span>
      <span class="daily-date-value">
        {puzzleDate ? formatDate(puzzleDate) : "Loading..."}
      </span>
    </div>
  </header>

  {#if loading}
    <div class="daily-loading">
      <div class="daily-spinner"></div>
      <span>Preparing today's game...</span>
    </div>
  {:else if errorMessage && !puzzle}
    <div class="daily-error">
      <p>{errorMessage}</p>
      <button class="daily-button" onclick={retry}>
        Try again
      </button>
    </div>
  {:else if puzzle && day}
    <div class="daily-layout">
      {#if guesses.length > 0}
        <div class="daily-comparison daily-card">
          <div class="daily-comparison-heading">
            <div>
              <span class="daily-section-label">GAME DATA</span>
              <h2>Comparison</h2>
            </div>

            <div class="daily-legend">
              <span>
                <i class="legend-correct"></i>
                Match
              </span>
              <span>
                <i class="legend-partial"></i>
                Close
              </span>
              <span>
                <i class="legend-incorrect"></i>
                No match
              </span>
            </div>
          </div>

          <div class="daily-comparison-scroll">
            <div class="daily-comparison-table">
              <div class="daily-comparison-row daily-comparison-header">
                <div class="daily-comparison-game-label">GAME</div>
                <div>YEAR</div>
                <div>PRICE</div>
                <div>TYPE</div>
                <div>GENRES</div>
                <div>DEVELOPER</div>
                <div>PUBLISHER</div>
                <div>METACRITIC</div>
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
                THE MYSTERY GAME
              </span>

              <h2>
                {#if isFinished}
                  {isWon ? "You got it!" : "Game over"}
                {:else}
                  Which game is it?
                {/if}
              </h2>
            </div>

            <div class="daily-attempt-counter">
              <strong>{attemptsLeft}</strong>
              <span>LEFT</span>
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
                <span class="daily-reveal-label">TODAY'S GAME</span>
                <strong>{puzzle.details.name}</strong>

                <span>
                  {isWon
                    ? `Solved in ${day.guesses.length} ${day.guesses.length === 1 ? "attempt" : "attempts"}`
                    : "Better luck tomorrow"}
                </span>
              </div>
            {:else}
              <div class="daily-hidden-cover">
                <div class="daily-question-mark">?</div>
                <span>MYSTERY STEAM GAME</span>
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
                    Attempt {index + 1}
                  </span>
                {/if}
              </div>
            {/each}
          </div>

          {#if !isFinished}
            <div class="daily-search">
              <label for="daily-search-input">FIND A STEAM GAME</label>

              <div class="daily-search-input-wrap">
                <svg viewBox="0 0 24 24" aria-hidden="true">
                  <circle cx="11" cy="11" r="7"></circle>
                  <path d="m16 16 4 4"></path>
                </svg>

                <input
                  id="daily-search-input"
                  type="text"
                  placeholder="Search for a game..."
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
                  No games found.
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
                  {isWon ? "Challenge completed" : "Challenge finished"}
                </strong>

                <span>
                  {isWon
                    ? "Come back tomorrow for another game."
                    : "The correct answer has been revealed."}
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
              <span class="daily-section-label">INTELLIGENCE</span>
              <h2>Hints</h2>
            </div>

            <span class="daily-hint-progress">
              {Math.min(day.guesses.length, 4)} / 4 unlocked
            </span>
          </div>

          <div class="daily-hints">
            <div class="daily-hint">
              <div class="daily-hint-icon">01</div>

              <div class="daily-hint-content">
                <strong>Developer</strong>

                {#if day.guesses.length >= 1 || isFinished}
                  <span>{getDeveloper()}</span>
                {:else}
                  <span class="daily-hint-locked">
                    Make your first guess to unlock
                  </span>
                {/if}
              </div>

              <span class="daily-hint-state">
                {day.guesses.length >= 1 || isFinished ? "✓" : "LOCKED"}
              </span>
            </div>

            <div class="daily-hint">
              <div class="daily-hint-icon">02</div>

              <div class="daily-hint-content">
                <strong>Release year</strong>

                {#if day.guesses.length >= 2 || isFinished}
                  <span>{getHintYear()}</span>
                {:else}
                  <span class="daily-hint-locked">
                    Make two guesses to unlock
                  </span>
                {/if}
              </div>

              <span class="daily-hint-state">
                {day.guesses.length >= 2 || isFinished ? "✓" : "LOCKED"}
              </span>
            </div>

            <div class="daily-hint">
              <div class="daily-hint-icon">03</div>

              <div class="daily-hint-content">
                <strong>Genres</strong>

                {#if day.guesses.length >= 3 || isFinished}
                  <span>{getGenres()}</span>
                {:else}
                  <span class="daily-hint-locked">
                    Make three guesses to unlock
                  </span>
                {/if}
              </div>

              <span class="daily-hint-state">
                {day.guesses.length >= 3 || isFinished ? "✓" : "LOCKED"}
              </span>
            </div>

            <div class="daily-hint">
              <div class="daily-hint-icon">04</div>

              <div class="daily-hint-content">
                <strong>Publisher</strong>

                {#if day.guesses.length >= 4 || isFinished}
                  <span>{getPublisher()}</span>
                {:else}
                  <span class="daily-hint-locked">
                    Make four guesses to unlock
                  </span>
                {/if}
              </div>

              <span class="daily-hint-state">
                {day.guesses.length >= 4 || isFinished ? "✓" : "LOCKED"}
              </span>
            </div>
          </div>
        </div>

        <div class="daily-stats-card daily-card">
          <div class="daily-card-heading">
            <div>
              <span class="daily-section-label">YOUR PROGRESS</span>
              <h2>Statistics</h2>
            </div>

            <div class="daily-stats-icon">↗</div>
          </div>

          <div class="daily-stats-grid">
            <div class="daily-stat">
              <strong>{stats.played}</strong>
              <span>Played</span>
            </div>

            <div class="daily-stat">
              <strong>{winPercentage}%</strong>
              <span>Win rate</span>
            </div>

            <div class="daily-stat">
              <strong>{stats.currentStreak}</strong>
              <span>Current streak</span>
            </div>

            <div class="daily-stat">
              <strong>{stats.maxStreak}</strong>
              <span>Best streak</span>
            </div>
          </div>

          <div class="daily-distribution">
            <div class="daily-distribution-heading">
              <strong>Guess distribution</strong>
              <span>WINS</span>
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
          <span class="daily-section-label">HOW TO PLAY</span>

          <h3>Know your Steam library?</h3>

          <p>
            Guess the mystery game using Steam search. Compare game
            details after every attempt and use the hints to narrow
            down the answer.
          </p>

          <div class="daily-info-divider"></div>

          <div class="daily-info-rule">
            <span>01</span>
            <p>You have six attempts every day.</p>
          </div>

          <div class="daily-info-rule">
            <span>02</span>
            <p>Hints unlock as you make guesses.</p>
          </div>

          <div class="daily-info-rule">
            <span>03</span>
            <p>Green means match, yellow means close.</p>
          </div>

          <div class="daily-info-rule">
            <span>04</span>
            <p>Everyone gets the same daily game.</p>
          </div>
        </div>
      </aside>
    </div>
  {/if}
</section>
