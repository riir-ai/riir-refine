"""Check Issue 289's paired support gate from a JSON array of source groups.

Each object has a unique group, a positive count (positives), and two
comparisons (incumbent, control). Each comparison maps "1" and "5" to
[baseline misses, rescued spans, lost spans]. Use the same groups and
positive spans throughout. Reject losses before testing the sign of the
nearest-rank fifth percentile. Does not certify labels or promotion.
"""
import json
import sys


def support(rows):
    if not isinstance(rows, list) or not rows:
        raise ValueError("expected a nonempty array")
    n = len(rows)
    seen = set()
    keys = [(arm, k) for arm in ("incumbent", "control") for k in ("1", "5")]
    wins = dict.fromkeys(keys, 0)
    for row in rows:
        group, count = row["group"], row["positives"]
        if not isinstance(group, str) or not group.strip() or group.strip() in seen:
            raise ValueError("missing or repeated group")
        seen.add(group.strip())
        if type(count) is not int or count < 1:
            raise ValueError(f"{group}: invalid support")
        candidate = {}
        for arm, k in keys:
            misses, rescues, losses = row[arm][k]
            if any(type(x) is not int for x in (misses, rescues, losses)):
                raise ValueError(f"{group}: expected integer counts")
            if not 0 <= rescues <= misses <= count or losses != 0:
                raise ValueError(f"{group} {arm}@{k}: invalid counts or lost hit")
            remaining = misses - rescues
            if candidate.setdefault(k, remaining) != remaining:
                raise ValueError(f"{group}@{k}: candidate misses disagree")
            if k == "5" and (misses > row[arm]["1"][0] or remaining > candidate["1"]):
                raise ValueError(f"{group}: misses increased with depth")
            wins[arm, k] += int(rescues > 0)
    # With no losses, only draws containing exclusively ties have zero gain.
    return {f"{arm}@{k}": {"improved": w, "groups": n,
                           "positive_p05": 20 * (n - w) ** n < n ** n}
            for (arm, k), w in wins.items()}


if __name__ == "__main__":
    try:
        result = support(json.load(sys.stdin))
    except (ValueError, TypeError, KeyError) as error:
        sys.exit(f"invalid paired evidence: {error}")
    print(json.dumps(result, indent=2))
    sys.exit(0 if all(v["positive_p05"] for v in result.values()) else 2)
