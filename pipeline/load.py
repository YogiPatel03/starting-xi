import pandas as pd
import psycopg
from statsbombpy import sb

def extract_teams(matches: pd.DataFrame) -> list[tuple[int, str]]:
    teams = matches[["home_team_id", "home_team"]]
    teams = teams.drop_duplicates()
    return list(teams.itertuples(index=False, name=None))

def insert_teams(conn: psycopg.Connection, teams: list[tuple[int, str]]) -> None:
    with conn.cursor() as cur:
        cur.executemany("""
            INSERT INTO teams (team_id, team_name) VALUES (%s ,%s) 
            ON CONFLICT (team_id) DO UPDATE SET team_name = EXCLUDED.team_name
            """,
            teams,
        )

if __name__ == "__main__":
    matches = sb.matches(competition_id=11, season_id=27)
    teams = extract_teams(matches)
    with psycopg.connect("postgresql://xi:xi_dev_password@localhost:5433/starting_xi") as conn:
        insert_teams(conn, teams)
