"""Deterministic binary Huffman coding for two or more positive counts."""
from functools import lru_cache
from heapq import heapify, heappop, heappush
from itertools import combinations, product
from math import log2

def build(weights):
    if len(weights) < 2 or min(weights) < 1:
        raise ValueError("expected at least two positive weights")
    heap = [(w,i,{i:""}) for i,w in enumerate(weights)]
    heapify(heap)
    serial = len(heap)
    while len(heap) > 1:
        a, _, left = heappop(heap)
        b, _, right = heappop(heap)
        heappush(heap, (a+b,serial,{i: bit+word
                 for bit, tree in (("0",left),("1",right))
                 for i,word in tree.items()}))
        serial += 1
    return heap[0][2]

def decode(bits, words):
    reverse = {text:sym for sym,text in words.items()}
    pending, output = "", []
    for bit in bits:
        pending += bit
        if pending in reverse:
            output.append(reverse[pending])
            pending = ""
    if pending:
        raise ValueError("incomplete or invalid code word")
    return output

@lru_cache(maxsize=None)
def optimal(weights):
    """Enumerate every possible pair merge, not just the greedy one."""
    if len(weights) == 1:
        return 0
    return min(weights[i]+weights[j]+optimal(tuple(sorted(
               [weights[i]+weights[j]]+[x for k,x in enumerate(weights) if k not in (i,j)])))
               for i,j in combinations(range(len(weights)),2))

def verify():
    checked = 0
    for n in range(2,6):
        for weights in product(range(1,5),repeat=n):
            words = build(weights)
            assert not any(i!=j and b.startswith(a) for i,a in words.items()
                           for j,b in words.items())
            cost = sum(w*len(words[i]) for i,w in enumerate(weights))
            assert cost == optimal(tuple(sorted(weights)))
            total = sum(weights)
            entropy = -sum(w/total*log2(w/total) for w in weights)
            assert entropy-1e-12 <= cost/total < entropy+1
            message = list(range(n)) + [0,0,n-1]
            assert decode("".join(words[i] for i in message),words) == message
            checked += 1
    assert checked == 1360
    assert build((1,1,1,1)) == {0:"00",1:"01",2:"10",3:"11"}
    try:
        decode("0", build((1,1,1,1)))
    except ValueError:
        pass
    else:
        raise AssertionError("accepted a trailing partial codeword")
    print(f"{checked} frequency vectors; optimum, prefix property, entropy bound and round trip verified")

if __name__ == "__main__":
    verify()
