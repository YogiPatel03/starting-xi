import pandas as pd

def extract_teams(matches: pd.DataFrame) -> list[tuple[int, str]]:
    teams = matches[["home_team_id", "home_team"]]
    teams = teams.drop_duplicates()
    return list(teams.itertuples(index=False, name=None))