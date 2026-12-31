"""One fresh process per arm and block. A label only selects code."""
import itertools,json,random,subprocess,sys
from pathlib import Path

CASES=[(3,'dense'),(4,'dense'),(6,'dense'),(8,'dense'),(10,'dense'),
       (6,'nested'),(6,'reversed'),(12,'path'),(12,'triangles'),(12,'badorder'),
       (63,'triangles'),(64,'path'),(64,'badorder'),(64,'dense'),(32,'control')]

def order():
    rng=random.Random(95)
    for n,k in CASES:
        labels=['Seed','Copy'] if k=='control' else ['Empty','Seed']
        if n<=12:
            labels.append('Branch')
        seqs=list(itertools.permutations(labels))*(3 if len(labels)==2 else 1)
        rng.shuffle(seqs)
        for block,seq in enumerate(seqs):
            for pos,tag in enumerate(seq):
                reps=1024 if n<=12 else 128
                if tag=='Branch':
                    reps={3:1024,4:1024,6:256,8:32,10:4,12:64}[n]
                yield [n,k,reps,block,pos,tag]

def main(out):
    def call(n,k,r,tag):
        args=[str(out/'replay'),str(n),k,tag,str(r)]
        return list(map(int,subprocess.check_output(args,text=True,timeout=60).split()))
    expected={f'{n}-{k}':call(n,k,1,'check')[0] for n,k in CASES}
    (out/'expected.json').write_text(json.dumps(expected))
    with (out/'raw.jsonl').open('x') as log:
        for key in order():
            n,k,r,_,_,tag=key
            try:
                value=call(n,k,r,tag)
                assert len(value)==7 and value[0]==expected[f'{n}-{k}']
            except Exception as exc:
                print(json.dumps([key,str(exc)]),file=log,flush=True)
                raise
            print(json.dumps([key,value]),file=log,flush=True)

if __name__=='__main__':
    main(Path(sys.argv[1]))
