"""Fixed balanced blocks. One subprocess per label in each block."""
import itertools, json, random, subprocess, sys
from pathlib import Path

CASES = [(2,'trap',4096),(3,'dense',4096),(4,'dense',1024),(6,'dense',64),
         (7,'sparse',256),(16,'dense',64),(64,'dense',4),(128,'dense',2),
         (128,'ties',2),(128,'diagonal',2),(128,'sparse',2),(16,'control',64)]

def order():
    rng=random.Random(94)
    for n,kind,reps in CASES:
        tags=['Hung','Copy'] if kind=='control' else ['Hung','Flow']
        if n<=7:
            tags.append('Enum')
        blocks=list(itertools.permutations(tags))*(3 if len(tags)==2 else 1)
        rng.shuffle(blocks)
        for block,seq in enumerate(blocks):
            for pos,tag in enumerate(seq):
                yield n,kind,reps,block,pos,tag

def main(out):
    def call(n,kind,tag,reps):
        cmd=[str(out/'replay'),str(n),'dense' if kind=='control' else kind,tag,str(reps)]
        return list(map(int,subprocess.check_output(cmd,text=True,timeout=120).split()))
    costs={f'{n}-{k}':call(n,k,'check',r)[0] for n,k,r in CASES}
    (out/'costs.json').write_text(json.dumps(costs))
    with (out/'raw.jsonl').open('x') as log:
        for args in order():
            n,k,r,_,_,tag=args
            try:
                result=call(n,k,tag,r)
                assert len(result)==4 and result[0]==costs[f'{n}-{k}']
            except Exception as exc:
                print(json.dumps([args,str(exc)]),file=log,flush=True)
                raise
            print(json.dumps([args,result]),file=log,flush=True)

if __name__=='__main__':
    main(Path(sys.argv[1]))
