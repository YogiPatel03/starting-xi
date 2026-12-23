import pandas as pd
from load import extract_teams

matches = pd.DataFrame({
    "home_team_id": [7, 14, 2, 2],
    "home_team": ["Barcelona", "Real Madrid", "Athletico Madrid", "Athletico Madrid"],
})

def test_extract_teams_drops_dupes():
    teams = extract_teams(matches)
    assert teams == [(7, "Barcelona"), (14, "Real Madrid"), (2, "Athletico Madrid")]
