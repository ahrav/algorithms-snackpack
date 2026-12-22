"""Run separate correctness, allocation and time processes."""
import os
import subprocess
import sys
from pathlib import Path

from analyze import ARMS, CELLS, integers, reduce_samples, schedule

LIMIT = 20  # seconds per child, declared in BENCHMARK.md


def run(root, attempts, mode, shape,n, arm,count, least):
    """Return a child's integers, each at or above its bound in least. Log the command first, then any failure."""
    exe='profile' if mode=='profile' else 'paths'
    cmd=[str(root/exe), mode, shape, str(n), arm, str(count)]
    print(*cmd,file=attempts,flush=True)
    try:
        result=subprocess.run(cmd, capture_output=True, text=True, errors='replace', timeout=LIMIT, check=True)
        output=result.stderr if exe=='profile' else result.stdout
        # Splitting on one space refuses values spread over several lines.
        values=integers(output.strip().split(' '),least)
        if values is None:
            raise ValueError(f'refused output {output!a}, expected {len(least)} integers of at least {least}')
        if mode=='check' and (values[0],values[2])!=(n*(n+1),2*n+2):
            raise ValueError(f'refused output {output!a}, expected {n*(n+1)} tests and {2*n+2} faces')
        return values
    except (OSError, subprocess.SubprocessError, ValueError) as error:
        reason=f'failed: {error}'
        for stream in ['stdout','stderr']:
            if getattr(error,stream,None):
                reason+=f' {stream} {getattr(error,stream)!a}'
        print(reason,file=attempts,flush=True)
        sys.exit(f'{reason}\nkept in {root/"attempts"}: {" ".join(cmd)}')


def main():
    if len(sys.argv)!=2:
        sys.exit('usage: run.py OUTPUT_DIRECTORY')
    root=Path(sys.argv[1]).resolve()
    cpus=os.sched_getaffinity(0)
    if len(cpus)!=1:
        sys.exit(f'run.py needs exactly one allowed CPU and has {len(cpus)}; start it with taskset -c CPU')
    # Check every name first, so a refused run changes no file.
    earlier=[name for name in ['attempts','checks','profiles','samples','affinity'] if os.path.lexists(root/name)]
    if earlier:
        sys.exit(f'{root} holds earlier results: {" ".join(earlier)}')
    with (root/'attempts').open('x') as attempts, (root/'checks').open('x') as checks, \
            (root/'profiles').open('x') as profiles, (root/'samples').open('x') as samples:
        (root/'affinity').write_text(str(cpus)+'\n')
        for shape,n in CELLS:
            for arm in ARMS:
                print(shape,n,arm,*run(root,attempts,'check',shape,n,arm,1,[1,1,1]), file=checks,flush=True)
                a=run(root,attempts,'profile',shape,n,arm,0,[0,0])
                b=run(root,attempts,'profile',shape,n,arm,1,a)
                print(shape,n,arm,*a,*b,b[0]-a[0],b[1]-a[1],file=profiles,flush=True)
        for row in schedule():
            shape,n,_,arm,count=row
            print(*row,*run(root,attempts,'time',shape,n,arm,count,[1,1]),file=samples,flush=True)
    reduce_samples(root)


if __name__=='__main__':
    main()
