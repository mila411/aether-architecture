//! Control for a single collision. Here the outgoing slots may actually
//! remember their incoming signs. In the main experiment the memory is
//! absent, even to the dynamics. The comparator keeps it explicitly.
use crate::shell::{Frame, A};
use std::collections::BTreeMap;

const LINKS: [isize; 6] = [-1, -1, 1, 1, -2, 2];
const COST: [u8; 6] = [1, 1, 1, 1, 2, 2];

fn q(s: u8) -> u8 {
    COST.iter()
        .enumerate()
        .filter(|(i, _)| s & (1 << i) != 0)
        .map(|(_, c)| *c)
        .sum()
}

#[derive(Clone, Copy, Debug)]
pub struct Incoming([u8; 4]);
impl Incoming {
    /// Deliver the six components to each destination, with the slots
    /// indexed by the outgoing directions that would undo this flight.
    pub fn receive(cold: Frame) -> Result<Self, &'static str> {
        if cold != A && cold != A.inverted() {
            return Err("use an alternating cold frame");
        }
        let light = cold.light();
        let mut incoming = [0; 4];
        for (i, bits) in incoming.iter_mut().enumerate() {
            for (j, dx) in LINKS.into_iter().enumerate() {
                if light[(i as isize + dx).rem_euclid(4) as usize] > 0 {
                    *bits |= 1 << j
                }
            }
            assert_eq!(q(*bits), 4);
        }
        Ok(Self(incoming))
    }
    /// Each site independently reflects its entire packet with probability
    /// keep/total. Otherwise choose uniformly from all fourteen packets.
    pub fn redraw(self, keep: u32, total: u32) -> Result<BTreeMap<Frame, u128>, &'static str> {
        if total == 0 || keep > total || total > 10000 {
            return Err("use 0 <= keep <= total <= 10000 and total > 0");
        }
        let packets: Vec<_> = (0..64).filter(|&p| q(p) == 4).collect();
        let mut law = BTreeMap::new();
        for mut index in 0..14u32.pow(4) {
            let mut mass = 1u128;
            let mut received = [0; 4];
            for (i, bits) in self.0.into_iter().enumerate() {
                let packet = packets[index as usize % 14];
                index /= 14;
                mass *= u128::from(total - keep + 14 * keep * u32::from(packet == bits));
                for (k, d) in LINKS.into_iter().enumerate() {
                    if packet & (1 << k) != 0 {
                        received[(i as isize + d).rem_euclid(4) as usize] += COST[k]
                    }
                }
            }
            if mass != 0 {
                *law.entry(Frame::new(received)?).or_insert(0) += mass
            }
        }
        assert_eq!(law.values().sum::<u128>(), u128::from(14 * total).pow(4));
        Ok(law)
    }
}
