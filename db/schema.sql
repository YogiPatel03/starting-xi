CREATE TABLE IF NOT EXISTS teams (
    team_id INTEGER PRIMARY KEY,
    team_name TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS matches (
    match_id INTEGER PRIMARY KEY,
    date_played DATE NOT NULL,
    match_week INTEGER NOT NULL,
    home_team_id INTEGER NOT NULL REFERENCES teams (team_id),
    away_team_id INTEGER NOT NULL REFERENCES teams (team_id) CHECK (home_team_id <> away_team_id),
    home_score INTEGER NOT NULL,
    away_score INTEGER NOT NULL
);