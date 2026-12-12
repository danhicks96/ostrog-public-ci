//! Print the job catalog from the same definitions used by the simulation.
fn main() {
    println!("key,job,primary_skill,secondary_skill,first_level_cost");
    for j in hf_sim::vocation::jobs() {
        println!(
            "{},{},{:?},{},{}",
            j.code(),
            j.name(),
            j.first.skill(),
            if j.first == j.second {
                String::new()
            } else {
                format!("{:?}", j.second.skill())
            },
            j.cost()
        );
    }
}
