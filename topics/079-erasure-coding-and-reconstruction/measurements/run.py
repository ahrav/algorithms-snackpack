#!/usr/bin/env python3
import hashlib,itertools,json,math,os,platform,statistics,subprocess,sys
from pathlib import Path

root=Path(__file__).resolve().parents[1]
out=Path(sys.argv[1]).resolve()
cpu=min(os.sched_getaffinity(0))
try:
    TIMEOUT=float(os.environ.get('TOPIC_079_PROCESS_TIMEOUT_S',120))
except ValueError:
    TIMEOUT=math.nan
if not 0<TIMEOUT<math.inf:
    raise SystemExit('TOPIC_079_PROCESS_TIMEOUT_S must be a positive finite number of seconds')
out.mkdir(exist_ok=False,parents=True)
def text(captured):
    return (captured or b'').decode(errors='replace')
def command(args):
    """Run one untimed process. A failure or timeout leaves its output in failure.json."""
    try:
        return text(subprocess.check_output(args,cwd=root,stderr=subprocess.STDOUT,timeout=TIMEOUT))
    except (subprocess.CalledProcessError,subprocess.TimeoutExpired) as failed:
        (out/'failure.json').write_text(json.dumps({'args':args,'error':str(failed),'output':text(failed.output)})+'\n')
        raise
flags=['--edition=2024','-C','opt-level=3','-C','target-cpu=native']
files=['src/lib.rs','tests/contracts.rs','benches/portfolio.rs','examples/trace.rs','measurements/run.py','measurements/replay.sh']
manifest={f:hashlib.sha256((root/f).read_bytes()).hexdigest() for f in files}
(out/'source.json').write_text(json.dumps(manifest,indent=2)+'\n')
environment={'hostname':platform.node(),'architecture':platform.machine(),'uname':platform.uname()._asdict(),
             'compiler':command(['rustc','--version','--verbose']),'lscpu':command(['lscpu']),
             'available_cpus':sorted(os.sched_getaffinity(0)),'cpu':cpu,'flags':flags,'process_timeout_s':TIMEOUT}
(out/'environment.json').write_text(json.dumps(environment,indent=2)+'\n')
lib=out/'liberasure_coding_and_reconstruction.rlib'
command(['rustc',*flags,'--crate-name','erasure_coding_and_reconstruction','--crate-type','rlib','src/lib.rs','-o',str(lib)])
for name,path in [('unit','src/lib.rs'),('contracts','tests/contracts.rs')]:
    binary=out/name
    command(['rustc',*flags,'--test',path,'--extern','erasure_coding_and_reconstruction='+str(lib),'-o',str(binary)])
    (out/(name+'.txt')).write_text(command([str(binary)]))
for name,path in [('portfolio','benches/portfolio.rs'),('trace','examples/trace.rs')]:
    command(['rustc',*flags,path,'--extern','erasure_coding_and_reconstruction='+str(lib),'-o',str(out/name)])
(out/'binary.sha256').write_text(hashlib.sha256((out/'portfolio').read_bytes()).hexdigest()+'\n')
(out/'trace.txt').write_text(command([str(out/'trace')]))
(out/'disassembly.txt').write_text(command(['objdump','-d',str(out/'portfolio')]))
log=(out/'attempts.jsonl').open('x')
records=0
rows=[]
def run(mode,phase,k,r,b,shape,block,discard=False):
    """Run one timed process and flush its attempt row before any failure halts the run."""
    global records
    args=['taskset','-c',str(cpu),str(out/'portfolio'),mode,phase,str(k),str(r),str(b),shape]
    status='ok'
    value=0.0
    detail: dict
    try:
        output=text(subprocess.check_output(args,cwd=root,stderr=subprocess.STDOUT,timeout=TIMEOUT))
    except subprocess.CalledProcessError as failed:
        status='failed'
        detail={'returncode':failed.returncode,'output':text(failed.output)}
    except subprocess.TimeoutExpired as expired:
        status='timeout'
        detail={'timeout_s':TIMEOUT,'output':text(expired.output)}
    except OSError as error:
        status='failed'
        detail={'error':str(error)}
    else:
        try:
            value=float(output.strip())
            if not 0<value<math.inf:
                raise ValueError(output)
            detail={'ns':value}
        except ValueError:
            status='malformed'
            detail={'output':output}
    row={'mode':mode,'phase':phase,'k':k,'r':r,'bytes':b,'shape':shape,'block':block,'discard':discard,
         'status':status,'args':args,**detail}
    log.write(json.dumps(row)+'\n')
    log.flush()
    if status!='ok':
        raise SystemExit('attempt '+status+'; retained in attempts.jsonl: '+json.dumps(row))
    records+=1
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
   rows.append(dict(k=k,r=1,bytes=b,shape=shape,phase='xor-single-erasure',medians={'xor':statistics.median(v)},ranges={'xor':[min(v),max(v)]},
                    mad={'xor':statistics.median(abs(x-statistics.median(v)) for x in v)}))
(out/'summary.json').write_text(json.dumps(rows,indent=2)+'\n')
print(json.dumps({'host':platform.node(),'records':records,'selections':len([v for v in rows if 'selection' in v])}))
