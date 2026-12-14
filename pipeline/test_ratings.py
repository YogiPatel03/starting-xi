import pytest
import ratings

def test_average_rating_returns_mean():
    r = [7.0, 8.0]
    assert ratings.average_rating(r) == 7.5

def test_average_rating_empty_list_raises_error():
    r = []
    with pytest.raises(ValueError, match="Cannot average an empty ratings list"):
        ratings.average_rating(r)