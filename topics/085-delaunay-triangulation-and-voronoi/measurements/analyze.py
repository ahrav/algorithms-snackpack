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


def integers(fields, least):
    """Return one integer per bound in least, or None unless every field is a decimal integer at or above its bound."""
    if len(fields)==len(least) and all(f.isascii() and f.isdigit() for f in fields):
        values = [int(f) for f in fields]
        if all(v>=low for v,low in zip(values,least)):
            return values
    return None


def faster(x,y):
    if len(x)!=12 or len(y)!=12:
        raise ValueError(f'paired series have {len(x)} and {len(y)} entries, expected 12 each')
    ratios = [a/b for a,b in zip(x,y)]
    return statistics.median(ratios) <= 0.90 and sum(r<1 for r in ratios)>=10


def read_samples(root):
    """Return the rows of a complete run. Raise ValueError at the first row that is missing, extra or malformed."""
    rows = [line.split() for line in (root/'samples').read_text().splitlines()]
    pairs = itertools.zip_longest(rows, schedule(), fillvalue=[])
    for number,(row,expected) in enumerate(pairs, 1):
        if row[:5]!=expected or integers(row[5:],[1,1]) is None:
            raise ValueError(f'samples row {number} is {row}, expected {expected} and two positive integers')
    return rows


def reduce_samples(root):
    rows = read_samples(root)
    print('shape n phase direct copy cached shuffle (ns median[IQR]) decision')
    for shape,n in CELLS:
        for phase in ['first','warm']:
            series = {k:[] for k in ARMS}
            for s,size,block,k,count,cold,hot in rows:
                if (s,int(size))==(shape,n):
                    series[k].append(int(cold) if phase=='first' else int(hot)/int(count))
            def cell(a):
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
    if len(sys.argv)!=2:
        sys.exit('usage: analyze.py OUTPUT_DIRECTORY')
    reduce_samples(Path(sys.argv[1]))
