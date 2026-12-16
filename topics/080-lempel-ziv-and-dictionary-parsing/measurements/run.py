#!/usr/bin/env python3
"""Frozen six-process paired experiment with independent stream verification."""
import argparse, hashlib, json, os, pathlib, platform, subprocess

def decode(raw, cap):
    result=[]; i=0
    while i<len(raw):
        tag=raw[i];i+=1
        if tag==0:
            assert i<len(raw)
            result.append(raw[i]);i+=1
        else:
            assert tag==1 and i+3<=len(raw)
            distance=raw[i]+256*raw[i+1];length=raw[i+2];i+=3
            assert 1<=distance<=min(64,len(result)) and 3<=length<=32
            seed=result[-distance:]
            result.extend(seed[k%distance] for k in range(length))
        assert len(result)<=cap
    return bytes(result)

def validate(r):
    source=bytes.fromhex(r['input_hex']);encoded=bytes.fromhex(r['encoded_hex'])
    assert len(source)==r['n'] and len(encoded)==r['size']
    assert decode(encoded,len(source))==source
    if len(source)==32:
        costs=[0]*(len(source)+1)
        for i in range(len(source)-1,-1,-1):
            choices=[2+costs[i+1]]
            for d in range(1,min(i,64)+1):
                for l in range(3,min(32,len(source)-i)+1):
                    if all(source[i+k]==source[i-d+k%d] for k in range(l)):
                        choices.append(4+costs[i+l])
            costs[i]=min(choices)
        assert r['size']>=costs[0]
        if r['candidate']=='optimal':assert r['size']==costs[0]

def main():
    p=argparse.ArgumentParser();p.add_argument('--binary',required=True);p.add_argument('--out',required=True)
    a=p.parse_args();out=pathlib.Path(a.out);out.mkdir(parents=True,exist_ok=True)
    cpus=sorted(os.sched_getaffinity(0));cpu=cpus[0]
    meta={'hostname':platform.node(),'architecture':platform.machine(),'uname':platform.uname()._asdict(),'available_cpus':cpus,'selected_cpu':cpu,'compiler':subprocess.check_output(['rustc','-vV'],text=True),'lscpu':subprocess.check_output(['lscpu'],text=True),'flags':'--edition=2024 -C opt-level=3 -C target-cpu=native; default allocator; instrumented search counters','target_features':subprocess.check_output(['rustc','--print','cfg','-C','target-cpu=native'],text=True),'binary_sha256':hashlib.sha256(pathlib.Path(a.binary).read_bytes()).hexdigest(),'runner_sha256':hashlib.sha256(pathlib.Path(__file__).read_bytes()).hexdigest()}
    (out/'environment.json').write_text(json.dumps(meta,indent=2)+'\n')
    names=['greedy','lazy','optimal','chain4']
    orders=[[0,1,2,3],[1,2,3,0],[2,3,0,1],[3,2,1,0],[0,3,2,1],[1,0,3,2]]
    count=0
    with (out/'records.jsonl').open('w') as f:
        for n,reps in [(32,512),(512,64),(4096,8)]:
            for shape in ['random','run','trap','prefix']:
                for operation in ['encode','decode']:
                    for block in range(-1,6):
                        seq=[(names[k],'main') for k in orders[max(block,0)]]
                        if block>=0:seq.insert(0 if block%2==0 else len(seq),('greedy','duplicate'))
                        for position,(name,role) in enumerate(seq):
                            r=json.loads(subprocess.check_output(['taskset','-c',str(cpu),a.binary,name,shape,str(n),operation,str(reps)],text=True))
                            validate(r);r.update(block=block,position=position,role=role,warmup=block<0)
                            f.write(json.dumps(r,separators=(',',':'))+'\n');f.flush();count+=1
    print(json.dumps({'host':platform.node(),'records':count,'out':str(out)}))
if __name__=='__main__':main()
