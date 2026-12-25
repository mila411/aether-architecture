//! The network can split a contact into two individually delivered
//! packets. A packet has a destination only in flight. No node receives
//! an identifier, time, sequence number, incoming direction or grant.
use crate::{Cell, Material, Pocket, Result, Ring, Site, EMPTY};
use std::collections::{BTreeMap, VecDeque};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Pulse {
    pub site: Site,
    pub side: Cell,
    pub capture: i8,
    pub release: bool,
}

/// A node reacts immediately to one arrival. An empty site can release
/// after it sends. The finite network here has a single kind of reader.
pub fn node(site: Site, packet: Cell) -> Result<Pulse> {
    let received = site.arrive(packet, Material::Clasp)?;
    let capture = match (site.pocket(), received.pocket()) {
        (Pocket::Bare, Pocket::Tied(s)) => s,
        _ => 0,
    };
    let (stay, side) = received.offer(Material::Clasp);
    let out = stay.arrive(EMPTY, Material::Clasp)?;
    let release = received.pocket() != Pocket::Bare && out.pocket() == Pocket::Bare;
    Ok(Pulse {
        site: out,
        side,
        capture,
        release,
    })
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Mail {
    sites: Vec<Site>,
    pending: Vec<(usize, Cell)>,
}
impl Mail {
    pub fn start(word: &str) -> Result<Self> {
        let ring = Ring::prepare(word, Material::Clasp)?;
        let mut mail = Self {
            sites: ring.sites().to_vec(),
            pending: vec![],
        };
        for i in 0..ring.width() {
            mail.react(i, EMPTY)?;
        }
        Ok(mail)
    }
    fn react(&mut self, i: usize, flow: Cell) -> Result<Pulse> {
        let pulse = node(self.sites[i], flow)?;
        self.sites[i] = pulse.site;
        if pulse.side != EMPTY {
            let n = self.sites.len();
            for j in [(i + 1) % n, (i + n - 1) % n] {
                self.pending.push((j, pulse.side))
            }
            self.pending.sort_unstable();
        }
        Ok(pulse)
    }
    pub fn sites(&self) -> &[Site] {
        &self.sites
    }
    pub fn pending(&self) -> &[(usize, Cell)] {
        &self.pending
    }
    pub fn energy2(&self) -> u32 {
        self.sites.iter().map(|s| s.energy2()).sum::<u32>()
            + self.pending.iter().map(|p| p.1.energy2()).sum::<u32>()
    }
    pub fn deliver(&mut self, index: usize) -> Result<Pulse> {
        if index >= self.pending.len() {
            return Err("no such packet");
        }
        let (dest, flow) = self.pending.remove(index);
        self.react(dest, flow)
    }
    /// One omitted packet. Put its energy in the external fault ledger.
    pub fn lose(&mut self, index: usize) -> Result<(usize, Cell)> {
        if index >= self.pending.len() {
            return Err("no such packet");
        }
        Ok(self.pending.remove(index))
    }
}

#[derive(Clone, Debug)]
pub struct Routes {
    pub states: usize,
    pub edges: usize,
    pub peak: usize,
    pub terminals: usize,
    pub repeats: usize,
    pub min_gap: Option<usize>,
    pub max_gap: Option<usize>,
    pub max_first: Option<usize>,
}

/// Explore every reliable order of delivery, including reordering
/// within a link. A remembered sign belongs to this audit only.
pub fn orders(word: &str) -> Result<Routes> {
    if word.len() > 6 {
        return Err("order census through six sites");
    }
    let m = Mail::start(word)?;
    let e = m.energy2();
    let mut index = BTreeMap::from([((m.clone(), 0), 0)]);
    let mut queue = VecDeque::from([(m, 0)]);
    let mut graph = vec![];
    let mut starts = vec![];
    let mut result = Routes {
        states: 0,
        edges: 0,
        peak: 0,
        terminals: 0,
        repeats: 0,
        min_gap: None,
        max_gap: None,
        max_first: None,
    };
    while let Some((m, previous)) = queue.pop_front() {
        result.peak = result.peak.max(m.pending.len());
        if m.pending.is_empty() {
            result.terminals += 1
        }
        let mut row = vec![];
        for k in 0..m.pending.len() {
            let mut next = m.clone();
            let hit = next.deliver(k)?.capture;
            if next.energy2() != e {
                return Err("missing excitation in transit");
            }
            if hit != 0 && hit == previous {
                result.repeats += 1
            }
            let target = (next, if hit != 0 { hit } else { previous });
            let id = index.len();
            let j = *index.entry(target.clone()).or_insert_with(|| {
                queue.push_back(target);
                id
            });
            if hit != 0 {
                starts.push(j)
            }
            row.push((j, hit != 0));
        }
        result.edges += row.len();
        if index.len() > 40_000 || result.edges > 300_000 {
            return Err("order census exceeded budget");
        }
        graph.push(row);
    }
    result.states = graph.len();
    // Topological elimination of non-capture edges. A remaining cycle or
    // terminal precludes a finite worst-case guarantee. No fairness axiom.
    let mut parents = vec![vec![]; graph.len()];
    let mut missing = vec![0usize; graph.len()];
    let mut low = vec![usize::MAX; graph.len()];
    let mut high = vec![0; graph.len()];
    let mut ready = VecDeque::new();
    for (i, row) in graph.iter().enumerate() {
        for &(j, hit) in row {
            if hit {
                low[i] = 1;
                high[i] = 1
            } else {
                missing[i] += 1;
                parents[j].push(i)
            }
        }
        if missing[i] == 0 && !row.is_empty() {
            ready.push_back(i)
        }
    }
    while let Some(j) = ready.pop_front() {
        for &i in &parents[j] {
            high[i] = high[i].max(1 + high[j]);
            low[i] = low[i].min(1 + low[j]);
            missing[i] -= 1;
            if missing[i] == 0 {
                ready.push_back(i)
            }
        }
    }
    let bounded = |&i: &usize| missing[i] == 0 && high[i] > 0;
    if bounded(&0) {
        result.max_first = Some(high[0])
    }
    if starts.iter().all(bounded) {
        result.min_gap = starts.iter().map(|&i| low[i]).min();
        result.max_gap = starts.iter().map(|&i| high[i]).max();
    }
    Ok(result)
}
