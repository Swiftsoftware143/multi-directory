-- 231_games_daily_puzzles.sql — daily puzzles / games add-on (ZaarHub mobile app).
--
-- The ZaarHub app ships a daily-puzzles add-on (Causeway, Palms, City Blocks, Bonus) that
-- awards ZaarCash for streaks. The app calls 7 server routes that did not exist; this adds the
-- tables behind them. Points themselves live in the existing ZaarCash ledger (loy_ledger / the
-- loy_wallets balance); the tables here hold the puzzles, the players, the daily attempts, the
-- paid-event idempotency keys, and the streak/badge/board bookkeeping.
--
-- Answers (game_puzzles.solution) are SERVER-ONLY: they never leave the server except one step
-- at a time as a hint. 400 days of puzzles (with answers) load in 232.
--
-- visitor_id is the real type of visitor_accounts.id (uuid) — the pack wrote `text` because the
-- author did not know the type; the FK is added here so a staff users.id can never be mistaken
-- for a shopper.

CREATE TABLE IF NOT EXISTS public.game_puzzles (
    puzzle_date date  NOT NULL,
    game        text  NOT NULL CHECK (game IN ('causeway', 'palms', 'blocks', 'bonus')),
    puzzle      jsonb NOT NULL,
    solution    text  NOT NULL,
    PRIMARY KEY (puzzle_date, game)
);

CREATE TABLE IF NOT EXISTS public.game_players (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    visitor_id  uuid UNIQUE REFERENCES public.visitor_accounts(id) ON DELETE CASCADE,
    guest_id    uuid UNIQUE,
    streak_days integer NOT NULL DEFAULT 0,
    streak_best integer NOT NULL DEFAULT 0,
    streak_last date,
    freezes     integer NOT NULL DEFAULT 0 CHECK (freezes BETWEEN 0 AND 2),
    welcomed    boolean NOT NULL DEFAULT false,
    on_board    boolean NOT NULL DEFAULT false,
    created_at  timestamptz NOT NULL DEFAULT now(),
    CHECK (visitor_id IS NOT NULL OR guest_id IS NOT NULL)
);

CREATE TABLE IF NOT EXISTS public.game_attempts (
    id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    player_id      uuid NOT NULL REFERENCES public.game_players ON DELETE CASCADE,
    puzzle_date    date NOT NULL,
    game           text NOT NULL,
    directory_slug text NOT NULL,
    started_at     timestamptz NOT NULL DEFAULT now(),
    finished_at    timestamptz,
    seconds        integer,
    hints          integer NOT NULL DEFAULT 0,
    CONSTRAINT game_attempts_one_try UNIQUE (player_id, puzzle_date, game),
    FOREIGN KEY (puzzle_date, game) REFERENCES public.game_puzzles (puzzle_date, game)
);
CREATE INDEX IF NOT EXISTS game_attempts_board
    ON public.game_attempts (directory_slug, game, puzzle_date, seconds)
    WHERE finished_at IS NOT NULL;

-- One row for each thing that paid. The primary key is what stops anything paying twice.
CREATE TABLE IF NOT EXISTS public.game_points (
    player_id uuid NOT NULL REFERENCES public.game_players ON DELETE CASCADE,
    event_key text NOT NULL,
    day       date NOT NULL,
    amount    integer NOT NULL CHECK (amount >= 0),
    is_bonus  boolean NOT NULL DEFAULT false,
    ledger_id text,
    PRIMARY KEY (player_id, event_key)
);
CREATE INDEX IF NOT EXISTS game_points_day ON public.game_points (player_id, day);

CREATE TABLE IF NOT EXISTS public.game_frozen_days (
    player_id uuid NOT NULL REFERENCES public.game_players ON DELETE CASCADE,
    day       date NOT NULL,
    PRIMARY KEY (player_id, day)
);

CREATE TABLE IF NOT EXISTS public.game_badges (
    player_id uuid NOT NULL REFERENCES public.game_players ON DELETE CASCADE,
    days      integer NOT NULL,
    earned_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (player_id, days)
);

CREATE TABLE IF NOT EXISTS public.game_sponsors (
    id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    directory_slug text NOT NULL,
    business_slug  text NOT NULL,
    line           text CHECK (char_length(line) <= 60),
    starts_on      date NOT NULL,
    ends_on        date NOT NULL CHECK (ends_on >= starts_on)
);
CREATE INDEX IF NOT EXISTS game_sponsors_now
    ON public.game_sponsors (directory_slug, starts_on, ends_on);
