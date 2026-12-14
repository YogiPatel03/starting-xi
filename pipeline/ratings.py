def average_rating(ratings: list[float]) -> float:
    if not ratings:
        raise ValueError("Cannot average an empty ratings list")
    total = sum(ratings)
    return total/len(ratings)