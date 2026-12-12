//! Two inherited copies of the variable loci. The expressed copy stays in Genome.
//! Family shares are a pedigree, distinct from the alleles actually passed on.
use crate::genetics::{Genome, LOCI};
use crate::ids::AgentId;
use crate::species::SpeciesId;
use rand::Rng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Lineage {
    pub alternate: [u8; LOCI],
    pub ears: [bool; 2],
    // 1024 units per person. Rounding is deterministic after ten generations.
    pub family: BTreeMap<SpeciesId, u16>,
}

impl Lineage {
    pub fn founder(g: &Genome, people: SpeciesId) -> Self {
        Self {
            alternate: g.loci,
            ears: [crate::species::get(people).art.body == "hollin"; 2],
            family: BTreeMap::from([(people, 1024)]),
        }
    }
    pub fn inherit(
        parents: [(&Genome, &Self); 2],
        r: &mut ChaCha8Rng,
        traits: &mut ChaCha8Rng,
    ) -> (Genome, Self) {
        let mut gametes = [*parents[0].0, *parents[1].0];
        let mut family = BTreeMap::<SpeciesId, u16>::new();
        let mut ears = [false; 2];
        for (k, (_, p)) in parents.iter().enumerate() {
            for (v, alt) in gametes[k].loci.iter_mut().zip(p.alternate) {
                if traits.gen_bool(0.5) {
                    *v = alt;
                }
            }
            ears[k] = p.ears[traits.gen_range(0..2)];
            for (&id, &amount) in &p.family {
                *family.entry(id).or_default() += amount;
            }
        }
        let mut carry = 0;
        for v in family.values_mut() {
            let n = *v + carry;
            *v = n / 2;
            carry = n % 2;
        }
        family.retain(|_, v| *v > 0);
        if traits.gen_bool(0.5) {
            ears.swap(0, 1);
        }
        let (genome, alternate) = Genome::inherit_pair(&gametes[0], &gametes[1], r);
        (
            genome,
            Self {
                alternate,
                ears,
                family,
            },
        )
    }
}

pub fn child(
    w: &mut crate::World,
    child: AgentId,
    parents: [(AgentId, SpeciesId, Genome); 2],
    r: &mut ChaCha8Rng,
) -> Genome {
    let Some(l) = &mut w.meta.lives else {
        return Genome::inherit(&parents[0].2, &parents[1].2, r);
    };
    let sources = parents.map(|(id, kind, g)| {
        l.lineage
            .get(&id)
            .cloned()
            .unwrap_or_else(|| Lineage::founder(&g, kind))
    });
    let mut inheritance = crate::rng::stream(
        w.meta.seed,
        &[
            crate::rng::purpose::AGENT_BIRTH,
            child.0 as u64,
            w.meta.tick,
            0xD1_7101,
        ],
    );
    let (g, line) = Lineage::inherit(
        [(&parents[0].2, &sources[0]), (&parents[1].2, &sources[1])],
        r,
        &mut inheritance,
    );
    l.lineage.insert(child, line);
    g
}
