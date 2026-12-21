"""Run separate correctness, allocation and time processes."""
from analyze import ARMS, CELLS, schedule, reduce_samples
import os
from pathlib import Path
import subprocess
import sys

root = Path(sys.argv[1]).resolve()
assert len(os.sched_getaffinity(0))==1
(root/'affinity').write_text(str(os.sched_getaffinity(0))+'\n')


def run(mode, shape,n, arm,count):
    exe='profile' if mode=='profile' else 'paths'
    cmd=[str(root/exe), mode, shape, str(n), arm, str(count)]
    with (root/'attempts').open('a') as f:
        print(*cmd,file=f)
    result=subprocess.run(cmd, capture_output=True, text=True, timeout=20, check=True)
    return (result.stderr if exe=='profile' else result.stdout).strip()


with (root/'checks').open('w') as checks, (root/'profiles').open('w') as profiles:
    for shape,n in CELLS:
        for arm in ARMS:
            print(shape,n,arm,run('check',shape,n,arm,1), file=checks)
            a,b=[list(map(int,run('profile',shape,n,arm,k).split())) for k in [0,1]]
            assert len(a)==len(b)==2
            print(shape,n,arm,*a,*b,b[0]-a[0],b[1]-a[1],file=profiles)
with (root/'samples').open('w') as f:
    for row in schedule():
        shape,n,block,arm,count=row
        print(*row,run('time',shape,n,arm,count),file=f,flush=True)
reduce_samples(root)
