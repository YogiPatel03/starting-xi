import pandas as pd
import psycopg
from statsbombpy import sb

def extract_teams(matches: pd.DataFrame) -> list[tuple[int, str]]:
    teams = matches[["home_team_id", "home_team"]]
    teams = teams.drop_duplicates()
    return list(teams.itertuples(index=False, name=None))

def extract_matches(matches: pd.DataFrame) -> list[tuple]:
    m = matches[["match_id", "match_date", "match_week", "home_team_id", "away_team_id", "home_score", "away_score"]]
    return list(m.itertuples(index=False, name=None))

def insert_teams(conn: psycopg.Connection, teams: list[tuple[int, str]]) -> None:
    with conn.cursor() as cur:
        cur.executemany("""
            INSERT INTO teams (team_id, team_name) VALUES (%s ,%s) 
            ON CONFLICT (team_id) DO UPDATE SET team_name = EXCLUDED.team_name
            """,
            teams,
        )

def insert_matches(conn: psycopg.Connection, matches: list[tuple]) -> None:
    with conn.cursor() as cur:
        cur.executemany("""
            INSERT INTO matches (match_id, date_played, match_week, home_team_id, away_team_id, home_score, away_score)
            VALUES (%s, %s, %s, %s, %s, %s, %s)
            ON CONFLICT (match_id) DO UPDATE SET 
                date_played = EXCLUDED.date_played,
                match_week = EXCLUDED.match_week,
                home_team_id = EXCLUDED.home_team_id,
                away_team_id = EXCLUDED.away_team_id,
                home_score = EXCLUDED.home_score,
                away_score = EXCLUDED.away_score
            """,
            matches,
        )

if __name__ == "__main__":
    matches = sb.matches(competition_id=11, season_id=27)
    teams = extract_teams(matches)
    with psycopg.connect("postgresql://xi:xi_dev_password@localhost:5433/starting_xi") as conn:
        insert_teams(conn, teams)
        insert_matches(conn, extract_matches(matches))
