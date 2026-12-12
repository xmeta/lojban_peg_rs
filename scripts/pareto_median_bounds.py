"""Distribution-free simultaneous median intervals for a future block experiment.

Independent, identically distributed *block* observations and a fixed family
are prerequisites, not established by this function. Six within-block
permutations or ten within-process batch samples are not independent blocks.
No result from this module alone authorizes admission.
"""
from fractions import Fraction
from math import comb, isfinite, exp, log
from statistics import median, mean


def median_order_index(block_count, family_size, alpha=Fraction(1, 20)):
    if type(block_count) is not int or block_count < 1:
        raise ValueError("positive independent block count required")
    if type(family_size) is not int or family_size < 1:
        raise ValueError("positive pre-registered family size required")
    if not isinstance(alpha, Fraction) or not 0 < alpha < 1:
        raise ValueError("alpha must be an exact Fraction in (0,1)")
    budget = alpha / family_size
    tail = 0
    best = None
    for k in range(1, (block_count + 1) // 2 + 1):
        tail += comb(block_count, k - 1)
        if Fraction(2 * tail, 2**block_count) <= budget:
            best = k
        else:
            break
    return best


def simultaneous_median_bounds(family, expected_family, alpha=Fraction(1, 20)):
    """Return simultaneous intervals or None when independent blocks are insufficient.

    Each value list must contain exactly one paired ratio for each of the
    same independently repeated, pre-registered blocks, in block order.
    The caller must validate provenance, independence assumptions, workload
    semantics, the fixed sample plan, and absence of selective stopping.
    """
    keys = tuple(expected_family)
    if not keys or len(set(keys)) != len(keys) or set(family) != set(keys):
        raise ValueError("missing, extra or duplicate pre-registered comparison")
    lengths = {len(family[k]) for k in keys}
    if len(lengths) != 1:
        raise ValueError("unbalanced independent block counts")
    n = next(iter(lengths))
    for key in keys:
        if any(type(x) not in (int, float) or not isfinite(x) or x <= 0 for x in family[key]):
            raise ValueError("invalid paired ratio")
    k = median_order_index(n, len(keys), alpha)
    if k is None:
        return None
    out = {}
    for key in keys:
        values = sorted(family[key])
        out[key] = [values[k - 1], median(values), values[n - k]]
    return out


def aggregate(bounds):
    """Monotone propagation for equal-case geometric means and max guards."""
    if not bounds:
        raise ValueError("empty bounds")
    for v in bounds:
        if (len(v) != 3 or any(type(x) not in (int, float) or not isfinite(x) or x <= 0 for x in v)
                or not v[0] <= v[1] <= v[2]):
            raise ValueError("invalid bounds")
    return {"geometric_mean": [exp(mean(log(v[i]) for v in bounds)) for i in range(3)],
            "worst_case": [max(v[i] for v in bounds) for i in range(3)]}
