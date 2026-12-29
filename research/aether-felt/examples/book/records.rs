use super::{write, Record, Trial};
use std::{fmt::Write, path::Path};
pub struct Book {
    marks: String,
    budgets: String,
    traces: String,
    pub retreat: String,
    pub release: String,
    pub contrast: String,
    pub replay: String,
}
impl Book {
    pub fn new() -> Self {
        Self{
            marks:"device,case,q,site,start,first,leave,entries,last,peak,high,low,max_pad,last_motion,x,y,v,u,holds,limit\n".into(),
            budgets:"device,case,q,speed,packet,gap,width,initial,mechanical,field,dry,slip,numerical,removed,sent,p0,p1,support,total_error,line_error,step_error,impulse_error,far,near,send,arrival,fixed\n".into(),
            traces:"device,case,tick,A,shoe_A,B,shoe_B,C,shoe_C,into_B,into_pad,sent,into_C\n".into(),
            retreat:"tick,x,y,v,u,primary,secondary,back,sent,dry,slip,numerical,link,arrival,C,shoe_C\n".into(),
            release:"q,peak,blank,flight,incident,last_input,falling,positive,negative,B0,B1,pad0,pad1,link,dry,slip,numerical,back,to_C,error,affected,changed_C,changed_B,minimum\n".into(),
            contrast:"device,case,q,first,last,x_change,pad_change,max_delta_x,initial,end,slip,dry,numerical,max_gain,max_error,limit\n".into(),
            replay:"q,first,last,peak_force_ratio,energy,send,arrival,first_change,last_change,moved_C,alone_moved,alone_heat,alone_fixed,matched_error,copy_error,replayed_B,copy_fixed\n".into()
        }
    }
    pub fn run(
        &mut self,
        name: &str,
        case: &str,
        t: Trial,
        filter: impl Fn(usize) -> f64,
    ) -> Record {
        let q = t.q;
        let trace = q == 4 && !matches!(case, "reverse" | "mirror" | "empty" | "mute");
        let r = t
            .observe(filter, |j, f, z| {
                // Preserve every step around the packet and the first C
                // reading. Save the rest at one-section resolution.
                if trace
                    && j <= 3328
                    && (j % 4 == 0 || (668..=940).contains(&j) || (2740..=2960).contains(&j))
                {
                    write!(self.traces, "{name},{case},{j}").unwrap();
                    for y in f.sites() {
                        write!(self.traces, ",{:e},{:e}", y.x[0], y.x[1]).unwrap()
                    }
                    writeln!(
                        self.traces,
                        ",{:e},{:e},{:e},{:e}",
                        z.incoming[1], z.incoming[2], z.sent, z.incoming[3]
                    )
                    .unwrap();
                }
            })
            .unwrap();
        for (i, site) in ["A", "B", "C"].into_iter().enumerate() {
            let m = r.marks[i];
            let y = r.end[i];
            let d = t.layout.sites[i];
            writeln!(self.marks,"{name},{case},{q},{site},{},{:e},{},{},{},{},{:e},{:e},{:e},{},{:e},{:e},{:e},{:e},{},{:e}",m.start,m.first,m.leave,m.entries,m.last,m.peak,m.high,m.low,m.pad,m.active,y.x[0],y.x[1],y.v[0],y.v[1],usize::from(d.holds(y)),d.static_limit()).unwrap();
        }
        let (p, gap, width) = t
            .packet
            .map_or((0., 0, 0), |p| (p.velocity, p.gap, p.cells));
        writeln!(self.budgets,"{name},{case},{q},{:e},{p:e},{gap},{width},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{},{},{},{},{}",t.speed,r.initial,r.stored,r.field,r.dry,r.slip,r.numerical,r.removed,r.sent,r.initial_p,r.final_p,r.support,r.residual,r.drift,r.local,r.impulse,r.far,r.near,r.first_sent,r.first_arrival,r.fixed).unwrap();
        r
    }
    pub fn save(self, dir: &Path) {
        for (name, rows) in [
            ("marks", self.marks),
            ("budgets", self.budgets),
            ("traces", self.traces),
            ("retreat", self.retreat),
            ("release", self.release),
            ("contrast", self.contrast),
            ("replay", self.replay),
        ] {
            write(dir, name, rows)
        }
    }
}
