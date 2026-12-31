"""Descriptive paired decisions. Reject broken or incomplete schedules."""
import sys, json, itertools
from pathlib import Path
from statistics import median
from run import order, CASES

def decide(xs):
    for tag,x in xs.items():
        if all(median([a/b for a,b in zip(x,y)])<=.95 and
               sum(a<b for a,b in zip(x,y))>=5 for t,y in xs.items() if t!=tag):
            return tag
    return 'open'

def reduce(root):
    raw=list(map(json.loads,(root/'raw.jsonl').read_text().splitlines()))
    assert [k for k,v in raw]==list(order())
    expected=json.loads((root/'expected.json').read_text())
    for n,kind in CASES:
        name=f'{n}-{kind}'
        rows=[(k,v) for k,v in raw if k[:2]==[n,kind]]
        tags=sorted(set(k[-1] for k,v in rows))
        assert len(rows)==6*len(tags)
        work={}
        for tag in tags:
            group=[(k,v) for k,v in rows if k[-1]==tag]
            assert [k[3] for k,v in group]==list(range(6))
            assert sorted(k[4] for k,v in group)==sorted(list(range(len(tags)))*(6//len(tags)))
            assert len({tuple(v[:5]) for k,v in group})==1
            assert all(len(v)==7 and v[0]==expected[name]==(n//3 if kind=='triangles' else n//2)
                       and v[-1]>0 and v[-2]>0 for k,v in group)
            work[tag]=group[0][1][1:5]
        if kind=='control':
            assert work['Seed']==work['Copy']
        for mode in ['first','warm']:
            times={t:[v[5] if mode=='first' else v[6]/k[2] for k,v in rows if k[-1]==t] for t in tags}
            ns={t:[round(f(values),3) for f in (min,median,max)] for t,values in times.items()}
            yield dict(case=name,mode=mode,ns=ns,work=work,winner=decide(times))
if __name__=='__main__':
    print(json.dumps(list(reduce(Path(sys.argv[1]))),indent=2))
