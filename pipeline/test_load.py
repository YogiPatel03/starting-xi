import pandas as pd
import load as l

teams_matches = pd.DataFrame({
    "home_team_id": [7, 14, 2, 2],
    "home_team": ["Barcelona", "Real Madrid", "Athletico Madrid", "Athletico Madrid"],
})

matches = pd.DataFrame({
    "match_id": [3],
    "match_date": ["2016-07-12"],
    "match_week": [14],
    "home_team_id": [8],
    "away_team_id": [4],
    "home_score": [2],
    "away_score": [1],
    "stadium": "Bernabeu"

})

def test_extract_teams_drops_dupes():
    teams = l.extract_teams(teams_matches)
    assert teams == [(7, "Barcelona"), (14, "Real Madrid"), (2, "Athletico Madrid")]

def test_extract_matches():
    m = l.extract_matches(matches)
    assert m == [(3, "2016-07-12", 14, 8, 4, 2, 1)]
