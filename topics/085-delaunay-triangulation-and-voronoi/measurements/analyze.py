"""Generate the fixed schedule and reduce only complete, balanced blocks."""
import itertools
import random
import statistics
import sys
from pathlib import Path

ARMS = ['direct','copy','cached','shuffle']
SIZES = {4:1000, 64:40, 512:2}
CELLS = list(itertools.product(['line','cloud','grid'], SIZES))


def schedule():
    rng = random.Random(8521)
    for cycle in range(3):
        cells = CELLS[:]
        rng.shuffle(cells)
        for shape, n in cells:
            order = rng.sample(ARMS,4)
            for shift in range(4):
                for arm in order[shift:] + order[:shift]:
                    yield [shape,str(n),str(4*cycle+shift),arm,str(SIZES[n])]


def faster(x,y):
    ratios = [a/b for a,b in zip(x,y)]
    return statistics.median(ratios) <= 0.90 and sum(r<1 for r in ratios)>=10


def reduce_samples(root):
    rows = [line.split() for line in (root/'samples').read_text().splitlines()]
    assert [r[:5] for r in rows] == list(schedule())
    print('shape n phase direct copy cached shuffle (ns median[IQR]) decision')
    for shape,n in CELLS:
        for phase in ['first','warm']:
            series = {k:[] for k in ARMS}
            for s,size,block,k,count,cold,hot in rows:
                if (s,int(size))==(shape,n):
                    assert int(block)==len(series[k]) and min(int(cold),int(hot))>0
                    series[k].append(int(cold) if phase=='first' else int(hot)/int(count))
            def cell(a):
                assert len(a)==12
                l,mid,h=statistics.quantiles(a, n=4, method='inclusive')
                return f'{mid:.0f}[{h-l:.0f}]'
            x,y = series['direct'],series['copy']
            wins = [k for k in ARMS if k!='copy' and all(
                faster(series[k],series[j]) for j in ARMS if j not in (k,'copy'))]
            decision = wins[0] if wins else 'unresolved'
            if faster(x,y) or faster(y,x):
                decision='control'
            print(shape,n,phase,*(cell(a) for a in series.values()),decision)


if __name__=='__main__':
    reduce_samples(Path(sys.argv[1]))
