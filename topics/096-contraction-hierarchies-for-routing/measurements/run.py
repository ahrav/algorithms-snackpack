"""One fresh process per arm and block. A label only selects code."""
import itertools,json,random,subprocess,sys
from pathlib import Path

CASES=[(16,'far'),(144,'near'),(144,'far'),(576,'near'),(576,'far'),
       (576,'ties'),(512,'line'),(48,'hub'),(144,'control')]

def order():
    rng=random.Random(96)
    for n,k in CASES:
        labels=['D','Copy'] if k=='control' else ['D','ID','Sep']
        seqs=list(itertools.permutations(labels))*(3 if len(labels)==2 else 1)
        rng.shuffle(seqs)
        for block,seq in enumerate(seqs):
            for pos,tag in enumerate(seq):
                yield [n,k,256 if n<=48 else 32,block,pos,tag]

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
                assert len(value)==9 and value[0]==expected[f'{n}-{k}']
            except Exception as exc:
                print(json.dumps([key,str(exc)]),file=log,flush=True)
                raise
            print(json.dumps([key,value]),file=log,flush=True)

if __name__=='__main__':
    main(Path(sys.argv[1]))
