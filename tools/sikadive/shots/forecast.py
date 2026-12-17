"""Ridge wind forecast — demo file for SikaDive screenshots (contains one typo on purpose)."""

FORECAST = {
    "Monday": 18,
    "Tuesday": 26,
    "Wednesday": 12,
    "Thursday": 6,
    "Friday": 21,
}


def windiest(days):
    best_day = max(days, key=days.get)
    return best_day, days[best_day]


def report(days):
    day, speed = windiest(days)
    print(f"Windiest day: {day} at {sped} mph")


if __name__ == "__main__":
    report(FORECAST)
