"""Fixed process schedule. Run after BENCHMARK.md and source identities are frozen."""
import argparse,hashlib,itertools,json,os,platform,random,subprocess,time
from pathlib import Path
from oracle import decode,workload

p=argparse.ArgumentParser();p.add_argument('--binary',required=True);p.add_argument('--out',required=True)
a=p.parse_args();out=Path(a.out);out.mkdir(parents=True,exist_ok=False)
binary=str(Path(a.binary).resolve())
candidates=['raw','raw-aa','packed','huffman','range','rans']
random.Random(81).shuffle(candidates)
orders=[candidates[i:]+candidates[:i] for i in range(6)]
orders += [list(reversed(v)) for v in orders]
cpu=min(os.sched_getaffinity(0)) if hasattr(os,'sched_getaffinity') else None
prefix=['taskset','-c',str(cpu)] if cpu is not None else []
environment={'hostname':platform.node(),'uname':list(platform.uname()),'affinity':cpu,
             'available_cpus':sorted(os.sched_getaffinity(0)) if cpu is not None else None,
             'compiler':subprocess.check_output(['rustc','-Vv'],text=True),
             'cpuinfo':Path('/proc/cpuinfo').read_text() if Path('/proc/cpuinfo').exists() else '',
             'binary_sha256':hashlib.sha256(Path(binary).read_bytes()).hexdigest(),
             'orders':orders,'started':time.time(),'flags':'-O -C target-cpu=native --edition=2024'}
(out/'environment.json').write_text(json.dumps(environment,indent=2))
frames={};checks=0
with (out/'samples.jsonl').open('w') as log:
    for n,kind,policy,phase in itertools.product([16,256,4096],['uniform','skew','shift','single'],['current','stale'],['encode','decode']):
        expected=workload(n,kind);reps={16:512,256:64,4096:8}[n]
        for trial,order in [(-2,orders[0]),(-1,orders[-1])]+list(enumerate(orders)):
            for position,candidate in enumerate(order):
                cmd=prefix+[binary,str(n),kind,policy,candidate,phase,str(reps)]
                start=time.time()
                process=subprocess.run(cmd,capture_output=True,text=True,timeout=30)
                record={'n':n,'kind':kind,'policy':policy,'phase':phase,'trial':trial,
                        'position':position,'candidate':candidate,'wall_seconds':time.time()-start,
                        'returncode':process.returncode,'stderr':process.stderr}
                if process.returncode:
                    record['stdout']=process.stdout;log.write(json.dumps(record)+'\n');log.flush()
                    raise RuntimeError(record)
                value=json.loads(process.stdout);frame=bytes.fromhex(value.pop('frame'))
                identity=hashlib.sha256(frame).hexdigest();key=f'{n}/{kind}/{policy}/{candidate}'
                if key in frames:assert frames[key]==frame.hex()
                else:
                    assert decode(frame)==expected
                    frames[key]=frame.hex();checks+=1
                record.update(value);record['frame_sha256']=identity
                log.write(json.dumps(record)+'\n');log.flush()
(out/'frames.json').write_text(json.dumps(frames,sort_keys=True))
(out/'done.json').write_text(json.dumps({'unique_frames_checked':checks,'processes':4032,'measured':3456,'warmup':576,'finished':time.time()}))
print(json.dumps({'out':str(out),'frames_checked':checks,'processes':4032}))
