# A second calculation on the old road

[Harp](README.md) · [Frozen input and proof](FROZEN.md) · [Every 256th frequency](device.csv) · [Sixteen minima](minima.csv)

One can ask whether the small residual is a rounding artifact of a particular way to add up motion. In the first half turn the [Rust calculation](frozen.csv) gives $0.000409929436075911$ locally and an analytical zero after pooling. The device calculation gives $0.000409929436075872$ and $-1.56\times10^{-17}$. Keep the latter as an indication of cancellation error. A negative kinetic energy has no physical interpretation here.

## Independent contraction

Use the original 226 entries of [Coil's pressure history](../coil/pixels.csv) directly. Stack all 30 illuminated instants into a matrix $A$ with one column per site. Let $B$ be the same matrix with the second pulse zeroed. Replace either matrix by its row sums for the pooled experiment. With $T$ the list of measured ticks, form

$$
S(A,\theta)=\sum_{ij}(AA^\mathsf{T})_{ij}\cos((T_i-T_j)\theta).
$$

This is the squared norm of the complex Fourier sum. The factor $\cos^2(\theta/2)$ and the mass cancel in $S(A,\theta)/S(B,\theta)$. Evaluate all pairs, including the large time differences between impressions. This method uses no reflection identity, odd projection or trigonometric recurrence. The Rust dense scan does use them. Both methods use the same midpoint oscillator and the same old pressure field. Neither has any feedback on that field.

The grid includes $2^{20}+1$ points. Each of the 16 half-open bands contains 65,536 points. The last endpoint participates in the comparison at the coarser spacing. The first minimum index in each band agreed with [dense.csv](dense.csv), with a largest absolute difference of $2.72\times10^{-15}$ or less in the value. Against the analytical columns of [frozen.csv](frozen.csv) at all 4,097 common samples the largest absolute discrepancies were $2.94\times10^{-14}$ or less for the strip and $2.89\times10^{-14}$ or less for pooling. The direct Rust stepper differed from those analytical columns by at most $4.16\times10^{-14}$. We compared the saved samples and minima across machines. Two full evaluations on the same device matched exactly in memory. These counts do not assert bitwise agreement across platforms.

## Optional reproduction

The reference measurements run in Rust with the standard library on one CPU. The second calculation ran separately on a Colab Tesla T4 with the preinstalled PyTorch 2.14.1+cu130 in binary64. It is optional. No GPU, Python package, network access or notebook is needed to run Harp or check the archive.

In a fresh directory with the input file copied as `pixels.csv`, the following is the complete device calculation. It prints no account data. The recorded elapsed time of 2.6026 seconds includes both contractions and writing the two small tables. This is a provenance observation, not a speed comparison.

~~~python
from pathlib import Path
raw = Path('pixels.csv').read_text()
import csv, io, math, time, json
import torch

assert torch.cuda.is_available()
torch.set_num_threads(1)
torch.set_default_dtype(torch.float64)
def sweep(table):
    tick = sorted({int(row["tick"]) for row in table})
    assert len(tick) == 30
    amp = torch.zeros((30,128))
    for row in table:
        amp[tick.index(int(row["tick"])), int(row["site"])] = float(row["impulse"])
    assert amp.count_nonzero() == 226
    amp = amp.cuda()
    t = torch.tensor(tick, device='cuda')
    dt = (t[:,None]-t[None,:]).view(1,-1)
    mask = (t < 1000).to(amp.dtype)
    single = amp * mask[:,None]
    pairs = torch.stack([(a @ a.T).flatten() for x in (single,amp) for a in (x,x.sum(1, keepdim=True))],dim=1)
    cols=[]
    last=1<<20
    for i in range(0,last+1,8192):
        theta=torch.arange(i,min(i+8192,last+1),device='cuda',dtype=amp.dtype)[:,None]*(math.pi/(16*last))
        sums=(theta*dt).cos() @ pairs
        cols.append(sums[:,2:]/sums[:,:2])
    ratio=torch.cat(cols).cpu()
    assert torch.isfinite(ratio).all()
    return ratio

start=time.monotonic()
data=list(csv.DictReader(io.StringIO(raw)))
x=sweep(data)
y=sweep(data)
assert torch.equal(x,y)
rows=x[::256].tolist()
with open('device.csv','w') as f:
    f.write('m,local,pooled\n')
    for m,(a,b) in enumerate(rows):
        f.write(f'{m},{a:.16e},{b:.16e}\n')
with open('minima.csv','w') as f:
    f.write('band,index,minimum,half,pooled\n')
    for i in range(16):
        lo=i*65536
        j=lo+x[lo:lo+65536,0].argmin().item()
        k=lo+32768
        f.write(f'{i},{j},{x[j,0].item():.16e},{x[k,0].item():.16e},{x[k,1].item():.16e}\n')
meta={'phase':'success','accelerator':torch.cuda.get_device_name(),'torch':str(torch.__version__),'size':len(x),'elapsed':round(time.monotonic()-start,4)}
Path('run.json').write_text(json.dumps(meta))
~~~
