"""Linearizability for small, complete FIFO histories with unique event positions."""
from functools import lru_cache
from itertools import permutations, product

# An operation is (call, return, is_push, value).
# For a pop, value is the observed result (None means empty).
def witness(history):
    n = len(history)
    events = [t for op in history for t in op[:2]]
    if len(set(events)) != 2*n or any(start >= done or (push and x is None)
                                      for start, done, push, x in history):
        raise ValueError("invalid complete history")
    before = [
        sum(1 << j for j, (_, done, _, _) in enumerate(history) if done < start)
        for start, _, _, _ in history
    ]

    @lru_cache(None)
    def search(used, state):
        if used == (1 << n) - 1:
            return ()
        for i, (_, _, push, value) in enumerate(history):
            if used & (1 << i) or before[i] & ~used:
                continue
            if push:
                after = state + (value,)
            elif value == (state[0] if state else None):
                after = state[1:]
            else:
                continue
            suffix = search(used | (1 << i), after)
            if suffix is not None:
                return (i,) + suffix
        return None

    return search(0, ())


def reference(h):
    for order in permutations(range(len(h))):
        if any(h[j][1] < h[i][0] for k, i in enumerate(order) for j in order[k+1:]):
            continue
        state = []
        for i in order:
            _, _, push, x = h[i]
            if push:
                state.append(x)
            elif x != (state.pop(0) if state else None):
                break
        else:
            return True
    return False


if __name__ == "__main__":
    assert witness([(0, 4, True, 9), (1, 2, False, None)]) == (1, 0)
    assert witness([(0, 1, True, 9), (2, 3, False, None)]) is None
    count = 0
    for p in permutations(range(6)):
        if any(p[2*i] > p[2*i+1] for i in range(3)):
            continue
        for ops in product([(True, 1), (True, 2), (False, None), (False, 1), (False, 2)], repeat=3):
            h = [(p[2*i], p[2*i+1], *op) for i, op in enumerate(ops)]
            assert (witness(h) is not None) == reference(h), h
            count += 1
    print(f"{count} complete histories checked against a permutation oracle")
