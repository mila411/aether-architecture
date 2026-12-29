# The second crossing

[Harp](README.md) · [Wells](WELLS.md) · [Rust](../../research/aether-harp/examples/harp_window.rs) · [All classifications](window.csv) · [Independent device calculation](accelerated.csv)

Can two contacts that begin with the pair confined on the left end with it confined on the right, **without** a later encounter to withdraw energy? In every one of the 210,881 trials the answer was no when the first contact left the pair below the barrier. In 10,191 other trials, the second encounter made a right mark by *reducing* a supercritical energy. This distinction prompted an [existence test for rest](REST.md).

## Reduce the cost without discarding the reaction

Start again at $n=32$ with a disconnected strip. Until the first engagement this gives the incoming relative velocity in the coupled experiment. On the narrow road the light is gone before the first engagement. The reference calculation gives a list of [112 incident speeds](seed.csv), seven ticks by eight sites in each of two windows. Keep sites 28 to 35 of the strip, zero based. The windows start at ticks 392 and 648. The maximum absolute reference speed at all other sites and times through section 768 is below 0.118479.

A skin reaction at one site places $-j$ in **each** relative characteristic. Keep both perturbations on top of the reference motion. Apply the same implicit solve as on the full road. Stream the perturbations in opposite directions. An impulse leaving this rectangle cannot turn around inside it. A complete return to the strip needs more than 448 ticks. In the 249 intervening steps each pair keeps moving according to its own nonlinear spring. No choice of a second hit enters the full model.

These rectangles are a hypothesis to check. At any later point the two characteristic lines can carry at most two reactions from any one earlier tick. Thus the omitted part of the strip remains inactive if

$$
\max_{\rm outside}|u^0| + 2 \sum_t\max_i |j_{ti}| < y .
$$

A first activation outside would contradict that bound, since all its earlier reactions would have been inside. These are binary64 consistency checks on a sufficient condition derived in exact arithmetic. Only the [five boxes](REST.md) have independent integer enclosures. The largest second term was below 0.001056, leaving more than 0.0054 below yield. This reduction would need a new support check for a different aperture or gain. We use it only for the stated time cut. The [path check](CONE.md) traces the underlying characteristics.

## What the map says

Use $g=\mu=1$, $\omega=f/64$, $d=w/(8000\omega)$, with $16\le f\le1024$ and $16\le w\le224$. Every row stores the two letters for each increasing $w$ in `states`. Read them immediately after each seven-step window. `L` and `R` indicate confinement below the barrier at the central left pair. `O` leaves both wells accessible. It makes no prediction of the actual crossing date.

| First and second | Number | Interpretation |
|---|---:|---|
| LL | 88,404 | Confined on the left at both cuts |
| LO | 42,198 | The second contact opens a possible crossing |
| LR | 0 | No direct transfer between confined states at these cuts |
| OO | 59,758 | Neither cut shows confinement |
| OL | 10,330 | The later interaction closes the return to the left |
| OR | 10,191 | The later interaction confines the pair on the right |

No preparation showed an R at the first cut. The narrowest observed energy margin from the barrier divided by $B$ was about $6.32\times10^{-6}$. The smallest $H_2/B$ on the right was $2.75443\times10^{-6}$ at $(f,w)=(30,42)$. The absence of LR is a finite scan result. Crossing can still require two payments and a third contact to make the mark.

At every fourth index through 224, [overlap.csv](overlap.csv) gives the 2,809 cases of the [original whole-road scan](well_map.csv). The original times 13 and 21 (sections 416 and 672) come a little later in free motion. All well labels agree. The largest absolute difference of the reported energy ratios is below $4.83\times10^{-9}$, including rounding to eleven significant figures in the original table.

## Try a different coordinate system

An optional Colab calculation worked in $x=q/d$, $p_*=p/(\omega d)$, $\tau=h\omega$, $\beta=ha$, $s=\omega d$. Its unknown is $m=v/s$. Write $x'=x+\tau m$. For $\mu=1$ the equation to solve is

$$
(2+\beta^2)m-2p_*-\beta u/s+
\frac{\tau}{8}(x+x')(x^2+x'^2-2)=0 .
$$

Then $p_*'=2m-p_*$, $j=\beta s m$, $H/B=4p_*^2+(x^2-1)^2$. Use seven Newton corrections in parallel over each block of frequencies, widths and sites. There is no call to the Rust root finder. The only material data supplied to the GPU are the 112 previously recorded velocities. The [CPU and device](GPU.md) use the same aperture, pressure record and reduction assumption. Agreement tests the different numerical paths.

All 421,762 endpoint labels and 1,008 minimizing width indices agree. At $f=16$ both calculations find no right capture and report $w=0$, minimum $-1$. The largest absolute difference in the per-frequency right minima is below $8.41\times10^{-11}$. The [block checks](blocks.csv) bound the observed velocity equation residual by $3.56\times10^{-15}$ and the relative change between the start and end of the 249 free steps by $1.54\times10^{-14}$, normalized by $1+H_1/B$. The device run took 7.127 seconds in a temporary Tesla T4 session with PyTorch 2.14.1+cu130. Runtime figures from different hosts and algorithms are not benchmarks.

## Optional device cell

Run the Rust experiment from the [check guide](CHECKS.md) to reproduce the primary result. To repeat the accelerator cross-check, copy `seed.csv` to a fresh notebook directory with double precision CUDA operations available. The cell writes `accelerated.csv` and `blocks.csv`. The CPU archive checker reads both without a device.

~~~python
from pathlib import Path
raw = Path('seed.csv').read_text()
# Optional independent Colab notebook cell. The Rust program does not import it.
import csv, io, time, math
import torch

start=time.monotonic()
assert torch.cuda.is_available()
torch.set_default_dtype(torch.float64)
torch.set_num_threads(1)
seed=list(csv.DictReader(io.StringIO(raw)))
assert [(int(x["tick"]),int(x["site"])) for x in seed]==[(s+t,i) for s in [392,648] for t in range(7) for i in range(28,36)]
drive=torch.tensor([float(r['u']) for r in seed],device='cuda').view(2,7,8)
def batch(lo,hi):
    # f/64 is omega. w/8000 is omega*d. Use coordinates q/d, p/(omega*d).
    h=1/32
    tau=torch.arange(lo,hi,device='cuda',dtype=torch.float64)[:,None,None]*(h/64)
    scale=torch.arange(16,225,device='cuda',dtype=torch.float64)[None,:,None]/8000
    x=torch.full((hi-lo,209,8),-1.,device='cuda')
    p=torch.zeros_like(x)
    err=torch.zeros_like(x)
    drift=torch.zeros_like(x)
    bound=torch.zeros_like(x[:,:,0])
    out=[]
    for b in range(2):
        right=torch.zeros_like(x)
        left=torch.zeros_like(x)
        for t in range(7 if b else 256):
            if t<7:
                u=drive[b,t]+right+left
                ha=h*(1-0.125/u.abs()).clamp(min=0)
                den=2+ha*ha
                rhs=2*p+ha*u/scale
            else:
                den=2
                rhs=2*p
            m=rhs/den
            for j in range(7):
                y=x+tau*m
                z=y*y+x*x-2
                r=(den*m-rhs)+(tau/8)*(x+y)*z
                slope=den+(tau*tau/8)*(z+2*y*(x+y))
                m=m-r/slope
            y=x+tau*m
            err=torch.maximum(err,((den*m-rhs)+(tau/8)*(x+y)*(y*y+x*x-2)).abs())
            x,p=y,2*m-p
            if t<7:
                j=ha*scale*m
                bound=bound+2*j.abs().amax(dim=2)
                right=(right-j).roll(1,2)
                left=(left-j).roll(-1,2)
                right[:,:,0]=0
                left[:,:,-1]=0
            if t==6:
                E=4*p*p+(x*x-1)**2
                out.append((x[:,:,3].clone(),E[:,:,3].clone()))
        if b==0:
            drift=(4*p*p+(x*x-1)**2-E).abs()/(1+E)
    audit=torch.stack([err.amax(),drift.amax(),bound.amax()]).tolist()
    assert audit[0]<1e-11 and audit[1]<1e-10 and audit[2]<0.0065
    rows=[]
    (a,A),(b,B)=out
    for f,xa,ea,xb,eb,g in zip(range(lo,hi),a.tolist(),A.tolist(),b.tolist(),B.tolist(),bound.amax(dim=1).tolist()):
        def side(x,e):
            assert math.isfinite(e) and abs(e-1)>1e-10
            return 'O' if e>1 else ('L' if x<0 else 'R')
        letters=''.join(side(x,e)+side(y,z) for x,e,y,z in zip(xa,ea,xb,eb))
        minimum,w=min(((e,w) for w,(x,e) in enumerate(zip(xb,eb),16) if side(x,e)=='R'),default=(-1.,0))
        margin=min(abs(e-1) for e in ea+eb)
        rows.append(f'{f},{w},{minimum:.16e},{max(eb):.16e},{g:.16e},{margin:.16e},{letters}\n')
    return rows,audit
rows=['f,w,minimum,peak,bound,margin,states\n']
checks=['start,stop,root,coast,bound\n']
for lo in range(16,1025,256):
    hi=min(1025,lo+256)
    lines,audit=batch(lo,hi)
    rows.extend(lines)
    checks.append(f'{lo},{hi},'+','.join(f'{v:.16e}' for v in audit)+'\n')
    print('block complete',lo,hi,flush=True)
    assert time.monotonic()-start<215
Path('accelerated.csv').write_text(''.join(rows))
Path('blocks.csv').write_text(''.join(checks))
stats={'gpu':torch.cuda.get_device_name(),'torch':str(torch.__version__),'cells':(len(rows)-1)*209,'elapsed':round(time.monotonic()-start,3)}
print(stats)
~~~
