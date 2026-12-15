#!/usr/bin/env python3
import hashlib,itertools,json,os,platform,statistics,subprocess,sys
from pathlib import Path

root=Path(__file__).resolve().parents[1]
out=Path(sys.argv[1]).resolve(); out.mkdir(exist_ok=False,parents=True)
cpu=min(os.sched_getaffinity(0))
def command(args):
    return subprocess.check_output(args,cwd=root,text=True,stderr=subprocess.STDOUT,timeout=120)
flags=['--edition=2024','-C','opt-level=3','-C','target-cpu=native']
files=['src/lib.rs','tests/contracts.rs','benches/portfolio.rs','examples/trace.rs','measurements/run.py','measurements/replay.sh']
manifest={f:hashlib.sha256((root/f).read_bytes()).hexdigest() for f in files}
(out/'source.json').write_text(json.dumps(manifest,indent=2)+'\n')
environment={'hostname':platform.node(),'architecture':platform.machine(),'uname':platform.uname()._asdict(),
             'compiler':command(['rustc','--version','--verbose']),'lscpu':command(['lscpu']),
             'available_cpus':sorted(os.sched_getaffinity(0)),'cpu':cpu,'flags':flags}
(out/'environment.json').write_text(json.dumps(environment,indent=2)+'\n')
lib=out/'liberasure_coding_and_reconstruction.rlib'
command(['rustc',*flags,'--crate-name','erasure_coding_and_reconstruction','--crate-type','rlib','src/lib.rs','-o',str(lib)])
for name,path in [('unit','src/lib.rs'),('contracts','tests/contracts.rs')]:
    binary=out/name
    command(['rustc',*flags,'--test',path,'--extern','erasure_coding_and_reconstruction='+str(lib),'-o',str(binary)])
    (out/(name+'.txt')).write_text(command([str(binary)]))
for name,path in [('portfolio','benches/portfolio.rs'),('trace','examples/trace.rs')]:
    command(['rustc',*flags,path,'--extern','erasure_coding_and_reconstruction='+str(lib),'-o',str(out/name)])
(out/'trace.txt').write_text(command([str(out/'trace')]))
(out/'disassembly.txt').write_text(command(['objdump','-d',str(out/'portfolio')]))
attempts=[]; rows=[]
def run(mode,phase,k,r,b,shape,block,discard=False):
    value=float(command(['taskset','-c',str(cpu),str(out/'portfolio'),mode,phase,str(k),str(r),str(b),shape]).strip())
    attempts.append(dict(mode=mode,phase=phase,k=k,r=r,bytes=b,shape=shape,block=block,discard=discard,ns=value))
    return value
for k,r in [(3,2),(6,3)]:
 for b in [64,4096,65536]:
  for shape in ['mixed','zero']:
   for phase in ['warm','first','recover']:
    times={mode:[] for mode in ['bit','table','control']}
    for mode in times:run(mode,phase,k,r,b,shape,-1,True)
    for block,order in enumerate(itertools.permutations(times)):
     for mode in order:times[mode].append(run(mode,phase,k,r,b,shape,block))
    control=[c/a for a,c in zip(times['bit'],times['control'])]
    controlled=.95<=statistics.median(control)<=1.05 and all(.8<=v<=1.25 for v in control)
    fast=min(['bit','table'],key=lambda m:statistics.median(times[m])); other='table' if fast=='bit' else 'bit'
    selected=fast if controlled and all(a/b>1.05 for a,b in zip(times[other],times[fast])) else 'unresolved'
    rows.append(dict(k=k,r=r,bytes=b,shape=shape,phase=phase,selection=selected,control_ok=controlled,
                     medians={m:statistics.median(v) for m,v in times.items()},
                     ranges={m:[min(v),max(v)] for m,v in times.items()},
                     mad={m:statistics.median(abs(x-statistics.median(v)) for x in v) for m,v in times.items()},
                     control_ratios=control))
   run('xor','warm',k,r,b,shape,-1,True)
   v=[run('xor','warm',k,r,b,shape,i) for i in range(6)]
   rows.append(dict(k=k,r=1,bytes=b,shape=shape,phase='xor-single-erasure',medians={'xor':statistics.median(v)},ranges={'xor':[min(v),max(v)]}))
(out/'attempts.json').write_text(json.dumps(attempts)+'\n')
(out/'summary.json').write_text(json.dumps(rows,indent=2)+'\n')
(out/'binary.sha256').write_text(hashlib.sha256((out/'portfolio').read_bytes()).hexdigest()+'\n')
print(json.dumps({'host':platform.node(),'records':len(attempts),'selections':len([v for v in rows if 'selection' in v])}))
