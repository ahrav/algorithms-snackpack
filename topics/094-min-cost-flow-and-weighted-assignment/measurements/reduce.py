"""Summarize process samples. A control split blocks a timing recommendation."""
import json, statistics, sys
from pathlib import Path
from run import order

def reduce(out):
    costs=json.loads((out/'costs.json').read_text())
    rows=[json.loads(line) for line in (out/'raw.jsonl').read_text().splitlines()]
    assert [tuple(k) for k,_ in rows]==list(order())
    samples={}
    scans={}
    for (n,k,r,b,_,t),(cost,steps,first,warm) in rows:
        name=f'{n}-{k}'
        assert cost==costs[name] and scans.setdefault((name,t),steps)==steps
        for mode,time in [('first',first),('warm',warm/r)]:
            a=samples.setdefault((name,mode),{}).setdefault(t,[])
            assert b==len(a) and time>0
            a.append(time)
    result=[]
    for (name,mode),g in samples.items():
        assert all(len(v)==6 for v in g.values())
        wins=[t for t,a in g.items() if all(
            sum(x*1.05<=y for x,y in zip(a,b))>=5 for u,b in g.items() if t!=u)]
        result.append(dict(case=name,mode=mode,winner=wins[0] if wins else 'unresolved',
            ns={t:[statistics.median(a),min(a),max(a)] for t,a in g.items()},
            scans={t:scans[name,t] for t in g}))
    for row in result:
        if row['case'].endswith('control') and row['winner']!='unresolved':
            for item in result:
                if item['mode']==row['mode'] and item!=row:
                    item['winner']='unresolved'
    return result
if __name__=='__main__':
    print(json.dumps(reduce(Path(sys.argv[1])),indent=2))
