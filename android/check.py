"""Check vehicle and environment settings before building the APK."""
import json
from pathlib import Path

root = Path(__file__).resolve().parent
car = json.loads((root / "config/swift.json").read_text())
yard = json.loads((root / "config/yard.json").read_text())
assert car["max_speed"] > 0 and car["acceleration"] > 0 and car["turn_rate"] > 0
assert yard["half_size"] > 65 and 0 < yard["road_width"] < yard["half_size"]/2
for x, z, height in yard["buildings"]:
    assert height > 0 and max(abs(x)+11, abs(z)+14) < yard["half_size"]
    assert abs(x) > 12 or abs(z-28) > 16
for rgb in [yard["grass"], car["paint"]]:
    assert len(rgb) == 3 and all(0 <= c <= 1 for c in rgb)
