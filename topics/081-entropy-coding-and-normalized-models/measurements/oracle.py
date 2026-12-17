"""Independent Python decoders and small exact cost checks. Standard library only."""
from fractions import Fraction
from itertools import product
import heapq

def workload(n, kind):
    state=0x81c0ffee
    result=[]
    mask=(1<<64)-1
    for i in range(n):
        state=(state^(state<<13))&mask
        state=(state^(state>>7))&mask
        state=(state^(state<<17))&mask
        v=state&255
        result.append(0 if kind=='single' else
                      (0 if v<240 else 1+v%3) if kind=='skew' else
                      (0 if i<n//2 else 3) if kind=='shift' else v%4)
    return bytes(result)

def prefixes(freq):
    # A heap of explicit subtrees is independent of the Rust mask-depth builder.
    heap=[(weight,symbol,symbol) for symbol,weight in enumerate(freq)]
    heapq.heapify(heap)
    while len(heap)>1:
        a=heapq.heappop(heap);b=heapq.heappop(heap)
        heapq.heappush(heap,(a[0]+b[0],min(a[1],b[1]),(a[2],b[2])))
    lengths=[0]*4
    def visit(node,depth):
        if isinstance(node,int): lengths[node]=depth
        else:
            visit(node[0],depth+1);visit(node[1],depth+1)
    visit(heap[0][2],0)
    optimum=min(sum(w*l for w,l in zip(freq,lens))
                for lens in product(range(1,4),repeat=4)
                if sum(Fraction(1,2**l) for l in lens)==1)
    assert sum(w*l for w,l in zip(freq,lengths))==optimum
    code=0;previous=0;lookup={}
    for s in sorted(range(4),key=lambda s:(lengths[s],s)):
        code <<= lengths[s]-previous
        lookup[f'{code:0{lengths[s]}b}']=s
        previous=lengths[s];code+=1
    return lookup

def decode(frame):
    tag=frame[0];n=int.from_bytes(frame[1:5],'little')
    assert n<=1<<20
    if tag==0:
        assert len(frame)==n+5
        return frame[5:]
    if tag==4:
        bits=''.join(f'{b:08b}' for b in frame[5:])
        assert len(frame)==5+(2*n+7)//8
        assert set(bits[n*2:])<={'0'}
        return bytes(int(bits[i:i+2],2) for i in range(0,2*n,2))
    freq=[int.from_bytes(frame[i:i+2],'little') for i in range(5,13,2)]
    assert min(freq)>0 and sum(freq)==256
    cumul=[sum(freq[:s]) for s in range(5)]
    bitlen=int.from_bytes(frame[13:17],'little')
    packed=''.join(f'{b:08b}' for b in frame[17:])
    assert len(frame)==17+(bitlen+7)//8
    assert set(packed[bitlen:])<={'0'}
    bits=packed[:bitlen]
    if tag==1:
        lookup=prefixes(freq);out=[];prefix=''
        for bit in bits:
            prefix+=bit
            if prefix in lookup:out.append(lookup[prefix]);prefix=''
        assert not prefix and len(out)==n
        return bytes(out)
    if tag==3:
        data=frame[17:];x=int.from_bytes(data[:4],'little');position=4;out=[]
        assert (1<<23)<=x<(1<<31)
        for _ in range(n):
            quotient,slot=divmod(x,256)
            s=next(s for s in range(4) if cumul[s]<=slot<cumul[s+1])
            out.append(s);x=quotient*freq[s]+slot-cumul[s]
            while x<(1<<23):x=x*256+data[position];position+=1
        assert x==1<<23 and position==len(data)
        return bytes(out)
    assert tag==2
    # Fractional state provides an independent representation of the integer interval.
    low=0;high=(1<<32)-1;code=int(bits[:32],2);position=32;out=[]
    for _ in range(n):
        width=high+1-low
        bounds=[low+width*c//256 for c in cumul]
        s=next(s for s in range(4) if bounds[s]<=code<bounds[s+1])
        out.append(s);low,high=bounds[s],bounds[s+1]-1
        while True:
            if high<1<<31:offset=0
            elif low>=1<<31:offset=1<<31
            elif low>=1<<30 and high<3*(1<<30):offset=1<<30
            else:break
            low=(low-offset)*2;high=(high-offset)*2+1
            code=(code-offset)*2+int(bits[position]);position+=1
    assert len(bits)-position==2 and bits[position:]=='00'
    return bytes(out)

if __name__=='__main__':
    import sys
    checked=0
    for line in sys.stdin:
        source,frame=line.rstrip('\n').split(' ')
        assert decode(bytes.fromhex(frame))==bytes.fromhex(source)
        checked+=1
    assert checked==13650,checked
    print(f'independent vectors passed: {checked}')
